use crate::engine::Engine;
use crate::error::Error;
use crate::params;
use crate::{Database, Dialect};

/// Represents a versioned database schema migration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Migration {
    /// Monotonically increasing version number (e.g. 1, 2, 2026091601).
    pub version: i64,
    /// Descriptive name of the migration.
    pub name: &'static str,
    /// Forward DDL/DML script applied by this migration.
    pub up: &'static str,
    /// Rollback script reverting this migration.
    pub down: &'static str,
}

impl Migration {
    /// Constructs a new migration definition.
    #[must_use]
    pub const fn new(
        version: i64,
        name: &'static str,
        up: &'static str,
        down: &'static str,
    ) -> Self {
        Self {
            version,
            name,
            up,
            down,
        }
    }
}

/// The moment, as `YYYY-MM-DDTHH:MM:SSZ`.
fn utc_now() -> String {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    utc_text(since.map_or(0, |d| d.as_secs()))
}

/// `seconds` since 1970 as `YYYY-MM-DDTHH:MM:SSZ`.
fn utc_text(seconds: u64) -> String {
    // years counted from March of the year 0, so the leap day is the last one
    let days = seconds / 86_400 + 719_468;
    let (era, day_of_era) = (days / 146_097, days % 146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * from_march + 2) / 5 + 1;
    let month = if from_march < 10 {
        from_march + 3
    } else {
        from_march - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    let (hour, minute, second) = (seconds / 3_600 % 24, seconds / 60 % 60, seconds % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Transactional migration runner managing version history and schema evolution.
#[derive(Default, Clone, Debug)]
pub struct Migrator {
    migrations: Vec<Migration>,
}

impl Migrator {
    /// Constructs an empty migrator.
    #[must_use]
    pub fn new() -> Self {
        Self {
            migrations: Vec::new(),
        }
    }

    /// Appends a migration definition to the migration set.
    #[must_use]
    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, migration: Migration) -> Self {
        self.migrations.push(migration);
        self.migrations.sort_by_key(|m| m.version);
        self
    }

    /// Appends a migration definition using fluent builder naming.
    #[must_use]
    pub fn with_migration(self, migration: Migration) -> Self {
        self.add(migration)
    }

    /// Applies the pending migrations and answers how many they were. They are all in one
    /// transaction; in Firebird, which uses a new table only after it is committed, each has
    /// its own.
    pub async fn run(&self, engine: &Engine) -> Result<usize, Error> {
        let kept = Kept::of(engine.dialect());
        kept.make(engine).await?;
        let mut conn = engine.acquire().await?;
        let mut tx = conn.begin().await?;
        let applied: Vec<i64> = tx
            .query(&kept.all, &params![])
            .await?
            .into_iter()
            .filter_map(|row| row.get::<i64>("version").ok())
            .collect();

        let mut count = 0;
        for migration in &self.migrations {
            if applied.contains(&migration.version) {
                continue;
            }
            if kept.one_by_one && count > 0 {
                tx.commit().await?;
                tx = conn.begin().await?;
            }
            tx.execute(migration.up, &params![]).await?;
            let record = params![
                ("version", migration.version),
                ("name", migration.name),
                ("applied_at", utc_now())
            ];
            tx.execute(&kept.add, &record).await?;
            count += 1;
        }
        tx.commit().await?;
        Ok(count)
    }

    /// Rolls back the latest applied migration.
    /// Returns the rolled back version, or `None` if no migrations were applied.
    pub async fn rollback_last(&self, engine: &Engine) -> Result<Option<i64>, Error> {
        let kept = Kept::of(engine.dialect());
        let mut conn = engine.acquire().await?;
        let mut tx = conn.begin().await?;

        // Discover latest applied version
        let rows = tx.query(&kept.last, &params![]).await?;

        if rows.is_empty() {
            tx.rollback().await?;
            return Ok(None);
        }

        let latest_version: i64 = rows[0].get("version")?;
        let migration = self
            .migrations
            .iter()
            .find(|m| m.version == latest_version)
            .ok_or_else(|| {
                Error::ConfigurationError(format!(
                    "migration definition for applied version {latest_version} not found in migrator"
                ))
            })?;

        // Execute migration DOWN
        tx.execute(migration.down, &params![]).await?;

        // Remove from tracking table
        tx.execute(&kept.remove, &params![("version", latest_version)])
            .await?;

        tx.commit().await?;
        Ok(Some(latest_version))
    }
}

/// The table of the migrations that were applied, in the SQL of one database.
struct Kept {
    /// Makes the table when it is not there.
    make: String,
    all: String,
    last: String,
    add: String,
    remove: String,
    /// Whether each migration needs a transaction of its own.
    one_by_one: bool,
}

impl Kept {
    fn of(dialect: &(dyn Dialect + Send + Sync)) -> Self {
        let database = dialect.database();
        let quote = |name: &str| dialect.quote_identifier(name);
        // The others keep the names as they were written before Firebird was here.
        let (table, version, name, at) = if database == Database::Firebird {
            (
                quote("_dataengine_migrations"),
                quote("version"),
                quote("name"),
                quote("applied_at"),
            )
        } else {
            let plain = |name: &str| name.to_string();
            (
                plain("_dataengine_migrations"),
                plain("version"),
                plain("name"),
                plain("applied_at"),
            )
        };
        let text = match database {
            Database::SqlServer => "NVARCHAR(400)",
            Database::Firebird => "VARCHAR(400)",
            _ => "TEXT",
        };
        // Firebird wants the `NOT NULL` of a key written.
        let columns = format!(
            "({version} BIGINT NOT NULL PRIMARY KEY, {name} {text} NOT NULL, {at} {text} NOT NULL)"
        );
        let make = match database {
            Database::SqlServer => {
                format!("IF OBJECT_ID(N'{table}') IS NULL CREATE TABLE {table} {columns}")
            }
            Database::Firebird => format!(
                "EXECUTE BLOCK AS BEGIN IF (NOT EXISTS (SELECT 1 FROM RDB$RELATIONS WHERE \
                 RDB$RELATION_NAME = '_dataengine_migrations')) THEN \
                 EXECUTE STATEMENT 'CREATE TABLE {table} {columns}'; END"
            ),
            _ => format!("CREATE TABLE IF NOT EXISTS {table} {columns}"),
        };
        let one = dialect.page(Some(1), None, true);
        Self {
            make,
            all: format!("SELECT {version} FROM {table} ORDER BY {version}"),
            last: format!("SELECT {version} FROM {table} ORDER BY {version} DESC{one}"),
            add: format!(
                "INSERT INTO {table} ({version}, {name}, {at}) VALUES (:version, :name, :applied_at)"
            ),
            remove: format!("DELETE FROM {table} WHERE {version} = :version"),
            one_by_one: database == Database::Firebird,
        }
    }

    async fn make(&self, engine: &Engine) -> Result<(), Error> {
        engine.execute(&self.make, &params![]).await.map(drop)
    }
}

#[cfg(test)]
#[path = "test/migration/test.rs"]
mod tests;
