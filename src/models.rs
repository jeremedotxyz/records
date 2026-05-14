use serde::{Deserialize, Serialize};
use rusqlite::Connection;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Connection>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Record {
    pub id: Option<i64>,
    pub artist: String,
    pub album: String,
    pub year: String,
    pub genre: String,
    pub label: String,
    pub format: String,
    pub condition: String,
    pub pressing: String,
    pub price: f64,
    pub notes: String,
    pub added: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateRecord {
    pub artist: String,
    pub album: String,
    pub year: String,
    pub genre: String,
    pub label: String,
    pub format: String,
    pub condition: String,
    pub pressing: String,
    pub price: f64,
    pub notes: String,
}
