# portadb-firebird

A PortaDB provider for Firebird 3 and newer (proven on 5) through `rsfbclient`, in Rust alone: no `fbclient.dll` or `libfbclient.so` on the machine. Applications usually depend on `portadb` with the cargo feature `firebird` instead of this crate directly.

Connection URLs use the form `firebird://user:password@host:3050/database`, where the database is an alias of the server or the path of a file in it:

- `firebird://SYSDBA:secret@localhost/sales`
- `firebird://SYSDBA:secret@localhost/C:/data/sales.fdb`
- `firebird://SYSDBA:secret@localhost/var/lib/firebird/data/sales.fdb`

What the URL gives another meaning to is written by its number: `%40` for an `@` in the password. The text goes and comes in UTF-8, whatever the character set of the database.
