//! From the query to the text of each database. Every difference between them is here.

use crate::change::{Assignment, Delete, Insert, Reach, Update};
use crate::condition::Test;
use crate::dialect::{Dialect, Placeholders, text_size};
use crate::error::Error;
use crate::expr::{Kind, Node, Piece};
use crate::func::Func;
use crate::query::Statement;
use crate::select::{Among, Body, Core, Item, JoinKind, Order, Set, SetOp};
use crate::table::{Reads, Related, Source, With};
use crate::value::Value;

mod define;

/// A stretch of the statement. The parameters are numbered only when it is whole, for a
/// `WITH` is written after what uses it and stands before.
#[derive(Debug)]
enum Part {
    Text(String),
    Param(Value),
}

/// A table the query can read columns of.
#[derive(Debug)]
struct Scope {
    name: &'static str,
    /// The columns, when it is a query and they are known.
    columns: Option<Vec<String>>,
}

/// The statement so far.
#[derive(Debug)]
pub struct Writer {
    dialect: Dialect,
    placeholders: Placeholders,
    parts: Vec<Part>,
    /// The tables of each query that is open, the innermost last.
    open: Vec<Vec<Scope>>,
    with: Vec<(With, Vec<Part>)>,
    /// The named queries that are being written and read themselves, the innermost last.
    itself: Vec<&'static str>,
    /// Where in `parts` the `WITH` goes.
    with_at: usize,
    /// Equal values are one parameter: SQL Server groups by an expression only when it is,
    /// letter by letter, the one selected.
    shares: bool,
    /// The values are written in the SQL: what makes a table takes no parameter.
    literal: bool,
    /// The columns are written without their table, which is the only one there is.
    bare: bool,
}

/// The rows to leave out and to give, as a database counts them.
fn rows(count: u64) -> Value {
    Value::Integer(i64::try_from(count).unwrap_or(i64::MAX))
}

impl Writer {
    pub(crate) fn new(dialect: Dialect, placeholders: Placeholders) -> Self {
        Writer {
            dialect,
            placeholders,
            parts: Vec::new(),
            open: Vec::new(),
            with: Vec::new(),
            itself: Vec::new(),
            with_at: 0,
            shares: false,
            literal: false,
            bare: false,
        }
    }

    pub(crate) fn finish(mut self) -> Result<Statement, Error> {
        let after = self.parts.split_off(self.with_at);
        let with = std::mem::take(&mut self.with);
        let count = with.len();
        // Said once, for all of them. SQL Server finds it out by itself.
        let recursive = self.dialect != Dialect::SqlServer
            && with.iter().any(|(with, _)| with.reads == Reads::Itself);
        let first = if recursive {
            "WITH RECURSIVE "
        } else {
            "WITH "
        };
        for (i, (with, parts)) in with.into_iter().enumerate() {
            self.push(if i == 0 { first } else { ", " });
            self.name(with.with);
            self.push(" AS (");
            self.parts.extend(parts);
            self.push(")");
            if i + 1 == count {
                self.push(" ");
            }
        }
        self.parts.extend(after);

        let mut sql = String::new();
        let mut params: Vec<Value> = Vec::new();
        for part in self.parts {
            match part {
                Part::Text(text) => sql.push_str(&text),
                Part::Param(value) => {
                    let same = self
                        .shares
                        .then(|| params.iter().position(|param| *param == value))
                        .flatten();
                    let n = same.unwrap_or_else(|| {
                        params.push(value);
                        params.len() - 1
                    }) + 1;
                    match (self.placeholders, self.dialect) {
                        (Placeholders::Named, _) => sql.push_str(&format!(":p{n}")),
                        (_, Dialect::Postgres) => sql.push_str(&format!("${n}")),
                        (_, Dialect::SqlServer) => sql.push_str(&format!("@p{n}")),
                        (_, Dialect::Sqlite | Dialect::MySql | Dialect::Firebird) => sql.push('?'),
                    }
                }
            }
        }
        let bytes: usize = params.iter().map(|value| self.dialect.bytes(value)).sum();
        if params.len() > self.dialect.most_params() || bytes > self.dialect.most_bytes() {
            return Err(Error::TooMany(self.dialect));
        }
        Ok(Statement { sql, params })
    }

    fn push(&mut self, text: &str) {
        if let Some(Part::Text(last)) = self.parts.last_mut() {
            last.push_str(text);
        } else {
            self.parts.push(Part::Text(text.to_string()));
        }
    }

    fn name(&mut self, name: &str) {
        let quoted = self.dialect.quote(name);
        self.push(&quoted);
    }

    /// Each of `items` by `write`, with commas between.
    fn list<T>(
        &mut self,
        items: impl IntoIterator<Item = T>,
        mut write: impl FnMut(&mut Self, T) -> Result<(), Error>,
    ) -> Result<(), Error> {
        for (i, item) in items.into_iter().enumerate() {
            if i > 0 {
                self.push(", ");
            }
            write(self, item)?;
        }
        Ok(())
    }

    fn unsupported(&self, what: &'static str) -> Error {
        Error::Unsupported {
            dialect: self.dialect,
            what,
        }
    }

    pub(crate) fn query(&mut self, body: &Body) -> Result<(), Error> {
        self.body(body, true)
    }

    /// A query inside another. Its order matters only to the page it takes.
    fn nested(&mut self, body: &Body) -> Result<(), Error> {
        self.push("(");
        self.body(body, body.is_paged())?;
        self.push(")");
        Ok(())
    }

    /// A query as a table without a name: where a database takes no parentheses, or no
    /// `LIMIT`, it takes this.
    fn whole_of(&mut self, body: &Body) -> Result<(), Error> {
        self.push("SELECT * FROM ");
        self.nested(body)?;
        self.push(" AS ");
        self.name("part");
        Ok(())
    }

