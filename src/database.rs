//! Phone number database management
//!
//! This module provides the main database functionality for storing
//! and querying phone number information.

use chrono::Utc;
use hex;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;
use uuid::Uuid;

use crate::encryption;
use crate::models::{Database, DatabaseMetadata, PhoneEntry, PhoneRecord};
use crate::Error;

/// Main database manager
pub struct PhoneDatabase {
    db_path: String,
    database: Database,
}

impl PhoneDatabase {
    /// Create a new PhoneDatabase with the given file path
    pub fn new(db_path: &str) -> crate::Result<Self> {
        let database = if Path::new(db_path).exists() {
            Self::load_from_file(db_path)?
        } else {
            Database::default()
        };

        Ok(Self {
            db_path: db_path.to_string(),
            database,
        })
    }

    /// Load database from file
    fn load_from_file(db_path: &str) -> crate::Result<Database> {
        let data = fs::read_to_string(db_path)?;
        let database: Database = serde_json::from_str(&data)?;
        Ok(database)
    }

    /// Save database to file
    pub fn save(&self) -> crate::Result<()> {
        // Update metadata
        let mut metadata = self.database.metadata.clone();
        metadata.total_entries = self.database.entries.len();

        let data = serde_json::to_string_pretty(&self.database)?;
        fs::write(&self.db_path, data)?;
        Ok(())
    }

    /// Create hash of phone number for indexing
    pub fn hash_phone_number(phone_number: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(phone_number.as_bytes());
        let result = hasher.finalize();
        hex::encode(result)
    }

    /// Add a new phone number entry to the database
    pub fn add_entry(
        &mut self,
        phone_number: &str,
        owner_info: &str,
        source: &str,
        notes: &str,
    ) -> crate::Result<Uuid> {
        // Validate phone number (basic check)
        if phone_number.trim().is_empty() {
            return Err(Error::InvalidPhoneNumber(
                "Phone number cannot be empty".to_string(),
            ));
        }

        // Check if already exists
        if self.search_by_number_exact(phone_number).is_some() {
            return Err(Error::Database(format!(
                "Phone number {} already exists",
                phone_number
            )));
        }

        // Encrypt owner information
        let encrypted_info = encryption::encrypt_pqc(owner_info)?;

        // Create entry
        let entry = PhoneEntry {
            id: Uuid::new_v4(),
            phone_number: phone_number.to_string(),
            phone_hash: Self::hash_phone_number(phone_number),
            encrypted_info,
            source: source.to_string(),
            notes: notes.to_string(),
            added_date: Utc::now(),
            last_updated: Utc::now(),
        };

        // Add to database
        self.database.entries.push(entry.clone());

        // Update metadata
        self.database.metadata.total_entries = self.database.entries.len();

        // Save to disk
        self.save()?;

        Ok(entry.id)
    }

    /// Search for entries by exact phone number match
    pub fn search_by_number_exact(&self, phone_number: &str) -> Option<PhoneEntry> {
        let hash = Self::hash_phone_number(phone_number);
        self.database
            .entries
            .iter()
            .find(|entry| entry.phone_number == phone_number || entry.phone_hash == hash)
            .cloned()
    }

    /// Search for entries by partial phone number match
    pub fn search_by_number_partial(&self, partial: &str) -> Vec<PhoneRecord> {
        self.database
            .entries
            .iter()
            .filter(|entry| entry.phone_number.contains(partial))
            .map(|entry| PhoneRecord::from(entry.clone()))
            .collect()
    }

    /// Get all entries in the database
    pub fn get_all_entries(&self) -> Vec<PhoneRecord> {
        self.database
            .entries
            .iter()
            .map(|entry| PhoneRecord::from(entry.clone()))
            .collect()
    }

    /// Get database statistics
    pub fn get_stats(&self) -> DatabaseStats {
        let sources: Vec<String> = self
            .database
            .entries
            .iter()
            .map(|entry| entry.source.clone())
            .collect();
        let unique_sources: std::collections::HashSet<String> = sources.into_iter().collect();

        DatabaseStats {
            total_entries: self.database.entries.len(),
            unique_sources: unique_sources.len(),
            oldest_entry: self
                .database
                .entries
                .iter()
                .map(|entry| entry.added_date)
                .min(),
            newest_entry: self
                .database
                .entries
                .iter()
                .map(|entry| entry.added_date)
                .max(),
        }
    }

    /// Import multiple entries from an iterator
    pub fn import_entries<I>(
        &mut self,
        entries: I,
        on_progress: Option<Box<dyn Fn(usize, usize)>>,
    ) -> crate::Result<ImportResult>
    where
        I: IntoIterator<Item = (String, String, String, String)>, // (phone, owner, source, notes)
    {
        let mut imported = 0;
        let mut skipped = 0;
        let mut errors = 0;

        let entries_vec: Vec<_> = entries.into_iter().collect();
        let total = entries_vec.len();

        for (i, (phone, owner, source, notes)) in entries_vec.into_iter().enumerate() {
            if let Some(ref callback) = on_progress {
                callback(i + 1, total);
            }

            match self.add_entry(&phone, &owner, &source, &notes) {
                Ok(_) => imported += 1,
                Err(Error::Database(_)) => skipped += 1, // Duplicate
                Err(_) => errors += 1,
            }
        }

        Ok(ImportResult {
            imported,
            skipped,
            errors,
        })
    }
}

/// Database statistics
#[derive(Debug, Clone)]
pub struct DatabaseStats {
    pub total_entries: usize,
    pub unique_sources: usize,
    pub oldest_entry: Option<chrono::DateTime<Utc>>,
    pub newest_entry: Option<chrono::DateTime<Utc>>,
}

/// Result of an import operation
#[derive(Debug, Clone)]
pub struct ImportResult {
    pub imported: usize,
    pub skipped: usize,
    pub errors: usize,
}
