//! The Rust of a table.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::parse::Table;

pub fn tables(tables: &[Table]) -> TokenStream {
    tables.iter().map(table).collect()
}

fn table(table: &Table) -> TokenStream {
    let function = &table.ident;
    let name = &table.name;
    let of = match &table.schema {
        Some(schema) => quote!(::core::option::Option::Some(#schema)),
        None => quote!(::core::option::Option::None),
    };
    let plain = function.to_string();
    let plain = plain.strip_prefix("r#").unwrap_or(&plain);
    let table_type = format_ident!("{}Table", pascal(plain), span = function.span());
    let fields: Vec<_> = table.columns.iter().map(|c| &c.ident).collect();
    let kinds: Vec<_> = table.columns.iter().map(|c| &c.kind).collect();
    let names: Vec<_> = table.columns.iter().map(|c| &c.name).collect();
    let own: Vec<_> = table
        .columns
        .iter()
        .map(|c| c.own.as_ref().map(|own| quote!(.typed(#own))))
        .collect();
    let table_doc = format!("The columns of the table `{name}`.");
    let function_doc = format!("The table `{name}`.");
    let column_docs: Vec<_> = names.iter().map(|n| format!("The column `{n}`.")).collect();

    quote! {
        #[doc = #table_doc]
        #[derive(Debug, Clone, Copy)]
        pub struct #table_type {
            __source: ::fluentsql::Source,
            #(#[doc = #column_docs] pub #fields: ::fluentsql::Column<::fluentsql::types::#kinds>,)*
        }

        impl #table_type {
            /// The same table by another name, to have it twice in a query.
            #[must_use]
            pub const fn alias(self, name: &'static str) -> Self {
                #table_type {
                    __source: ::fluentsql::Source { name, ..self.__source },
                    #(#fields: ::fluentsql::Column::new(name, #names) #own,)*
                }
            }
        }

        impl ::fluentsql::Table for #table_type {
            fn source(&self) -> ::fluentsql::Source {
                self.__source
            }

            fn items(&self) -> ::std::vec::Vec<::fluentsql::Item> {
                let mut items = ::std::vec::Vec::new();
                #(items.extend(::fluentsql::Selection::items(self.#fields));)*
                items
            }
        }

        impl ::fluentsql::Selection for #table_type {
            fn items(self) -> ::std::vec::Vec<::fluentsql::Item> {
                ::fluentsql::Table::items(&self)
            }
        }

        #[doc = #function_doc]
        #[must_use]
        pub const fn #function() -> #table_type {
            #table_type {
                __source: ::fluentsql::Source { schema: #of, table: #name, name: #name },
                #(#fields: ::fluentsql::Column::new(#name, #names) #own,)*
            }
        }

        // A program uses the tables it needs, and is not warned of the others.
        const _: (fn() -> #table_type, fn(#table_type, &'static str) -> #table_type) =
            (#function, #table_type::alias);
    }
}

/// `order_items` as the name of a type: `OrderItems`.
fn pascal(name: &str) -> String {
    name.split('_')
        .filter(|part| !part.is_empty())
        .flat_map(|part| {
            let mut letters = part.chars();
            let first = letters.next().into_iter().flat_map(char::to_uppercase);
            first.chain(letters).collect::<Vec<_>>()
        })
        .collect()
}