    fn body(&mut self, body: &Body, ordered: bool) -> Result<(), Error> {
        let top = self.top(body);
        self.open.push(Vec::new());
        match &body.from {
            Set::One(core) => self.core(core, top)?,
            Set::Two { left, op, right } => {
                if let Some(count) = top {
                    self.push("SELECT TOP (");
                    self.placeholder(rows(count));
                    self.push(") * FROM (");
                }
                self.two(left, *op, right)?;
                if top.is_some() {
                    self.push(") AS ");
                    self.name("part");
                }
            }
        }
        if ordered && !body.order.is_empty() {
            self.push(" ORDER BY ");
            self.list(&body.order, |w, order| w.order(order, body))?;
        }
        if top.is_none() {
            self.page(body)?;
        }
        self.open.pop();
        Ok(())
    }

    fn two(&mut self, left: &Body, op: SetOp, right: &Body) -> Result<(), Error> {
        even(left.items().len(), right.items().len())?;
        // The queries are read from the left, except that `INTERSECT` goes first in every
        // database but SQLite.
        let goes_first = matches!(&left.from, Set::Two { op: before, .. }
            if op == SetOp::Intersect && *before != SetOp::Intersect);
        if goes_first {
            self.whole_of(left)?;
        } else {
            self.first(left)?;
        }
        if self.dialect == Dialect::Firebird {
            match op {
                SetOp::Union | SetOp::UnionAll => {}
                SetOp::Intersect => {
                    return Err(self.unsupported("`intersect`; `exists` in a `filter` says it"));
                }
                SetOp::Except => {
                    return Err(self.unsupported("`except`; `!exists` in a `filter` says it"));
                }
            }
        }
        self.push(op.text());
        if !right.is_paged() && matches!(right.from, Set::One(_)) {
            self.body(right, false)
        } else {
            self.whole_of(right)
        }
    }

    /// The query that others are put after.
    fn first(&mut self, body: &Body) -> Result<(), Error> {
        if body.is_paged() {
            self.whole_of(body)
        } else {
            self.body(body, false)
        }
    }

    fn core(&mut self, core: &Core, top: Option<u64>) -> Result<(), Error> {
        let from = core.from.as_ref().ok_or(Error::NoTable)?;
        if core.items.is_empty() {
            return Err(Error::NoColumns);
        }
        // The columns come before the tables in the text, and may be of any of them.
        self.enter(from)?;
        for join in &core.joins {
            self.enter(&join.relation)?;
        }

        self.push("SELECT ");
        if core.distinct {
            self.push("DISTINCT ");
        }
        if let Some(count) = top {
            self.push("TOP (");
            self.placeholder(rows(count));
            self.push(") ");
        }
        self.list(&core.items, Self::item)?;

        // A join sees the tables before it and its own, never the ones after.
        let mut later = self
            .open
            .last_mut()
            .map(|open| open.split_off(1))
            .unwrap_or_default()
            .into_iter();
        self.push(" FROM ");
        self.relation(from);
        for join in &core.joins {
            if let (Some(open), Some(scope)) = (self.open.last_mut(), later.next()) {
                open.push(scope);
            }
            self.push(match join.kind {
                JoinKind::Inner => " JOIN ",
                JoinKind::Left => " LEFT JOIN ",
                JoinKind::Right => " RIGHT JOIN ",
                JoinKind::Full if self.dialect == Dialect::MySql => {
                    return Err(self.unsupported("FULL JOIN"));
                }
                JoinKind::Full => " FULL JOIN ",
                JoinKind::Cross => " CROSS JOIN ",
            });
            self.relation(&join.relation);
            if let Some(on) = &join.on {
                self.push(" ON ");
                self.test(&on.0)?;
            }
        }

        if let Some(filter) = &core.filter {
            self.push(" WHERE ");
            self.test(&filter.0)?;
        }
        if !core.group.is_empty() {
            self.push(" GROUP BY ");
            self.list(&core.group, |w, item| {
                // An expression with parameters is not the same to these databases
                // when written twice, so the place of the selected one stands for it.
                let place = (w.dialect != Dialect::SqlServer)
                    .then(|| place(&item.node, &core.items))
                    .flatten();
                match place {
                    Some(place) => w.push(&place.to_string()),
                    None => {
                        w.shares |= !matches!(item.node.0, Piece::Column { .. });
                        w.node(&item.node)?;
                    }
                }
                Ok(())
            })?;
        }
        if let Some(having) = &core.having {
            self.push(" HAVING ");
            self.test(&having.0)?;
        }
        Ok(())
    }

    fn order(&mut self, order: &Order, body: &Body) -> Result<(), Error> {
        let mut at = place(&order.node, body.items());
        if let (Piece::Output(name), Set::Two { .. }, Dialect::Firebird) =
            (&order.node.0, &body.from, self.dialect)
        {
            // There a union is put in order only by the place of its columns.
            at = body
                .items()
                .iter()
                .position(|item| item.output() == Some(name))
                .map(|at| at + 1);
        }
        match at {
            Some(place) => self.push(&place.to_string()),
            None => self.node(&order.node)?,
        }
        if order.descending {
            self.push(" DESC");
        }
        Ok(())
    }

    fn item(&mut self, item: &Item) -> Result<(), Error> {
        self.node(&item.node)?;
        if let Some(name) = &item.name {
            self.push(" AS ");
            self.name(name);
        }
        Ok(())
    }

