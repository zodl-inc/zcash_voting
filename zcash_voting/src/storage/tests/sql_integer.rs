//! Conversion between `u64` values and SQLite's signed 64-bit integers.

use rusqlite::{Connection, Error};

use crate::storage::sql_integer::SqlU64;

const LARGEST_SAVED: u64 = i64::MAX as u64;

fn integer_table() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute("CREATE TABLE integers (value INTEGER NOT NULL)", [])
        .unwrap();
    conn
}

fn read_value(conn: &Connection) -> Result<u64, Error> {
    conn.query_row("SELECT value FROM integers", [], |row| row.get(0))
        .map(|SqlU64(value)| value)
}

#[test]
fn sql_u64_round_trips() {
    for value in [0, 1, LARGEST_SAVED] {
        let conn = integer_table();
        conn.execute("INSERT INTO integers VALUES (?1)", [SqlU64(value)])
            .unwrap();
        assert_eq!(read_value(&conn).unwrap(), value);
    }
}

#[test]
fn sql_u64_refuses_values_above_i64_max() {
    for value in [LARGEST_SAVED + 1, u64::MAX] {
        let conn = integer_table();
        let error = conn
            .execute("INSERT INTO integers VALUES (?1)", [SqlU64(value)])
            .unwrap_err();
        assert!(
            matches!(error, Error::ToSqlConversionFailure(_)),
            "{error:?}"
        );
        let saved_rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM integers", [], |row| row.get(0))
            .unwrap();
        assert_eq!(saved_rows, 0);
    }
}

#[test]
fn sql_u64_refuses_negative_values() {
    let conn = integer_table();
    conn.execute("INSERT INTO integers VALUES (-1)", [])
        .unwrap();
    let error = read_value(&conn).unwrap_err();
    assert!(
        matches!(error, Error::IntegralValueOutOfRange(0, -1)),
        "{error:?}"
    );
}
