//! Relational dataset adapter implementing the classic RAD lifecycle states (ADR 0041).
//!
//! Provides the canonical `Inactive`, `Browse`, `Edit`, and `Insert` state machine,
//! transactional `post()`, `cancel()`, and `delete()` operations, and automatic
//! transition to `Edit` when a bound visual control is typed into.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use crate::adapter::store::{MemoryStore, RecordStore};
use crate::collection::CollectionBinding;
use crate::observable::Observable;
use crawrad_note::note;

#[note("adapter-dataset-datasetstate")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DatasetState {
    /// Dataset is closed or not populated.
    #[default]
    Inactive,
    /// Dataset is open and positioned on a record in read mode.
    Browse,
    /// An existing record is currently being edited.
    Edit,
    /// A new record is being inserted.
    Insert,
}

impl DatasetState {
    #[note("adapter-dataset-datasetstate-is-open")]
    #[inline]
    pub const fn is_open(&self) -> bool {
        !matches!(self, Self::Inactive)
    }

    #[note("adapter-dataset-datasetstate-can-modify")]
    #[inline]
    pub const fn can_modify(&self) -> bool {
        matches!(self, Self::Edit | Self::Insert)
    }

    #[note("adapter-dataset-datasetstate-as-str")]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Inactive => "Inactive",
            Self::Browse => "Browse",
            Self::Edit => "Edit",
            Self::Insert => "Insert",
        }
    }
}

impl std::fmt::Display for DatasetState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[note("adapter-dataset-datarecord")]
pub type DataRecord = BTreeMap<String, String>;

#[note("adapter-dataset-datasetadapter")]
#[derive(Clone)]
pub struct DatasetAdapter {
    store: Arc<dyn RecordStore>,
    mirror: Mirror,
}

#[note("adapter-dataset-mirror")]
#[derive(Clone)]
struct Mirror {
    store: Weak<dyn RecordStore>,
    state: Observable<DatasetState>,
    collection: CollectionBinding<DataRecord>,
    fields: Arc<Mutex<HashMap<String, Observable<String>>>>,
    is_syncing: Arc<AtomicBool>,
    last_error: Observable<Option<String>>,
    editing_cell: Arc<Mutex<Option<String>>>,
    /// Cells whose text the store refused, and why. While any is here, `post` refuses:
    /// the cell shows a value the record does not hold.
    refused: Refusals,
    /// Grows with every change of the record in front, its values or its state.
    revision: Arc<AtomicU64>,
    /// Grows when the records are others, not when the cursor or the state moves.
    records_revision: Arc<AtomicU64>,
}

/// The cells holding a text their field refused, and why.
#[derive(Debug, Clone, Default)]
pub(crate) struct Refusals(Arc<Mutex<BTreeMap<String, Refusal>>>, Arc<AtomicU64>);

/// Why a cell was refused, and whether the field itself said it.
#[derive(Debug, Clone)]
struct Refusal {
    why: String,
    whole: bool,
}

impl Refusals {
    fn map(&self) -> MutexGuard<'_, BTreeMap<String, Refusal>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Why the text of the cell `name` was refused.
    pub(crate) fn why(&self, name: &str) -> Option<String> {
        self.map().get(name).map(|r| r.why.clone())
    }

    /// Keeps `why` for the cell `name`, or forgets it.
    pub(crate) fn set(&self, name: &str, why: Option<String>) {
        match why {
            Some(why) => self
                .map()
                .insert(name.to_string(), Refusal { why, whole: false }),
            None => self.map().remove(name),
        };
    }

    /// Keeps `why`, a sentence that stands by itself, for the cell `name`.
    pub(crate) fn say(&self, name: &str, why: String) {
        let new = self.why(name).as_ref() != Some(&why);
        self.map()
            .insert(name.to_string(), Refusal { why, whole: true });
        // the text never reached the dataset, and the form is to hear of it all the same
        self.1.fetch_add(u64::from(new), Ordering::SeqCst);
    }

    fn is_whole(&self, name: &str) -> bool {
        self.map().get(name).is_some_and(|r| r.whole)
    }

    /// The first cell refused, by name.
    fn first(&self) -> Option<(String, String)> {
        self.map()
            .iter()
            .next()
            .map(|(f, r)| (f.clone(), r.why.clone()))
    }
}