    pub(crate) fn insert(&mut self, query: &Insert) -> Result<(), Error> {
        let mut columns = Vec::new();
        if let Some((items, _)) = &query.query {
            columns = own_columns(query.into, items)?;
        } else {
            let first = query.rows.first().ok_or(Error::NoRows)?;
            checked(query.into, first)?;
            columns.extend(first.iter().map(|value| value.column));
            if query.rows.len() > self.dialect.most_rows() {
                return Err(Error::TooMany(self.dialect));
            }
        }
        if columns.is_empty() {
            return Err(Error::NoColumns);
        }

        let conflict = query
            .conflict
            .as_ref()
            .map(|conflict| {
                let key = own_columns(query.into, &conflict.key)?;
                let update = own_columns(query.into, &conflict.update)?;
                if key.is_empty() {
                    return Err(Error::NoColumns);
                }
                match key.iter().chain(&update).find(|c| !columns.contains(c)) {
                    Some(column) => Err(Error::NotInRow((*column).to_string())),
                    None => Ok((key, update)),
                }
            })
            .transpose()?;
        if let Some((key, update)) = &conflict
            && matches!(self.dialect, Dialect::SqlServer | Dialect::Firebird)
        {
            return self.merge(query, &columns, key, update);
        }

        self.push("INSERT INTO ");
        self.whole(query.into);
        self.push(" (");
        self.plain_names(&columns, "")?;
        self.push(")");
        if !query.returning.is_empty() && self.dialect == Dialect::SqlServer {
            self.push(" OUTPUT ");
            self.list(&query.returning, |w, item| w.inserted(item, query.into))?;
        }
        if let Some((items, body)) = &query.query {
            even(items.len(), body.items().len())?;
            self.push(" ");
            if matches!(self.dialect, Dialect::MySql | Dialect::Firebird) {
                // It takes a `WITH` before the query, and none before the `INSERT`.
                self.with_at = self.parts.len();
            }
            // On its own part, so that the `WITH` can come before it.
            self.parts.push(Part::Text(String::new()));
            if conflict.is_some() && self.dialect == Dialect::Sqlite {
                // It would read the `ON` of the conflict as that of a join.
                self.whole_of(body)?;
                self.push(" WHERE 1");
            } else {
                self.body(body, body.is_paged())?;
            }
        } else {
            self.push(" ");
            self.values(&query.rows, false)?;
        }
        if let Some((key, update)) = &conflict {
            self.conflict(key, update)?;
        }
        if !query.returning.is_empty() {
            match self.dialect {
                Dialect::SqlServer => {}
                Dialect::MySql => {
                    return Err(self.unsupported(
                        "`returning`; its `LAST_INSERT_ID()` gives the number of the new row",
                    ));
                }
                Dialect::Sqlite | Dialect::Postgres | Dialect::Firebird => {
                    self.push(" RETURNING ");
                    self.open.push(vec![Scope {
                        name: query.into.name,
                        columns: None,
                    }]);
                    self.list(&query.returning, Self::item)?;
                    self.open.pop();
                }
            }
        }
        Ok(())
    }

    fn conflict(&mut self, key: &[&str], update: &[&str]) -> Result<(), Error> {
        if self.dialect == Dialect::MySql {
            self.push(" ON DUPLICATE KEY UPDATE ");
            if update.is_empty() {
                // To be what it is already changes nothing.
                self.name(key[0]);
                self.push(" = ");
                self.name(key[0]);
                return Ok(());
            }
            return self.list(update, |w, column| {
                w.name(column);
                w.push(" = VALUES(");
                w.name(column);
                w.push(")");
                Ok(())
            });
        }
        self.push(" ON CONFLICT (");
        self.plain_names(key, "")?;
        if update.is_empty() {
            self.push(") DO NOTHING");
            return Ok(());
        }
        self.push(") DO UPDATE SET ");
        self.taken(update, "excluded")
    }

    /// `columns` with the values they have in `from`.
    fn taken(&mut self, columns: &[&str], from: &str) -> Result<(), Error> {
        self.list(columns, |w, column| {
            w.name(column);
            w.push(&format!(" = {from}."));
            w.name(column);
            Ok(())
        })
    }

    /// The insert that looks for the rows first, in SQL Server.
    fn merge(
        &mut self,
        query: &Insert,
        columns: &[&str],
        key: &[&str],
        update: &[&str],
    ) -> Result<(), Error> {
        self.push("MERGE INTO ");
        self.whole(query.into);
        if self.dialect == Dialect::SqlServer {
            // Held, so that no other gives it the same row between the look and the insert.
            self.push(" WITH (HOLDLOCK)");
        }
        self.push(" AS there USING (");
        if let Some((items, body)) = &query.query {
            even(items.len(), body.items().len())?;
            if self.dialect == Dialect::Firebird {
                self.with_at = self.parts.len();
            }
            self.parts.push(Part::Text(String::new()));
            self.body(body, body.is_paged())?;
        } else {
            self.values(&query.rows, true)?;
        }
        self.push(") AS given (");
        self.plain_names(columns, "")?;
        self.push(") ON ");
        for (i, column) in key.iter().enumerate() {
            self.push(if i > 0 { " AND there." } else { "there." });
            self.name(column);
            self.push(" = given.");
            self.name(column);
        }
        if !update.is_empty() {
            self.push(" WHEN MATCHED THEN UPDATE SET ");
            self.taken(update, "given")?;
        }
        self.push(" WHEN NOT MATCHED THEN INSERT (");
        self.plain_names(columns, "")?;
        self.push(") VALUES (");
        self.plain_names(columns, "given.")?;
        self.push(")");
        let server = self.dialect == Dialect::SqlServer;
        if !query.returning.is_empty() {
            self.push(if server { " OUTPUT " } else { " RETURNING " });
            self.list(&query.returning, |w, item| w.inserted(item, query.into))?;
        }
        if server {
            // The only statement that has to end so.
            self.push(";");
        }
        Ok(())
    }

