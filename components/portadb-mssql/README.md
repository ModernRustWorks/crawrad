# portadb-mssql

A PortaDB provider for Microsoft SQL Server through `tiberius`. Applications usually depend on `portadb` with the matching cargo feature (`mssql`) instead of this crate directly.

Connection URLs use the `mssql://user:password@host:1433/database` or `sqlserver://user:password@host:1433/database` form. Query options `trust_server_certificate=true` and `encrypt=false` are supported.
