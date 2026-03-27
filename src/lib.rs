//! Phone number lookup database with PQC encryption
//!
//! This library provides a secure database for storing and querying
//! phone number information with post-quantum cryptography encryption.

pub mod cli;
pub mod database;
pub mod encryption;
pub mod import;
pub mod models;
pub mod scrape;

pub use database::{DatabaseStats, ImportResult, PhoneDatabase};
pub use encryption::{check_pqc_available, decrypt_pqc, encrypt_pqc};
pub use import::{import_csv, import_file, import_json, import_text};
pub use models::{Database, PhoneEntry, PhoneRecord};
pub use scrape::{add_scraped_numbers, extract_phone_numbers, scrape_url};

/// Re-export common error type
pub type Result<T> = std::result::Result<T, Error>;

/// Main error type for the library
#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),
    #[error("Regex error: {0}")]
    Regex(#[from] regex::Error),
    #[error("Database error: {0}")]
    Database(String),
    #[error("Encryption error: {0}")]
    Encryption(String),
    #[error("Import error: {0}")]
    Import(String),
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("Invalid phone number: {0}")]
    InvalidPhoneNumber(String),
    #[error("Other error: {0}")]
    Other(String),
}