    fn plain_names(&mut self, names: &[&str], before: &str) -> Result<(), Error> {
        self.list(names, |w, name| {
            w.push(before);
            w.name(name);
            Ok(())
        })
    }

    /// The new rows, right after an `INSERT INTO`, or `within` another statement.
    fn values(&mut self, rows: &[Vec<Assignment>], within: bool) -> Result<(), Error> {
        let first = &rows[0];
        // Firebird has only one row in a `VALUES`, and that only right after an `INSERT`.
        let asked = self.dialect == Dialect::Firebird && (rows.len() > 1 || within);
        if !asked {
            self.push("VALUES ");
        }
        for (i, row) in rows.iter().enumerate() {
            let w = &mut *self;
            let even = row.len() == first.len()
                && row
                    .iter()
                    .zip(first)
                    .all(|(a, b)| a.column == b.column && a.table == b.table);
            if !even {
                return Err(Error::UnevenRows { row: i + 1 });
            }
            w.push(match (asked, i) {
                (false, 0) => "(",
                (false, _) => ", (",
                (true, 0) => "SELECT ",
                (true, _) => " UNION ALL SELECT ",
            });
            // A new row has no column to read yet: no table is open.
            w.list(row, |w, value| w.node(&value.value))?;
            w.push(if asked { " FROM RDB$DATABASE" } else { ")" });
        }
        Ok(())
    }

    /// A column of a new row where it has a name of its own: `inserted` in SQL Server, and
    /// that of the table in a `MERGE` of Firebird.
    fn inserted(&mut self, item: &Item, into: Source) -> Result<(), Error> {
        let Piece::Column { table, name, .. } = &item.node.0 else {
            return Err(self.unsupported("`returning` of anything but a column"));
        };
        if *table != into.name {
            return Err(outside(table, name));
        }
        self.push(if self.dialect == Dialect::Firebird {
            "there."
        } else {
            "inserted."
        });
        self.name(name);
        if let Some(name) = &item.name {
            self.push(" AS ");
            self.name(name);
        }
        Ok(())
    }

    pub(crate) fn update(&mut self, query: &Update) -> Result<(), Error> {
        checked(query.table, &query.set)?;
        self.open.push(Vec::new());
        self.enter(&Related::Table(query.table))?;
        self.push("UPDATE ");
        let renamed = self.target(query.table);
        self.push(" SET ");
        self.list(&query.set, |w, value| {
            w.name(value.column);
            w.push(" = ");
            w.node(&value.value)
        })?;
        if renamed {
            self.push(" FROM ");
            self.source(query.table);
        }
        self.reach(&query.reach)?;
        self.without_with()
    }

    pub(crate) fn delete(&mut self, query: &Delete) -> Result<(), Error> {
        self.open.push(Vec::new());
        self.enter(&Related::Table(query.from))?;
        self.push("DELETE ");
        if !(self.dialect == Dialect::SqlServer && query.from.is_renamed()) {
            self.push("FROM ");
        }
        if self.target(query.from) {
            self.push(" FROM ");
            self.source(query.from);
        }
        self.reach(&query.reach)?;
        self.without_with()
    }

    /// An `UPDATE` and a `DELETE` of Firebird have no `WITH` before them.
    fn without_with(&self) -> Result<(), Error> {
        if self.dialect == Dialect::Firebird && !self.with.is_empty() {
            return Err(self.unsupported("`with` in an update or a delete"));
        }
        Ok(())
    }

    /// The table a change is made to. SQL Server says only its name here, and then where
    /// that name comes from: `true` when it is still to be said.
    fn target(&mut self, table: Source) -> bool {
        let later = self.dialect == Dialect::SqlServer && table.is_renamed();
        if later {
            self.name(table.name);
        } else {
            self.source(table);
        }
        later
    }

    fn reach(&mut self, reach: &Reach) -> Result<(), Error> {
        match reach {
            Reach::Unsaid => Err(Error::EveryRow),
            Reach::Every => Ok(()),
            Reach::Where(test) => {
                self.push(" WHERE ");
                self.test(&test.0)
            }
        }
    }

    /// The columns of `related` can be read from here on.
    fn enter(&mut self, related: &Related) -> Result<(), Error> {
        let scope = match related {
            Related::Table(source) => Scope {
                name: source.name,
                columns: None,
            },
            Related::With(with) => {
                if with.reads != Reads::Found {
                    self.register(with)?;
                } else if self.itself.last() != Some(&with.with) {
                    return Err(Error::NotItself(with.with));
                }
                Scope {
                    name: with.name,
                    columns: Some(with.columns()?),
                }
            }
        };
        if let Some(open) = self.open.last_mut() {
            if open
                .iter()
                .any(|before| before.name.eq_ignore_ascii_case(scope.name))
            {
                return Err(Error::RepeatedTable(scope.name.to_string()));
            }
            open.push(scope);
        }
        Ok(())
    }

    /// Writes the query of `with`, once, apart from the statement that uses it. The ones
    /// it uses itself come before.
    fn register(&mut self, with: &With) -> Result<(), Error> {
        if let Some((before, _)) = self.with.iter().find(|(w, _)| w.with == with.with) {
            return if before.body == with.body {
                Ok(())
            } else {
                Err(Error::RepeatedTable(with.with.to_string()))
            };
        }
        let parts = std::mem::take(&mut self.parts);
        let open = std::mem::take(&mut self.open);
        // What it begins with, and any other query, has no row of its own to read.
        let itself = std::mem::take(&mut self.itself);
        match (&with.body.from, with.reads) {
            (Set::Two { left, op, right }, Reads::Itself) => {
                self.first(left)?;
                self.push(op.text());
                even(left.items().len(), right.items().len())?;
                self.itself.push(with.with);
                self.body(right, false)?;
            }
            _ => self.body(&with.body, with.body.is_paged())?,
        }
        self.itself = itself;
        self.open = open;
        let body = std::mem::replace(&mut self.parts, parts);
        self.with.push((with.clone(), body));
        Ok(())
    }

