use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A single phone number entry in the database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhoneEntry {
    /// Unique identifier for this entry
    pub id: Uuid,
    /// Phone number in international format (e.g., +56912345678)
    pub phone_number: String,
    /// SHA-256 hash of the phone number for indexing
    pub phone_hash: String,
    /// Encrypted owner information (PQC-encrypted)
    pub encrypted_info: String,
    /// Source of this information (e.g., "manual", "spam-list", "web-scraped")
    pub source: String,
    /// Additional notes about this entry
    pub notes: String,
    /// When this entry was added to the database
    pub added_date: DateTime<Utc>,
    /// When this entry was last updated
    pub last_updated: DateTime<Utc>,
}

/// Public record for display (without encrypted info)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhoneRecord {
    /// Phone number in international format
    pub phone_number: String,
    /// Source of this information
    pub source: String,
    /// Additional notes
    pub notes: String,
    /// When this entry was added
    pub added_date: DateTime<Utc>,
}

impl From<PhoneEntry> for PhoneRecord {
    fn from(entry: PhoneEntry) -> Self {
        PhoneRecord {
            phone_number: entry.phone_number,
            source: entry.source,
            notes: entry.notes,
            added_date: entry.added_date,
        }
    }
}

/// Database metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseMetadata {
    /// Version of the database schema
    pub version: String,
    /// When the database was created
    pub created: DateTime<Utc>,
    /// Total number of entries
    pub total_entries: usize,
}

/// Complete database structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Database {
    /// Database metadata
    pub metadata: DatabaseMetadata,
    /// All phone entries
    pub entries: Vec<PhoneEntry>,
}

impl Default for Database {
    fn default() -> Self {
        Self {
            metadata: DatabaseMetadata {
                version: "1.0".to_string(),
                created: Utc::now(),
                total_entries: 0,
            },
            entries: Vec::new(),
        }
    }
}
