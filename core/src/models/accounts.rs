use rusqlite::Row;
use serde::{Deserialize, Serialize};

use crate::models::utils::TimestampMs;

// TODO Убрать camelCase
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub account_id: i64,
    pub issuer: Option<String>,
    pub account_name: String,
    pub secret: String,
    pub digits: i64,
    pub interval: i64,
    pub created_at: TimestampMs,
}

impl Account {
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            account_id: row.get("account_id")?,
            issuer: row.get("issuer")?,
            account_name: row.get("account_name")?,
            secret: row.get("secret")?,
            digits: row.get("digits")?,
            interval: row.get("interval")?,
            created_at: row.get("created_at")?,
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountWithCode {
    pub account_id: i64,
    pub issuer: Option<String>,
    pub account_name: String,
    pub code: String,
    pub expires_at: u64,
    pub digits: i64,
    pub interval: i64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewAccount {
    pub issuer: Option<String>,
    pub account_name: String,
    pub secret: String,
    pub digits: Option<i64>,
    pub interval: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccount {
    pub account_name: Option<String>,
}