    fn relation(&mut self, related: &Related) {
        match related {
            Related::Table(source) => self.source(*source),
            Related::With(with) => {
                self.name(with.with);
                if with.name != with.with {
                    self.push(" AS ");
                    self.name(with.name);
                }
            }
        }
    }

    /// The table by its full name.
    fn whole(&mut self, source: Source) {
        if let Some(schema) = source.schema {
            self.name(schema);
            self.push(".");
        }
        self.name(source.table);
    }

    fn source(&mut self, source: Source) {
        self.whole(source);
        if source.is_renamed() {
            self.push(" AS ");
            self.name(source.name);
        }
    }

    /// SQL Server says the first rows at the beginning. Its `FETCH` takes no zero, and a
    /// limit of zero is the same with or without an offset.
    fn top(&self, body: &Body) -> Option<u64> {
        let limit = body.limit?;
        let whole = body.offset.is_none_or(|offset| offset == 0) || limit == 0;
        (self.dialect == Dialect::SqlServer && whole).then_some(limit)
    }

    fn page(&mut self, body: &Body) -> Result<(), Error> {
        if self.dialect == Dialect::SqlServer {
            let Some(offset) = body.offset.filter(|offset| *offset > 0) else {
                return Ok(());
            };
            if body.order.is_empty() {
                return Err(self.unsupported("`offset` without an `order_by`"));
            }
            self.push(" OFFSET ");
            self.placeholder(rows(offset));
            self.push(" ROWS");
            if let Some(limit) = body.limit {
                self.push(" FETCH NEXT ");
                self.placeholder(rows(limit));
                self.push(" ROWS ONLY");
            }
            return Ok(());
        }
        if self.dialect == Dialect::Firebird {
            // The numbers of the first row and of the last, from 1.
            match (body.limit, body.offset) {
                (None, None) => {}
                (Some(limit), None) => {
                    self.push(" ROWS ");
                    self.placeholder(rows(limit));
                }
                (limit, Some(offset)) => {
                    self.push(" ROWS ");
                    self.placeholder(rows(offset.saturating_add(1)));
                    self.push(" TO ");
                    let last = limit.map_or(u64::MAX, |limit| offset.saturating_add(limit));
                    self.placeholder(rows(last));
                }
            }
            return Ok(());
        }
        match (body.limit, body.offset, self.dialect) {
            (Some(limit), ..) => {
                self.push(" LIMIT ");
                self.placeholder(rows(limit));
            }
            // These two have no offset without a limit: their manuals say to give one
            // that no table reaches.
            (None, Some(_), Dialect::Sqlite) => self.push(" LIMIT -1"),
            (None, Some(_), Dialect::MySql) => self.push(" LIMIT 18446744073709551615"),
            _ => {}
        }
        if let Some(offset) = body.offset {
            self.push(" OFFSET ");
            self.placeholder(rows(offset));
        }
        Ok(())
    }

    fn placeholder(&mut self, value: Value) {
        if self.literal {
            self.literal(&value);
        } else {
            self.parts.push(Part::Param(value));
        }
    }

    fn node(&mut self, node: &Node) -> Result<(), Error> {
        match &node.0 {
            Piece::Column { table, name, .. } => self.column(table, name)?,
            Piece::Null => self.push("NULL"),
            Piece::Output(name) => self.name(name),
            Piece::Call { func, args } => self.call(*func, args)?,
            Piece::Math { op, left, right } => {
                self.operand(left)?;
                self.push(op);
                self.operand(right)?;
            }
            Piece::Case { when, other } => {
                if when.is_empty() {
                    return Err(Error::EmptyCase);
                }
                self.push("CASE");
                for (test, value) in when {
                    self.push(" WHEN ");
                    self.test(test)?;
                    self.push(" THEN ");
                    self.node(value)?;
                }
                if let Some(other) = other {
                    self.push(" ELSE ");
                    self.node(other)?;
                }
                self.push(" END");
            }
            Piece::Query(body) => self.nested(body)?,
            Piece::Param { value, kind, own } => self.param(value, *kind, *own),
        }
        Ok(())
    }

    /// A column of the nearest table called `table`.
    fn column(&mut self, table: &'static str, name: &str) -> Result<(), Error> {
        let scope = self
            .open
            .iter()
            .rev()
            .flatten()
            .find(|scope| scope.name == table)
            .ok_or_else(|| outside(table, name))?;
        if let Some(columns) = &scope.columns
            && !columns.iter().any(|column| column == name)
        {
            return Err(Error::NoSuchColumn {
                table: table.to_string(),
                column: name.to_string(),
            });
        }
        if !self.bare {
            self.name(table);
            self.push(".");
        }
        self.name(name);
        Ok(())
    }

    /// A side of an operation, which keeps the parentheses it was written with.
    fn operand(&mut self, node: &Node) -> Result<(), Error> {
        if matches!(node.0, Piece::Math { .. }) {
            self.push("(");
            self.node(node)?;
            self.push(")");
            return Ok(());
        }
        self.node(node)
    }

    /// `before`, the arguments with commas between, and `after`.
    fn around(&mut self, before: &str, args: &[Node], after: &str) -> Result<(), Error> {
        self.push(before);
        self.list(args, |w, arg| w.node(arg))?;
        self.push(after);
        Ok(())
    }

