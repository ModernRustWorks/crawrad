//! The tables of the snapshot of the schema kept in the project.

use std::path::Path;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use serde_json::Value;
use syn::{Ident, LitStr};

use crate::parse::{Column, Table};
use crate::write;

/// The names it is looked for by. The second is the one CrawRAD writes.
const FILES: [&str; 2] = ["fluentsql-schema.json", "portadb-schema.json"];
const VERSION: u64 = 1;

pub fn expand(file: Option<&LitStr>) -> syn::Result<TokenStream> {
    let span = file.map_or_else(Span::call_site, LitStr::span);
    let fail = |message: String| syn::Error::new(span, message);

    let project = std::env::var("CARGO_MANIFEST_DIR")
        .map_err(|error| fail(format!("CARGO_MANIFEST_DIR: {error}")))?;
    let project = Path::new(&project);
    let name = file.map_or_else(|| beside(project), LitStr::value);
    let path = project.join(&name);
    let text = std::fs::read_to_string(&path).map_err(|error| {
        fail(format!(
            "no schema snapshot at {} ({error}): write it, take it in CrawRAD with \
             Project > Refresh Schema Snapshot, or declare the tables with `table!`",
            path.display()
        ))
    })?;
    let tables = read(&text).map_err(|error| fail(format!("{}: {error}", path.display())))?;
    let tables = write::tables(&tables);
    let path = format!("/{name}");
    Ok(quote! {
        #tables
        // A new snapshot compiles this again.
        const _: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), #path));
    })
}

/// The snapshot that `project` has, or the name to ask for when it has none.
fn beside(project: &Path) -> String {
    let found = FILES.iter().find(|name| project.join(name).is_file());
    found.unwrap_or(&FILES[0]).to_string()
}

/// The tables of a snapshot, from its JSON.
pub fn read(text: &str) -> Result<Vec<Table>, String> {
    let snapshot: Value =
        serde_json::from_str(text).map_err(|error| format!("not a schema snapshot: {error}"))?;
    let version = snapshot["version"].as_u64().unwrap_or(0);
    if version != VERSION {
        return Err(format!(
            "schema snapshot version {version} is not {VERSION}, the one read here"
        ));
    }
    let dialect = snapshot["dialect"].as_str().unwrap_or("");
    let tables = snapshot["tables"]
        .as_object()
        .ok_or("a schema snapshot has `tables`")?;

    let mut taken = Vec::new();
    let mut found = Vec::new();
    for (name, table) in tables {
        let mut fields = Vec::new();
        let mut columns = Vec::new();
        for column in table["columns"].as_array().into_iter().flatten() {
            let name = column["name"]
                .as_str()
                .ok_or_else(|| format!("a column of `{name}` has no name"))?;
            let declared = column["type"].as_str().unwrap_or("");
            let kind = kind(dialect, declared);
            columns.push(Column {
                ident: ident(name, &mut fields),
                kind: Ident::new(kind, Span::call_site()),
                name: name.to_string(),
                own: own(dialect, kind, declared),
            });
        }
        found.push(Table {
            schema: None,
            ident: ident(name, &mut taken),
            name: name.clone(),
            columns,
        });
    }
    Ok(found)
}

/// `name` as Rust writes it, apart from the ones `taken` already.
fn ident(name: &str, taken: &mut Vec<String>) -> Ident {
    let base = snake(name);
    let mut text = base.clone();
    let mut n = 2;
    while taken.contains(&text) {
        text = format!("{base}_{n}");
        n += 1;
    }
    taken.push(text.clone());
    // A word Rust keeps for itself takes `r#`, and the four that cannot take it an `_`.
    syn::parse_str::<Ident>(&text)
        .or_else(|_| syn::parse_str::<Ident>(&format!("r#{text}")))
        .unwrap_or_else(|_| Ident::new(&format!("{text}_"), Span::call_site()))
}

/// `CustomerID`, `customer id` and `CUSTOMER_ID` as `customer_id`.
fn snake(name: &str) -> String {
    let letters: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, &c) in letters.iter().enumerate() {
        if !c.is_alphanumeric() {
            if !out.is_empty() && !out.ends_with('_') {
                out.push('_');
            }
            continue;
        }
        let before = i.checked_sub(1).map(|b| letters[b]);
        let after = letters.get(i + 1);
        let begins = c.is_uppercase()
            && before.is_some_and(|b| {
                b.is_lowercase()
                    || b.is_numeric()
                    || (b.is_uppercase() && after.is_some_and(|a| a.is_lowercase()))
            });
        if begins && !out.ends_with('_') {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    let out = out.trim_end_matches('_');
    if out.is_empty() || out.starts_with(char::is_numeric) {
        return format!("n{out}");
    }
    out.to_string()
}

/// The name PostgreSQL needs to take a text as a type of its own.
fn own(dialect: &str, kind: &str, declared: &str) -> Option<String> {
    let named = !declared.is_empty()
        && declared != "ARRAY"
        && declared.chars().all(|c| c.is_alphanumeric() || c == '_');
    (dialect == "postgres" && kind == "Other" && named).then(|| declared.to_string())
}

/// The kind of `declared`, a type as the database `dialect` writes it.
fn kind(dialect: &str, declared: &str) -> &'static str {
    let declared = declared.trim().to_ascii_lowercase();
    let base = declared
        .split(['(', ' '])
        .next()
        .unwrap_or_default()
        .to_string();
    let mysql = matches!(dialect, "mysql" | "mariadb");
    let array = declared.ends_with(']') || declared.starts_with('_');
    match base.as_str() {
        _ if array => "Other",
        "tinyint" if mysql => "Flag",
        "bool" | "boolean" => "Bool",
        // One bit in SQL Server; a field of bits elsewhere.
        "bit" if matches!(dialect, "mssql" | "sqlserver") => "Bool",
        "int" | "integer" | "bigint" | "smallint" | "tinyint" | "mediumint" | "int2" | "int4"
        | "int8" | "serial" | "bigserial" | "smallserial" | "year" => "Integer",
        "real" | "float" | "double" | "float4" | "float8" => "Real",
        "decimal" | "numeric" | "number" | "money" | "smallmoney" | "dec" => "Decimal",
        "char" | "character" | "varchar" | "nchar" | "nvarchar" | "varchar2" | "bpchar"
        | "text" | "ntext" | "tinytext" | "mediumtext" | "longtext" | "clob" | "citext"
        | "name" | "string" => "Text",
        "enum" | "set" if mysql => "Text",
        "date" => "Date",
        "time" | "timetz" => "Time",
        "datetime" | "datetime2" | "smalldatetime" | "datetimeoffset" | "timestamp"
        | "timestamptz" => "DateTime",
        "uuid" | "uniqueidentifier" => "Uuid",
        "json" | "jsonb" => "Json",
        "blob" if dialect == "firebird" && declared.ends_with("text") => "Text",
        "int128" => "Integer",
        "decfloat" => "Decimal",
        "blob" | "tinyblob" | "mediumblob" | "longblob" | "bytea" | "binary" | "varbinary"
        | "image" => "Bytes",
        _ => "Other",
    }
}

#[cfg(test)]
#[path = "test/snapshot/test.rs"]
mod tests;
