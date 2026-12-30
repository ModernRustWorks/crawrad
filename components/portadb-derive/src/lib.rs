//! **`#[derive(FromRow)]`**: a row is decoded into a struct by the compiler,
//! not by hand (#154).
//!
//! # The boilerplate this removes, and why it was worse than most
//!
//! `portadb::row_ref::FromRow` is a TWO-PHASE trait, and deliberately:
//! `plan(columns)` resolves each column's index once per result set, and
//! `from_row(plan, row)` then decodes every row without looking a name up
//! again. That is what keeps a thousand-row query from doing a thousand
//! string comparisons per column.
//!
//! The cost of that design is paid by whoever writes the impl. For a struct of
//! three fields it is a second struct to hold the indices, a `plan` that calls
//! `column_index` once per field, and a `from_row` that calls `decode` once per
//! field -- about thirty lines that say nothing the field list did not already
//! say. The tests of `portadb` carried four of them by hand.
//!
//! **And the names are strings.** `column_index(columns, "nmae")` compiles.
//! It fails when somebody runs the query, which may be in front of a customer.
//! A derive takes the name from the field, so the compiler is the one spelling
//! it -- and `#[portadb(rename = "...")]` is there for the column that genuinely
//! does not match, which is the only case left where a string is written by a
//! person.
//!
//! # What this does NOT do
//!
//! It does not check the SQL, and it does not know your schema. A struct asking
//! for a column the query did not select still fails at `plan`, with the error
//! `column_index` already gives -- at the first row rather than the thousandth,
//! which is the most this layer can honestly promise. Checking a query against
//! a real schema is the other half of #154 and a decision of its own.

#![forbid(unsafe_code)]

use portadb_core::schema_snapshot::{SNAPSHOT_FILE, SchemaSnapshot};
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, Ident, LitStr, parse_macro_input, spanned::Spanned};

/// **Writes the `FromRow` impl for a struct with named fields.**
///
/// Each field becomes a column of the same name, looked up once per result set.
/// `#[portadb(rename = "db_name")]` on a field uses that name instead.
///
/// ```ignore
/// #[derive(FromRow)]
/// struct Person {
///     id: i64,
///     name: String,
///     #[portadb(rename = "biography")]
///     bio: Option<String>,
/// }
/// ```
///
/// A tuple struct, a unit struct, an enum or a union is REFUSED with a sentence
/// that says what to do instead: tuples already have a blanket impl in
/// `portadb-core`, so a derive on one would be a second answer to the same
/// question.
#[proc_macro_derive(FromRow, attributes(portadb))]
pub fn derive_from_row(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand(&input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// The impl, or the refusal, for one `#[derive(FromRow)]`.
fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let fields = named_fields(input)?;
    let name = &input.ident;
    let plan_name = format_ident!("{name}FromRowPlan");
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();

    let mut plan_fields = Vec::new();
    let mut plan_init = Vec::new();
    let mut decode_lines = Vec::new();
    let mut field_names = Vec::new();

    for field in fields {
        let ident = field
            .ident
            .clone()
            .ok_or_else(|| syn::Error::new(field.span(), "a named field is required here"))?;
        let column = column_name(field, &ident)?;
        let slot = format_ident!("{ident}_index");
        plan_fields.push(quote! { #slot: usize });
        plan_init.push(quote! {
            #slot: ::portadb::row_ref::column_index(columns, #column)?
        });
        decode_lines.push(quote! {
            let #ident = ::portadb::row_ref::decode(row, plan.#slot)?;
        });
        field_names.push(ident);
    }

    // The plan carries one `usize` per field and nothing else, so it is `Send`
    // without a bound and costs no allocation. It is generated beside the
    // struct rather than being a `Vec<usize>` because a named slot is what
    // makes the generated `from_row` readable in a backtrace.
    let visibility = &input.vis;
    Ok(quote! {
        #[doc(hidden)]
        #[derive(Debug, Clone, Copy)]
        #visibility struct #plan_name {
            #(#plan_fields,)*
        }

        impl #impl_generics ::portadb::row_ref::FromRow for #name #type_generics
        #where_clause
        {
            type Plan = #plan_name;

            fn plan(columns: &[::std::string::String])
                -> ::core::result::Result<Self::Plan, ::portadb::Error>
            {
                ::core::result::Result::Ok(#plan_name {
                    #(#plan_init,)*
                })
            }

            fn from_row<R: ::portadb::row_ref::RowRef + ?Sized>(
                plan: &Self::Plan,
                row: &R,
            ) -> ::core::result::Result<Self, ::portadb::Error> {
                #(#decode_lines)*
                ::core::result::Result::Ok(Self { #(#field_names,)* })
            }
        }
    })
}

/// The struct's named fields, or a refusal naming what to use instead.
fn named_fields(
    input: &DeriveInput,
) -> syn::Result<&syn::punctuated::Punctuated<syn::Field, syn::token::Comma>> {
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new(
            input.ident.span(),
            "FromRow can only be derived for a struct with named fields: \
             an enum has no column layout to resolve",
        ));
    };
    match &data.fields {
        Fields::Named(named) => Ok(&named.named),
        Fields::Unnamed(_) => Err(syn::Error::new(
            input.ident.span(),
            "FromRow can only be derived for a struct with named fields. \
             A tuple struct has no column names; plain tuples already implement \
             FromRow by position in portadb-core",
        )),
        Fields::Unit => Err(syn::Error::new(
            input.ident.span(),
            "FromRow can only be derived for a struct with named fields: \
             a unit struct decodes nothing, so implement it by hand if that is \
             really what you want",
        )),
    }
}

/// The column a field reads: its own name, or the one `rename` gives.
///
/// Every other `portadb` key is REFUSED rather than ignored. A misspelled
/// attribute that is silently dropped is a field quietly reading the wrong
/// column, which is the defect this whole derive exists to prevent.
fn column_name(field: &syn::Field, ident: &Ident) -> syn::Result<LitStr> {
    let mut found: Option<LitStr> = None;
    for attr in &field.attrs {
        if !attr.path().is_ident("portadb") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                let value: LitStr = meta.value()?.parse()?;
                if value.value().is_empty() {
                    return Err(meta.error("rename cannot be an empty column name"));
                }
                found = Some(value);
                return Ok(());
            }
            Err(meta.error("unknown portadb option; the only one is `rename = \"column\"`"))
        })?;
    }
    Ok(found.unwrap_or_else(|| LitStr::new(&ident.to_string(), ident.span())))
}