    fn call(&mut self, func: Func, args: &[Node]) -> Result<(), Error> {
        use Dialect::{Firebird, MySql, Postgres, SqlServer, Sqlite};
        let whole = |kind| matches!(kind, Kind::Integer | Kind::Flag);
        let (before, after) = match (func, self.dialect) {
            (Func::CountRows, _) => ("COUNT(*", ")"),
            (Func::Count, _) => ("COUNT(", ")"),
            (Func::CountDistinct, _) => ("COUNT(DISTINCT ", ")"),
            // Each has its own idea of the type of a sum of whole numbers, and SQL Server
            // of its size: a sum past two thousand million is an error there.
            (Func::Sum(kind), Postgres) if whole(kind) => ("CAST(SUM(", ") AS bigint)"),
            (Func::Sum(kind), MySql) if whole(kind) => ("CAST(SUM(", ") AS SIGNED)"),
            (Func::Sum(kind), SqlServer) if whole(kind) => ("SUM(CAST(", " AS bigint))"),
            (Func::Sum(kind), Firebird) if whole(kind) => ("CAST(SUM(", ") AS BIGINT)"),
            (Func::Sum(_), _) => ("SUM(", ")"),
            // SQL Server gives the average of whole numbers without its decimals.
            (Func::Avg(kind), Postgres) if whole(kind) => ("CAST(AVG(", ") AS double precision)"),
            (Func::Avg(kind), MySql) if whole(kind) => ("CAST(AVG(", ") AS DOUBLE)"),
            (Func::Avg(kind), SqlServer) if whole(kind) => ("AVG(CAST(", " AS float))"),
            (Func::Avg(kind), Firebird) if whole(kind) => ("AVG(CAST(", " AS DOUBLE PRECISION))"),
            (Func::Avg(_), _) => ("AVG(", ")"),
            (Func::Min, _) => ("MIN(", ")"),
            (Func::Max, _) => ("MAX(", ")"),
            (Func::Lower, _) => ("LOWER(", ")"),
            (Func::Upper, _) => ("UPPER(", ")"),
            (Func::Trim, SqlServer) => ("LTRIM(RTRIM(", "))"),
            (Func::Trim, _) => ("TRIM(", ")"),
            // Characters: MySQL's `LENGTH` counts bytes, and SQL Server's leaves out the
            // spaces at the end.
            (Func::Length, MySql | Firebird) => ("CHAR_LENGTH(", ")"),
            (Func::Length, SqlServer) => ("(LEN(", " + N'.') - 1)"),
            (Func::Length, _) => ("LENGTH(", ")"),
            (Func::Concat, MySql) => ("CONCAT(", ")"),
            (Func::Concat, _) => {
                let between = if self.dialect == SqlServer {
                    " + "
                } else {
                    " || "
                };
                self.push("(");
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        self.push(between);
                    }
                    self.node(arg)?;
                }
                self.push(")");
                return Ok(());
            }
            (Func::Substring { start, length }, Firebird) => {
                let after = format!(" FROM {start} FOR {length})");
                return self.around("SUBSTRING(", args, &after);
            }
            (Func::Substring { start, length }, dialect) => {
                let name = if matches!(dialect, Sqlite) {
                    "SUBSTR("
                } else {
                    "SUBSTRING("
                };
                return self.around(name, args, &format!(", {start}, {length})"));
            }
            (Func::Replace, _) => ("REPLACE(", ")"),
            (Func::Coalesce, _) => ("COALESCE(", ")"),
            (Func::Abs, _) => ("ABS(", ")"),
            // PostgreSQL rounds to decimals only the exact numbers.
            (
                Func::Round {
                    kind: Kind::Real,
                    decimals,
                },
                Postgres,
            ) => {
                let after = format!(" AS numeric), {decimals}) AS double precision)");
                return self.around("CAST(ROUND(CAST(", args, &after);
            }
            (Func::Round { decimals, .. }, _) => {
                return self.around("ROUND(", args, &format!(", {decimals})"));
            }
            (Func::Year | Func::Month | Func::Day, dialect) => {
                let (name, letter) = match func {
                    Func::Year => ("YEAR", "Y"),
                    Func::Month => ("MONTH", "m"),
                    _ => ("DAY", "d"),
                };
                let (before, after) = match dialect {
                    Sqlite => (format!("CAST(strftime('%{letter}', "), ") AS INTEGER)"),
                    Postgres => (format!("CAST(EXTRACT({name} FROM "), ") AS integer)"),
                    MySql | SqlServer => (format!("{name}("), ")"),
                    Firebird => (format!("EXTRACT({name} FROM "), ")"),
                };
                return self.around(&before, args, after);
            }
            // SQLite keeps the time of Greenwich unless told; the others, that of the
            // server.
            (Func::Today, Sqlite) => ("DATE('now', 'localtime')", ""),
            (Func::Today, SqlServer) => ("CAST(SYSDATETIME() AS date)", ""),
            (Func::Today, _) => ("CURRENT_DATE", ""),
            (Func::Now, Sqlite) => ("DATETIME('now', 'localtime')", ""),
            (Func::Now, Postgres | Firebird) => ("LOCALTIMESTAMP", ""),
            (Func::Now, MySql) => ("NOW()", ""),
            (Func::Now, SqlServer) => ("SYSDATETIME()", ""),
        };
        self.around(before, args, after)
    }

    /// A value that travels as text says what it is, where the database would not find
    /// out: PostgreSQL compares no date with a text, and SQL Server reads one by the
    /// language of the connection.
    fn param(&mut self, value: &Value, kind: Kind, own: Option<&str>) {
        if self.dialect == Dialect::Firebird {
            self.told(value, kind);
            return;
        }
        let cast = match value {
            Value::Text(text) => self.cast(text, kind, own),
            _ => None,
        };
        let Some(cast) = cast else {
            self.placeholder(value.clone());
            return;
        };
        self.push("CAST(");
        self.placeholder(value.clone());
        if self.dialect == Dialect::Postgres {
            // A driver that asks the server for the type of the parameter hears `text`.
            self.push("::text");
        }
        self.push(" AS ");
        self.push(&cast);
        self.push(")");
    }

    /// A value and its type, for Firebird: it gives a parameter the type of what is beside
    /// it, so a text longer than the column is an error and not another text, and a number
    /// loses its decimals; and with nothing beside it, it gives none.
    fn told(&mut self, value: &Value, kind: Kind) {
        let mut value = value.clone();
        let name = match &mut value {
            Value::Integer(_) => "BIGINT".to_string(),
            Value::Real(_) => "DOUBLE PRECISION".to_string(),
            Value::Bool(_) => "BOOLEAN".to_string(),
            Value::Bytes(_) => "BLOB SUB_TYPE BINARY".to_string(),
            Value::Text(text) => match kind {
                Kind::Date => "DATE".to_string(),
                Kind::Time => {
                    *text = short_moment(text);
                    "TIME".to_string()
                }
                Kind::DateTime => {
                    *text = short_moment(text);
                    if zoned(text) {
                        "TIMESTAMP WITH TIME ZONE".to_string()
                    } else {
                        "TIMESTAMP".to_string()
                    }
                }
                Kind::Decimal => {
                    // More than 18 digits is another type, which Firebird 3 does not have.
                    let digits = text.bytes().filter(u8::is_ascii_digit).count();
                    let most = if digits > 18 { 38 } else { 18 };
                    format!("DECIMAL({most}, {})", scale(text, most))
                }
                _ => match text_size(text) {
                    Some(size) => format!("VARCHAR({size}) CHARACTER SET UTF8"),
                    None => "BLOB SUB_TYPE TEXT CHARACTER SET UTF8".to_string(),
                },
            },
        };
        self.push("CAST(");
        self.placeholder(value);
        self.push(" AS ");
        self.push(&name);
        self.push(")");
    }

    fn cast(&self, text: &str, kind: Kind, own: Option<&str>) -> Option<String> {
        use Dialect::{MySql, Postgres, SqlServer, Sqlite};
        if let (Postgres, Some(own)) = (self.dialect, own) {
            return Some(self.dialect.quote(own));
        }
        let name = match (self.dialect, kind) {
            (Postgres, Kind::Decimal) => "numeric",
            (Postgres, Kind::Date) => "date",
            (Postgres, Kind::Time) => "time",
            (Postgres, Kind::DateTime) if zoned(text) => "timestamptz",
            (Postgres, Kind::DateTime) => "timestamp",
            (Postgres, Kind::Uuid) => "uuid",
            (Postgres, Kind::Json) => "json",
            (SqlServer, Kind::Date) => "date",
            (SqlServer, Kind::Time) => "time",
            (SqlServer, Kind::DateTime) if zoned(text) => "datetimeoffset",
            (SqlServer, Kind::DateTime) => "datetime2",
            (SqlServer, Kind::Uuid) => "uniqueidentifier",
            (Sqlite, Kind::Decimal) => "NUMERIC",
            // As many decimals as were written, so none is lost.
            (MySql, Kind::Decimal) => return Some(format!("DECIMAL(65, {})", scale(text, 30))),
            (SqlServer, Kind::Decimal) => {
                return Some(format!("decimal(38, {})", scale(text, 38)));
            }
            _ => return None,
        };
        Some(name.to_string())
    }

    /// The left side of a comparison. PostgreSQL compares a type of its own, such as an
    /// enumeration, with a text only as text, unless the text can say it is of that type.
    fn left<'n>(
        &mut self,
        node: &Node,
        others: impl IntoIterator<Item = &'n Node>,
    ) -> Result<(), Error> {
        self.operand(node)?;
        let own = matches!(
            node.0,
            Piece::Column {
                kind: Kind::Other,
                own: None,
                ..
            }
        );
        let text = others.into_iter().any(|other| {
            matches!(
                other.0,
                Piece::Param {
                    value: Value::Text(_),
                    ..
                }
            )
        });
        if self.dialect == Dialect::Postgres && own && text {
            self.push("::text");
        }
        Ok(())
    }

    fn test(&mut self, test: &Test) -> Result<(), Error> {
        match test {
            Test::Compare { left, op, right } => {
                self.left(left, [right])?;
                self.push(" ");
                self.push(op);
                self.push(" ");
                self.operand(right)?;
            }
            Test::Between { node, low, high } => {
                self.left(node, [low, high])?;
                self.push(" BETWEEN ");
                self.operand(low)?;
                self.push(" AND ");
                self.operand(high)?;
            }
            Test::In { node, among } => match among {
                // `IN ()` is not SQL, and nothing is in an empty list.
                Among::Values(values) if values.is_empty() => self.push("1 = 0"),
                Among::Values(values) => {
                    self.left(node, values)?;
                    self.around(" IN (", values, ")")?;
                }
                Among::Query(body) => {
                    self.operand(node)?;
                    self.push(" IN ");
                    if self.dialect == Dialect::MySql && body.is_paged() {
                        // It takes no `LIMIT` right here, and one table further takes it.
                        self.push("(");
                        self.whole_of(body)?;
                        self.push(")");
                    } else {
                        self.nested(body)?;
                    }
                }
            },
            Test::Exists(body) => {
                self.push("EXISTS ");
                self.nested(body)?;
            }
            Test::Null { node, is } => {
                self.operand(node)?;
                self.push(if *is { " IS NULL" } else { " IS NOT NULL" });
            }
            Test::Like {
                node,
                pattern,
                around,
            } => {
                self.operand(node)?;
                self.push(" LIKE ");
                let whole = match around {
                    None => pattern.clone(),
                    Some((before, after)) => {
                        let plain = escaped(pattern, self.dialect);
                        format!("{before}{plain}{after}")
                    }
                };
                let whole = Value::Text(whole);
                if self.dialect == Dialect::Firebird {
                    self.told(&whole, Kind::Text);
                } else {
                    self.placeholder(whole);
                }
                if around.is_some() {
                    self.push(" ESCAPE '!'");
                }
            }
            Test::Is(node) => {
                self.node(node)?;
                let flag = matches!(
                    node.0,
                    Piece::Column {
                        kind: Kind::Flag,
                        ..
                    }
                );
                if flag {
                    self.push(" <> 0");
                } else if self.dialect == Dialect::SqlServer {
                    self.push(" = 1");
                }
            }
            Test::All(tests) => self.group(tests, " AND ")?,
            Test::Any(tests) => self.group(tests, " OR ")?,
            Test::Not(test) => {
                self.push("NOT (");
                self.test(test)?;
                self.push(")");
            }
        }
        Ok(())
    }

    fn group(&mut self, tests: &[Test], between: &str) -> Result<(), Error> {
        for (i, test) in tests.iter().enumerate() {
            if i > 0 {
                self.push(between);
            }
            let nested = matches!(test, Test::All(_) | Test::Any(_));
            if nested {
                self.push("(");
            }
            self.test(test)?;
            if nested {
                self.push(")");
            }
        }
        Ok(())
    }
}

