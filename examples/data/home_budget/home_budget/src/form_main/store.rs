//! Where the budget is kept: one SQLite file in the folder of the user.

use crawrad_binding::PortaDbBridge;
use crawrad_runtime::data_dir::data_dir;

/// What the database went through since the first version. Never change a step
/// already delivered: add another one at the end.
const STEPS: [(&str, &str); 1] = [("accounts, categories and entries", FIRST)];

const FIRST: &str = "
    CREATE TABLE accounts (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL UNIQUE CHECK (trim(name) <> '')
    );
    CREATE TABLE categories (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL UNIQUE CHECK (trim(name) <> '')
    );
    CREATE TABLE entries (
        id INTEGER PRIMARY KEY,
        day TEXT NOT NULL,
        description TEXT NOT NULL,
        kind TEXT NOT NULL CHECK (kind IN ('Expense', 'Income')),
        category TEXT,
        account TEXT,
        amount NUMERIC NOT NULL CHECK (amount > 0)
    );
    CREATE INDEX entries_by_day ON entries (day);
    CREATE TRIGGER account_renamed AFTER UPDATE OF name ON accounts BEGIN
        UPDATE entries SET account = NEW.name WHERE account = OLD.name;
    END;
    CREATE TRIGGER category_renamed AFTER UPDATE OF name ON categories BEGIN
        UPDATE entries SET category = NEW.name WHERE category = OLD.name;
    END;
    INSERT INTO accounts (name) VALUES ('Wallet'), ('Bank');
    INSERT INTO categories (name) VALUES
        ('Food'), ('Home'), ('Transport'), ('Health'), ('Leisure'), ('Salary'), ('Other');
";

/// The address of the database, for a `Connection`.
pub fn url() -> String {
    let file = data_dir("Home Budget").join("home_budget.db");
    format!("sqlite:{}", file.display())
}

/// Creates the tables the first time, and brings an older file up to date.
pub fn prepare(url: &str) -> Result<(), String> {
    PortaDbBridge::migrate(url, &STEPS).map(|_| ())
}

#[cfg(test)]
#[path = "../test/store/test.rs"]
mod tests;