impl std::fmt::Debug for DatasetAdapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DatasetAdapter")
            .field("state", &self.state().get())
            .field("records", &self.collection().len())
            .finish_non_exhaustive()
    }
}

impl DatasetAdapter {
    #[note("adapter-dataset-datasetadapter-new")]
    pub fn new(schema_fields: &[&str], records: Vec<DataRecord>) -> Self {
        let store = Arc::new(MemoryStore::new(schema_fields, records));
        Self::with_store(store)
    }

    #[note("adapter-dataset-datasetadapter-with-store")]
    pub fn with_store(store: Arc<dyn RecordStore>) -> Self {
        let initial_state = store.state();
        let state = Observable::new(initial_state);
        let collection = CollectionBinding::new();
        let is_syncing = Arc::new(AtomicBool::new(false));
        let last_error = Observable::new(None);
        let editing_cell = Arc::new(Mutex::new(None));
        let refused = Refusals::default();
        let revision = Arc::new(AtomicU64::new(0));

        let mut fields_map = HashMap::new();
        for col in store.columns() {
            fields_map.insert(col, Observable::new(String::new()));
        }
        let fields = Arc::new(Mutex::new(fields_map));

        let mirror = Mirror {
            store: Arc::downgrade(&store),
            state,
            collection,
            fields,
            is_syncing,
            last_error,
            editing_cell,
            refused,
            revision,
            records_revision: Arc::default(),
        };

        // Wire store notifications -> adapter mirror
        let on_change = mirror.clone();
        store.on_change(Box::new(move || on_change.refresh()));

        // Wire cursor navigation on collection -> store.move_to
        mirror.wire_cursor_sync();

        // Wire auto-edit for all initially known fields
        mirror.wire_all_fields();

        // Initial populate from store
        mirror.refresh();

        Self { store, mirror }
    }

    #[note("adapter-dataset-datasetadapter-state")]
    pub fn state(&self) -> &Observable<DatasetState> {
        &self.mirror.state
    }

    /// Whether a bound control may be typed in: a record is being changed, or one
    /// is shown that the first change starts to edit (`AutoEdit`).
    pub fn takes_changes(&self, auto_edit: bool) -> bool {
        self.state().get().can_modify()
            || self.takes_rows(auto_edit) && self.collection().cursor().is_some()
    }

    /// Whether a grid may write its rows: as [`Self::takes_changes`], and in an
    /// empty dataset too, for the grid adds the first row itself.
    pub fn takes_rows(&self, auto_edit: bool) -> bool {
        let state = self.state().get();
        state.can_modify() || auto_edit && state == DatasetState::Browse && self.store.can_write()
    }

    #[note("adapter-dataset-datasetadapter-collection")]
    pub fn collection(&self) -> &CollectionBinding<DataRecord> {
        &self.mirror.collection
    }

    #[note("adapter-dataset-datasetadapter-last-error")]
    pub fn last_error(&self) -> Observable<Option<String>> {
        self.mirror.last_error.clone()
    }

    #[note("adapter-dataset-datasetadapter-revision")]
    pub fn revision(&self) -> u64 {
        self.mirror.revision.load(Ordering::SeqCst) + self.mirror.refused.1.load(Ordering::SeqCst)
    }

    /// Where the records are kept.
    pub(crate) fn store(&self) -> &Arc<dyn RecordStore> {
        &self.store
    }

    /// Grows each time the records are others.
    pub(crate) fn records_revision(&self) -> u64 {
        self.mirror.records_revision.load(Ordering::SeqCst)
    }

    /// The cells whose text was refused, shared with the typed fields.
    pub(crate) fn refusals(&self) -> Refusals {
        self.mirror.refused.clone()
    }

    #[note("adapter-dataset-datasetadapter-field")]
    pub fn field(&self, name: &str) -> Option<Observable<String>> {
        let guard = self.mirror.fields.lock().unwrap();
        guard.get(name).cloned()
    }

    #[note("adapter-dataset-datasetadapter-field-or-create")]
    pub fn field_or_create(&self, name: &str) -> Observable<String> {
        let mut guard = self.mirror.fields.lock().unwrap();
        if let Some(obs) = guard.get(name) {
            obs.clone()
        } else {
            let initial_text = self.store.field_text(name).unwrap_or_default();
            let obs = Observable::new(initial_text);
            self.mirror.wire_single_field(name.to_string(), &obs);
            guard.insert(name.to_string(), obs.clone());
            obs
        }
    }