/// The place among `items`, from 1, of what is not a plain column and is there already.
fn place(node: &Node, items: &[Item]) -> Option<usize> {
    if matches!(node.0, Piece::Column { .. } | Piece::Output(_)) {
        return None;
    }
    items
        .iter()
        .position(|item| item.node == *node)
        .map(|at| at + 1)
}

/// Two queries put together, or one and the columns it fills, are as many.
fn even(left: usize, right: usize) -> Result<(), Error> {
    if left == right {
        Ok(())
    } else {
        Err(Error::UnevenColumns { left, right })
    }
}

/// The names of `items`, which are columns of `table` and nothing else.
fn own_columns(table: Source, items: &[Item]) -> Result<Vec<&'static str>, Error> {
    items
        .iter()
        .map(|item| match &item.node.0 {
            Piece::Column {
                table: of, name, ..
            } if *of == table.name => Ok(*name),
            _ => Err(Error::OtherTable {
                table: table.name.to_string(),
                column: item.output().unwrap_or("an expression").to_string(),
            }),
        })
        .collect()
}

/// `column` is of the table `of`, and not of `table`.
fn outside_of(table: Source, of: &str, column: &str) -> Error {
    Error::OtherTable {
        table: table.name.to_string(),
        column: format!("{of}.{column}"),
    }
}

