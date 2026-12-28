use jiff::Timestamp;
use rusqlite::{
    ToSql,
    types::{FromSql, FromSqlError},
};
use serde::{Deserialize, Serialize};
use std::ops::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(transparent)]
pub struct TimestampMs(pub Timestamp);

impl TimestampMs {
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    pub fn as_millis(&self) -> i64 {
        self.0.as_millisecond()
    }

    pub fn from_millis(ms: i64) -> Option<Self> {
        Timestamp::from_millisecond(ms).ok().map(Self)
    }
}

impl Deref for TimestampMs {
    type Target = Timestamp;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<Timestamp> for TimestampMs {
    fn from(ts: Timestamp) -> Self {
        Self(ts)
    }
}

impl From<TimestampMs> for Timestamp {
    fn from(ts: TimestampMs) -> Self {
        ts.0
    }
}

impl ToSql for TimestampMs {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        Ok(self.0.as_millisecond().into())
    }
}

impl FromSql for TimestampMs {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        let ms = value.as_i64()?;
        Timestamp::from_millisecond(ms)
            .map(TimestampMs)
            .map_err(|_| FromSqlError::OutOfRange(ms))
    }
}
