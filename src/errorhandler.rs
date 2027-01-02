use std::fs::read_to_string;

use anyhow::{Context, Error};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("Connection failed: {0}")]
    ConnectionError(String),
    #[error("Time Out: {0}")]
    TimeoutError(String),
    #[error("Record not found: {table}, with id {id}")]
    NotFound { table: String, id: i64 },
    #[error("Failed to run the transaction please check with your admin")]
    PermissionDenied,
}

impl DbError {
    pub fn is_recoverable(&self) -> bool {
        matches!(self, DbError::TimeoutError(_))
    }
}

pub fn run(query: String) -> Result<(), DbError> {
    if query.is_empty() {
        Err(DbError::NotFound {
            table: String::from("abc"),
            id: 1,
        })
    } else {
        Ok(())
    }
}

pub fn from_file(path: &str) -> Result<String, Error> {
    let content = read_to_string(path)
    .with_context(|| format!("Failed to read file {}", path))?;

    Ok(content)
}