fn outside(table: &str, column: &str) -> Error {
    Error::TableNotInQuery {
        table: table.to_string(),
        column: column.to_string(),
    }
}

/// The values of a change are of columns of `table`, one for each.
fn checked(table: Source, values: &[Assignment]) -> Result<(), Error> {
    if values.is_empty() {
        return Err(Error::NoColumns);
    }
    for (i, value) in values.iter().enumerate() {
        if value.table != table.name {
            return Err(outside_of(table, value.table, value.column));
        }
        if values[..i]
            .iter()
            .any(|before| before.column == value.column)
        {
            return Err(Error::RepeatedColumn(value.column.to_string()));
        }
    }
    Ok(())
}

/// `text` with the letters a pattern gives a meaning to made plain, by a `!` before them.
/// Only SQL Server gives one to `[`; the others read `![` as the `[` it is, but Firebird,
/// which refuses it.
fn escaped(text: &str, dialect: Dialect) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '%' | '_' | '!') || c == '[' && dialect != Dialect::Firebird {
            out.push('!');
        }
        out.push(c);
    }
    out
}

/// A time as Firebird reads one: a space before the hour and before the distance from UTC,
/// and at most four digits of a second.
fn short_moment(text: &str) -> String {
    let text = text.trim();
    let Some(hour) = text.find(':') else {
        return text.to_string();
    };
    let (day, time) = text.split_at(hour.saturating_sub(2));
    let end = time.find(|c: char| !matches!(c, '0'..='9' | ':' | '.'));
    let (clock, zone) = time.split_at(end.unwrap_or(time.len()));
    let clock = match clock.split_once('.') {
        Some((clock, part)) => format!("{clock}.{}", &part[..part.len().min(4)]),
        None => clock.to_string(),
    };
    let day = day.trim_end_matches(['T', 't', ' ']);
    let zone = match zone.trim() {
        "Z" | "z" => "UTC",
        zone => zone,
    };
    [day, &clock, zone].join(" ").trim().to_string()
}

/// How many decimals `text` has, up to `most`.
fn scale(text: &str, most: usize) -> usize {
    text.trim()
        .split_once('.')
        .map_or(0, |(_, decimals)| decimals.len())
        .min(most)
}

/// Whether a day and time says its distance from UTC, as `2026-12-31T10:00:00-03:00` and
/// `...Z` do, and `2026-12-31 13:00:00 UTC`, as PortaDB reads one. Read as a time without one, it would be another moment.
fn zoned(text: &str) -> bool {
    text.split_once(':')
        .is_some_and(|(_, time)| time.contains(['+', '-', 'Z', 'z']) || time.ends_with("UTC"))
}