/// **Checks a SQL string against the project's schema snapshot at compile time.**
///
/// Reads `portadb-schema.json` from `CARGO_MANIFEST_DIR` and verifies that
/// every table and column named in the SQL exists in the snapshot. No
/// database connection is needed at build time. When the check passes, the
/// macro returns the SQL string literal unchanged as a `&'static str`.
///
/// ```ignore
/// let sql = query!("SELECT id, name FROM contacts WHERE id = :id");
/// ```
#[proc_macro]
pub fn query(input: TokenStream) -> TokenStream {
    let Ok(sql) = syn::parse::<LitStr>(input) else {
        return syn::Error::new(
            proc_macro2::Span::call_site(),
            "query! takes one SQL string literal",
        )
        .to_compile_error()
        .into();
    };
    expand_query(&sql, read_snapshot()).into()
}

fn read_snapshot() -> Result<String, String> {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .map_err(|err| format!("CARGO_MANIFEST_DIR is not set: {err}"))?;
    let path = std::path::Path::new(&manifest_dir).join(SNAPSHOT_FILE);
    std::fs::read_to_string(&path).map_err(|_| {
        format!(
            "no schema snapshot at {}: take one in the IDE with Project > Refresh Schema Snapshot",
            path.display()
        )
    })
}

fn expand_query(sql: &LitStr, snapshot: Result<String, String>) -> proc_macro2::TokenStream {
    let text = match snapshot {
        Ok(text) => text,
        Err(message) => return syn::Error::new(sql.span(), message).to_compile_error(),
    };
    let schema = match SchemaSnapshot::from_json(&text) {
        Ok(schema) => schema,
        Err(message) => return syn::Error::new(sql.span(), message).to_compile_error(),
    };
    if let Err(problems) = schema.check_sql(&sql.value()) {
        // In one line: a list of errors shows no more than the first of each.
        let message = format!(
            "the SQL does not match the schema snapshot: {}",
            problems.join("; ")
        );
        return syn::Error::new(sql.span(), message).to_compile_error();
    }
    quote! {
        {
            const _: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/portadb-schema.json"));
            #sql
        }
    }
}

#[cfg(test)]
#[path = "test/query/test.rs"]
mod query_test;
