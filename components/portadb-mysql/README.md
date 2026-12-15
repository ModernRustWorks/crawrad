# portadb-mysql

A PortaDB provider for MySQL and MariaDB through `sqlx`. Applications usually depend on `portadb` with the matching cargo feature (`sqlx-mysql`) instead of this crate directly.

Connection URLs use the standard `mysql://user:password@host:3306/database` form. MariaDB works with the same driver, and `mariadb://` URLs are recognised and rewritten to `mysql://` before connecting.
