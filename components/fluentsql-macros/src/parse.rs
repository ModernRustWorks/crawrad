//! What [`table!`](crate::table) reads.

use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Expr, ExprLit, Ident, Lit, Meta, Token, braced};

/// A table to write.
pub struct Table {
    pub schema: Option<String>,
    /// Its name in the database.
    pub name: String,
    /// Its name in Rust.
    pub ident: Ident,
    pub columns: Vec<Column>,
}

/// A column of a [`Table`].
pub struct Column {
    pub name: String,
    pub ident: Ident,
    /// One of `fluentsql::types`.
    pub kind: Ident,
    /// The type's name in the database, when it is one of its own.
    pub own: Option<String>,
}

pub struct Tables(pub Vec<Table>);

impl Parse for Tables {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut tables = Vec::new();
        while !input.is_empty() {
            tables.push(input.parse()?);
        }
        Ok(Tables(tables))
    }
}

impl Parse for Table {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut schema = None;
        let mut name = None;
        for attribute in input.call(Attribute::parse_outer)? {
            if attribute.path().is_ident("schema") {
                schema = Some(text(&attribute)?);
            } else if attribute.path().is_ident("name") {
                name = Some(text(&attribute)?);
            } else {
                return Err(syn::Error::new_spanned(
                    attribute,
                    "a table takes `#[name = \"...\"]` and `#[schema = \"...\"]`",
                ));
            }
        }
        let ident: Ident = input.parse()?;
        let body;
        braced!(body in input);
        let columns = body.parse_terminated(Column::parse, Token![,])?;
        if columns.is_empty() {
            return Err(syn::Error::new(ident.span(), "a table has columns"));
        }
        Ok(Table {
            schema,
            name: name.unwrap_or_else(|| plain(&ident)),
            ident,
            columns: columns.into_iter().collect(),
        })
    }
}

impl Parse for Column {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut name = None;
        let mut own = None;
        for attribute in input.call(Attribute::parse_outer)? {
            if attribute.path().is_ident("name") {
                name = Some(text(&attribute)?);
            } else if attribute.path().is_ident("sql_type") {
                own = Some(text(&attribute)?);
            } else {
                return Err(syn::Error::new_spanned(
                    attribute,
                    "a column takes `#[name = \"...\"]` and `#[sql_type = \"...\"]`",
                ));
            }
        }
        let ident: Ident = input.parse()?;
        input.parse::<Token![:]>()?;
        Ok(Column {
            name: name.unwrap_or_else(|| plain(&ident)),
            ident,
            kind: input.parse()?,
            own,
        })
    }
}

/// The name without the `r#` of a word Rust keeps for itself.
fn plain(ident: &Ident) -> String {
    let text = ident.to_string();
    text.strip_prefix("r#").map_or(text.clone(), str::to_string)
}

fn text(attribute: &Attribute) -> syn::Result<String> {
    if let Meta::NameValue(pair) = &attribute.meta
        && let Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) = &pair.value
        && !text.value().is_empty()
    {
        return Ok(text.value());
    }
    Err(syn::Error::new_spanned(
        attribute,
        "a name in quotes goes here",
    ))
}
