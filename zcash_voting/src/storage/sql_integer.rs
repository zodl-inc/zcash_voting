//! Checked conversion between `u64` values and SQLite integers.

use rusqlite::{
    types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef},
    Error, ToSql,
};

/// A `u64` bound to a statement or read from a column.
///
/// SQLite integers are signed 64-bit values. Binding a value above `i64::MAX`
/// fails with [`Error::ToSqlConversionFailure`]. Reading a negative column
/// fails with [`Error::IntegralValueOutOfRange`].
///
/// The storage code uses this type because `rusqlite` 0.38 and later convert a
/// bare `u64` only with the feature `fallible_uint`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SqlU64(pub(crate) u64);

impl ToSql for SqlU64 {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        i64::try_from(self.0)
            .map(ToSqlOutput::from)
            .map_err(|error| Error::ToSqlConversionFailure(Box::new(error)))
    }
}

impl FromSql for SqlU64 {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let integer = value.as_i64()?;
        u64::try_from(integer)
            .map(Self)
            .map_err(|_| FromSqlError::OutOfRange(integer))
    }
}
