//! The rows of a dataset as a grid reads them, and how the two stand on one record.
//!
//! A grid sorts and filters by itself, so the number of a row on its screen says
//! nothing about the record behind it. [`DatasetRows`] gives each row the number of
//! its record as its id, and [`GridFollow`] goes through that id both ways.

use std::ops::Range;
use std::sync::Arc;

use datagrid::source::{Change, ColumnInfo, ColumnKind, DisplayHint, Distinct, SourceGroup};
use datagrid::{
    Capabilities, Column, Filter, Owned, Query, RowSource, Rows, SourceError, Store, VecSource,
};

use crate::adapter::dataset::{DataRecord, DatasetAdapter, DatasetState};

/// The records of a dataset, as they were when it was made, for a grid to read.
///
/// The id of a row is the number of its record. What the grid writes goes through
/// the dataset, so its rules and its state hold there too.
pub struct DatasetRows {
    rows: VecSource,
    dataset: DatasetAdapter,
    key: Option<String>,
    revision: u64,
}

impl DatasetRows {
    /// The records `dataset` holds now.
    pub fn new(dataset: &DatasetAdapter) -> Self {
        // Read before the records: a change in between is read again, never missed.
        let revision = dataset.records_revision();
        let store = dataset.store();
        let collection = dataset.collection();
        let records = collection.window(0, collection.len());
        let mut columns = Store::new();
        let mut schema = Vec::new();
        for field in store.fields() {
            let column = column_of(&records, &field.name, field.field_type);
            let kind = match &column {
                Column::Int { .. } => ColumnKind::Int,
                Column::Float { .. } => ColumnKind::Float,
                Column::Bool { .. } => ColumnKind::Bool,
                Column::Text { .. } | Column::Dict { .. } => ColumnKind::Text,
            };
            // A query may repeat a name: the record holds it once.
            if columns.add(&field.name, column).is_ok() {
                schema.push(ColumnInfo {
                    name: field.name,
                    kind,
                    nullable: field.nullable,
                    hint: DisplayHint::Plain,
                });
            }
        }
        let rows =
            VecSource::new(columns, schema).unwrap_or_else(|_| VecSource::from_store(Store::new()));
        Self {
            rows,
            dataset: dataset.clone(),
            key: store.key(),
            revision,
        }
    }

    /// The record on row `row` of the grid under `query`.
    fn record_at(&self, query: &Query, row: usize) -> Option<usize> {
        let found = self.rows.fetch(query, row..row + 1).ok()?;
        found.ids.first().and_then(|id| usize::try_from(*id).ok())
    }

    /// The row of the grid holding `record` under `query`; `None` when filtered out.
    fn row_of(&self, query: &Query, record: usize) -> Option<usize> {
        self.rows.position_of(query, record as u64).ok().flatten()
    }

    /// Writes `changes` in the record being changed and saves it. Refused, a change
    /// the grid `began` ends here: the grid keeps the text, and the dataset would
    /// otherwise wait for a save nobody can ask for.
    fn save(&self, changes: &[Change], began: bool) -> Result<(), SourceError> {
        for (column, value) in changes {
            let text = match value {
                None => String::new(),
                Some(Owned::Int(v)) => v.to_string(),
                Some(Owned::Float(v)) => v.to_string(),
                Some(Owned::Bool(v)) => v.to_string(),
                Some(Owned::Text(v)) => v.clone(),
            };
            self.dataset.field_or_create(column).set(text);
        }
        self.dataset.post().map_err(|why| {
            if began {
                let _ = self.dataset.cancel();
            }
            SourceError::Backend(why)
        })
    }
}

/// The texts of `name` as a column of the kind the field declares, or of the next
/// one that holds them all: a query's column has the type of its first value.
fn column_of(records: &[DataRecord], name: &str, declared: crate::FieldType) -> Column {
    use crate::FieldType as T;
    let texts = || {
        records
            .iter()
            .map(|r| r.get(name).map(String::as_str).filter(|t| !t.is_empty()))
    };
    /// `None` when a text is not a `V`.
    fn all<'a, V>(
        texts: impl Iterator<Item = Option<&'a str>>,
        read: impl Fn(&str) -> Option<V>,
    ) -> Option<Vec<Option<V>>> {
        texts
            .map(|t| match t {
                None => Some(None),
                Some(t) => read(t).map(Some),
            })
            .collect()
    }
    let bool_of = |t: &str| match t {
        "1" => Some(true),
        "0" => Some(false),
        _ => t.to_ascii_lowercase().parse().ok(),
    };
    let column = match declared {
        T::Boolean => all(texts(), bool_of).map(Column::bools),
        T::Integer => all(texts(), |t| t.parse().ok())
            .map(Column::ints)
            .or_else(|| all(texts(), |t| t.parse().ok()).map(Column::floats)),
        T::Float => all(texts(), |t| t.parse().ok()).map(Column::floats),
        _ => None,
    };
    column.unwrap_or_else(|| Column::texts(texts().map(|t| t.map(str::to_string)).collect()))
}

impl RowSource for DatasetRows {
    fn schema(&self) -> &[ColumnInfo] {
        self.rows.schema()
    }

    fn capabilities(&self) -> Capabilities {
        self.rows.capabilities()
    }

    fn count(&self, query: &Query) -> Result<usize, SourceError> {
        self.rows.count(query)
    }

    fn fetch(&self, query: &Query, range: Range<usize>) -> Result<Rows, SourceError> {
        self.rows.fetch(query, range)
    }

    fn position_of(&self, query: &Query, id: u64) -> Result<Option<usize>, SourceError> {
        self.rows.position_of(query, id)
    }

    fn locate(&self, query: &Query, filter: &Filter) -> Result<Option<(usize, u64)>, SourceError> {
        self.rows.locate(query, filter)
    }