    #[note("adapter-dataset-datasetadapter-edit")]
    pub fn edit(&self) -> Result<(), String> {
        self.mirror.report(self.store.edit())
    }

    #[note("adapter-dataset-datasetadapter-insert")]
    pub fn insert(&self) -> Result<(), String> {
        self.mirror.report(self.store.insert())
    }

    #[note("adapter-dataset-datasetadapter-post")]
    pub fn post(&self) -> Result<(), String> {
        if let Some((field, why)) = self.mirror.refused.first() {
            // a reason that came through the field is whole; the table's does not say
            // which field it is about
            let whole = self.mirror.refused.is_whole(&field);
            let why = if whole {
                why
            } else {
                format!("{field}: {why}")
            };
            return self.mirror.report(Err(why));
        }
        self.mirror.report(self.store.post())
    }

    #[note("adapter-dataset-datasetadapter-cancel")]
    pub fn cancel(&self) -> Result<(), String> {
        self.mirror.report(self.store.cancel())
    }

    #[note("adapter-dataset-datasetadapter-delete")]
    pub fn delete(&self) -> Result<(), String> {
        self.mirror.report(self.store.delete())
    }

    #[note("adapter-dataset-datasetadapter-refresh")]
    pub fn refresh(&self) -> Result<(), String> {
        self.mirror.report(self.store.refresh())
    }
}

impl Mirror {
    #[note("adapter-dataset-mirror-report")]
    fn report(&self, result: Result<(), String>) -> Result<(), String> {
        match &result {
            Ok(()) => {
                self.last_error.set(None);
            }
            Err(err) => {
                self.last_error.set(Some(err.clone()));
            }
        }
        result
    }

    fn refresh(&self) {
        let Some(store) = self.store.upgrade() else {
            return;
        };
        self.is_syncing.store(true, Ordering::SeqCst);

        // 1. Mirror state
        let current_state = store.state();
        if self.state.get() != current_state {
            self.state.set(current_state);
        }

        // 2. Mirror collection records and cursor
        let count = store.len();
        let records: Vec<DataRecord> = (0..count).filter_map(|i| store.record(i)).collect();
        if self.collection.reset_at(records, store.position()) {
            self.records_revision.fetch_add(1, Ordering::SeqCst);
        }

        // 3. Mirror field cells
        let active_edit = self.editing_cell.lock().unwrap().clone();
        {
            let guard = self.fields.lock().unwrap();
            for (name, obs) in guard.iter() {
                if Some(name) == active_edit.as_ref() {
                    continue;
                }
                // What a cell refused stays in it, and is said, until the record
                // is saved or let go.
                if current_state.can_modify() && self.refused.why(name).is_some() {
                    continue;
                }
                self.refused.set(name, None);
                let text = store.field_text(name).unwrap_or_default();
                if obs.get() != text {
                    obs.set(text);
                }
            }
        }

        self.is_syncing.store(false, Ordering::SeqCst);
        self.revision.fetch_add(1, Ordering::SeqCst);
    }

    fn wire_cursor_sync(&self) {
        let mirror = self.clone();
        self.collection.on_cursor_changed(move |new_cursor| {
            if mirror.is_syncing.load(Ordering::SeqCst) {
                return;
            }
            let Some(store) = mirror.store.upgrade() else {
                return;
            };
            let Some(target_idx) = new_cursor.filter(|i| store.position() != Some(*i)) else {
                return;
            };
            if mirror.report(store.move_to(target_idx)).is_err() {
                // Refused (editing): the grid snaps back to where the store still is.
                mirror.is_syncing.store(true, Ordering::SeqCst);
                mirror.collection.set_cursor(store.position());
                mirror.is_syncing.store(false, Ordering::SeqCst);
            }
        });
    }

    fn wire_all_fields(&self) {
        let guard = self.fields.lock().unwrap();
        for (name, obs) in guard.iter() {
            self.wire_single_field(name.clone(), obs);
        }
    }

    fn wire_single_field(&self, name: String, obs: &Observable<String>) {
        let mirror = self.clone();
        obs.subscribe(move |new_val| {
            if mirror.is_syncing.load(Ordering::SeqCst) {
                return;
            }
            let Some(store) = mirror.store.upgrade() else {
                return;
            };

            *mirror.editing_cell.lock().unwrap() = Some(name.clone());

            let typed = (|| {
                if store.state() == DatasetState::Browse {
                    store.edit()?;
                }
                store.set_field_text(&name, new_val)
            })();
            mirror.refused.set(&name, typed.clone().err());
            mirror.revision.fetch_add(1, Ordering::SeqCst);
            // A refused text stays in the cell; `last_error` says why.
            let _ = mirror.report(typed);

            *mirror.editing_cell.lock().unwrap() = None;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dataset_lifecycle_and_auto_edit() {
        let mut row1 = DataRecord::new();
        row1.insert("id".to_string(), "1".to_string());
        row1.insert("name".to_string(), "Alpha Corp".to_string());

        let mut row2 = DataRecord::new();
        row2.insert("id".to_string(), "2".to_string());
        row2.insert("name".to_string(), "Beta Ltd".to_string());

        let dataset = DatasetAdapter::new(&["id", "name"], vec![row1, row2]);

        assert_eq!(dataset.state().get(), DatasetState::Browse);
        let name_field = dataset.field("name").unwrap();
        assert_eq!(name_field.get(), "Alpha Corp");

        // User edits name field in UI -> Triggers auto-transition to Edit!
        name_field.set("Alpha Global Corporation".to_string());
        assert_eq!(dataset.state().get(), DatasetState::Edit);

        // Cancel reverts to original value
        dataset.cancel().unwrap();
        assert_eq!(dataset.state().get(), DatasetState::Browse);
        assert_eq!(name_field.get(), "Alpha Corp");

        // Edit and Post commits changes
        name_field.set("Alpha International".to_string());
        assert_eq!(dataset.state().get(), DatasetState::Edit);
        dataset.post().unwrap();
        assert_eq!(dataset.state().get(), DatasetState::Browse);
        assert_eq!(
            dataset
                .collection()
                .current_item()
                .unwrap()
                .get("name")
                .unwrap(),
            "Alpha International"
        );

        // Cursor navigation syncs fields
        dataset.collection().next();
        assert_eq!(name_field.get(), "Beta Ltd");
    }

    /// Dropping the adapter releases the store.
    ///
    /// Dropping the adapter releases the store: the callbacks it left there hold
    /// the store only weakly, so no circle keeps it alive.
    #[test]
    fn dropping_the_adapter_releases_the_store() {
        let store: Arc<dyn RecordStore> = Arc::new(MemoryStore::new(&["id"], Vec::new()));
        let adapter = DatasetAdapter::with_store(Arc::clone(&store));
        adapter.field_or_create("id");
        drop(adapter);
        assert_eq!(Arc::strong_count(&store), 1);
    }

    #[test]
    fn the_memory_store_refuses_navigation_while_editing() {
        let rows = ["Alpha", "Beta"]
            .iter()
            .map(|n| DataRecord::from([("name".to_string(), (*n).to_string())]))
            .collect();
        let dataset = DatasetAdapter::new(&["name"], rows);
        dataset.field("name").unwrap().set("Alpha 2".to_string());

        dataset.collection().next();
        assert_eq!(dataset.collection().cursor(), Some(0));
        assert!(dataset.last_error().get().is_some());
        assert_eq!(dataset.field("name").unwrap().get(), "Alpha 2");
    }

    #[test]
    fn dataset_insert_and_delete() {
        let dataset = DatasetAdapter::new(&["id", "name"], Vec::new());
        assert_eq!(dataset.state().get(), DatasetState::Inactive);

        dataset.insert().unwrap();
        assert_eq!(dataset.state().get(), DatasetState::Insert);

        let id_field = dataset.field("id").unwrap();
        let name_field = dataset.field("name").unwrap();

        id_field.set("100".to_string());
        name_field.set("New Customer".to_string());
        dataset.post().unwrap();

        assert_eq!(dataset.state().get(), DatasetState::Browse);
        assert_eq!(dataset.collection().len(), 1);
        assert_eq!(name_field.get(), "New Customer");

        dataset.delete().unwrap();
        assert_eq!(dataset.collection().len(), 0);
        assert_eq!(dataset.state().get(), DatasetState::Inactive);
    }
}