    fn groups(
        &self,
        query: &Query,
        parent: &[Option<Owned>],
    ) -> Result<Vec<SourceGroup>, SourceError> {
        self.rows.groups(query, parent)
    }

    fn summary(&self, query: &Query) -> Result<Vec<Option<f64>>, SourceError> {
        self.rows.summary(query)
    }

    fn distinct(&self, query: &Query, column: &str, limit: usize) -> Result<Distinct, SourceError> {
        self.rows.distinct(query, column, limit)
    }

    fn can_write(&self) -> bool {
        self.dataset.store().can_write()
    }

    fn key_column(&self) -> Option<&str> {
        self.key.as_deref()
    }

    fn update(&self, id: u64, changes: &[Change]) -> Result<(), SourceError> {
        let cursor = self.dataset.collection();
        if cursor.cursor().map(|c| c as u64) != Some(id) {
            cursor.set_cursor(usize::try_from(id).ok());
        }
        if cursor.cursor().map(|c| c as u64) != Some(id) {
            return Err(SourceError::Backend(
                "another record is being changed; save it or cancel it first".to_string(),
            ));
        }
        self.save(changes, !self.dataset.state().get().can_modify())
    }

    fn insert(&self, values: &[Change]) -> Result<u64, SourceError> {
        let began = self.dataset.state().get() != DatasetState::Insert;
        if began {
            self.dataset.insert().map_err(SourceError::Backend)?;
        }
        self.save(values, began)?;
        Ok(self.dataset.collection().cursor().unwrap_or(0) as u64)
    }
}

/// What a grid last saw of its dataset, so that both stand on the same record
/// whatever the order, the filter or the groups the person chose in the grid.
#[derive(Default)]
pub struct GridFollow {
    rows: Option<Arc<DatasetRows>>,
    /// The rows were just read: the grid has to be put on the record.
    fresh: bool,
    query: Query,
    row: usize,
    record: Option<usize>,
}

impl GridFollow {
    /// The rows for the grid to read, when it has not read them yet or they changed.
    pub fn rows(&mut self, dataset: &DatasetAdapter) -> Option<Arc<DatasetRows>> {
        let current = self.rows.as_ref().is_some_and(|rows| {
            Arc::ptr_eq(rows.dataset.store(), dataset.store())
                && rows.revision == dataset.records_revision()
        });
        if current {
            return None;
        }
        let rows = Arc::new(DatasetRows::new(dataset));
        self.rows = Some(Arc::clone(&rows));
        self.fresh = true;
        Some(rows)
    }

    /// Puts grid and dataset on the same record, given the `query` the grid shows
    /// and the row it stands on. Returns the row the grid must go to, if another.
    ///
    /// A row the person picked moves the dataset. Everything else moves the grid:
    /// the dataset went to another record, the grid was sorted, or a record is
    /// being changed and may not be left.
    pub fn row(
        &mut self,
        dataset: &DatasetAdapter,
        query: Option<&Query>,
        row: usize,
    ) -> Option<usize> {
        let rows = Arc::clone(self.rows.as_ref()?);
        let query = query.map(Query::in_group_order).unwrap_or_default();
        let total = rows.count(&query).unwrap_or(0);
        let changing = dataset.state().get().can_modify();
        let records = dataset.collection();
        let ordered = self.query.filter == query.filter && self.query.sort == query.sort;
        let stands = !self.fresh && ordered && records.cursor() == self.record;
        if stands && row == self.row {
            return None;
        }
        // The new row a person writes in the grid itself is after the last one.
        if changing && row >= total {
            return None;
        }
        let picked = stands && !changing;
        if picked && let Some(record) = rows.record_at(&query, row) {
            records.set_cursor(Some(record));
        }
        let mut to = records.cursor().and_then(|r| rows.row_of(&query, r));
        if to.is_none() && !changing && total > 0 {
            // Its record is not among the rows shown: the dataset comes to the grid.
            let near = row.min(total - 1);
            records.set_cursor(rows.record_at(&query, near));
            to = Some(near);
        }
        self.fresh = false;
        self.query = query;
        self.record = records.cursor();
        self.row = to.unwrap_or(row);
        to.filter(|to| !picked || *to != row)
    }
}

/// The records of a dataset, as a chart reads them.
#[derive(Debug, Clone, Default)]
pub struct Records(Vec<DataRecord>);

impl Records {
    /// How many there are.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether there is none.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The text of `field` in the record `row`. Some databases give a name back in
    /// capitals, so the case of the letters does not matter.
    pub fn text(&self, row: usize, field: &str) -> Option<String> {
        let record = self.0.get(row)?;
        let mut fields = record.iter();
        record
            .get(field)
            .or_else(|| {
                fields.find_map(|(name, text)| name.eq_ignore_ascii_case(field).then_some(text))
            })
            .cloned()
    }
}

/// What a chart last read of its dataset.
#[derive(Default)]
pub struct ChartFollow {
    read: Option<(DatasetAdapter, u64, String)>,
}

impl ChartFollow {
    /// The records, when they were not read yet, changed, or are wanted for other
    /// `fields` than the last time.
    pub fn records(&mut self, dataset: &DatasetAdapter, fields: &str) -> Option<Records> {
        // Read before the records: a change in between is read again, never missed.
        let revision = dataset.records_revision();
        let current = self.read.as_ref().is_some_and(|(adapter, seen, asked)| {
            Arc::ptr_eq(adapter.store(), dataset.store()) && *seen == revision && asked == fields
        });
        if current {
            return None;
        }
        self.read = Some((dataset.clone(), revision, fields.to_string()));
        let collection = dataset.collection();
        Some(Records(collection.window(0, collection.len())))
    }
}
