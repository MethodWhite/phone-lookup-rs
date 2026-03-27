//! Import phone numbers from various file formats

use csv;
use serde_json;
use std::fs;
use std::path::Path;

use crate::{Error, PhoneDatabase};

/// Import phone numbers from a CSV file
///
/// # Arguments
/// * `db` - Phone database to import into
/// * `filepath` - Path to CSV file
/// * `source_name` - Name to use as source for imported entries
/// * `has_header` - Whether the CSV has a header row
///
/// # CSV Format
/// Expected columns: phone_number,owner_info,notes (or similar)
pub fn import_csv(
    db: &mut PhoneDatabase,
    filepath: &str,
    source_name: &str,
    has_header: bool,
) -> crate::Result<crate::database::ImportResult> {
    let file = fs::File::open(filepath)?;
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(has_header)
        .from_reader(file);

    let mut entries = Vec::new();

    for result in rdr.records() {
        let record = result?;
        if record.len() < 1 {
            continue;
        }

        let phone_number = record[0].trim().to_string();
        if phone_number.is_empty() {
            continue;
        }

        let owner_info = if record.len() > 1 {
            record[1].to_string()
        } else {
            format!("Imported from {}", source_name)
        };

        let notes = if record.len() > 2 {
            record[2].to_string()
        } else {
            String::new()
        };

        entries.push((phone_number, owner_info, source_name.to_string(), notes));
    }

    db.import_entries(entries, None)
}

/// Import phone numbers from a text file (one per line)
///
/// # Arguments
/// * `db` - Phone database to import into
/// * `filepath` - Path to text file
/// * `source_name` - Name to use as source for imported entries
pub fn import_text(
    db: &mut PhoneDatabase,
    filepath: &str,
    source_name: &str,
) -> crate::Result<crate::database::ImportResult> {
    let content = fs::read_to_string(filepath)?;
    let lines: Vec<String> = content.lines().map(|s| s.trim().to_string()).collect();

    let entries: Vec<_> = lines
        .into_iter()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|phone_number| {
            let owner_info = format!("Imported from {}", source_name);
            (
                phone_number,
                owner_info,
                source_name.to_string(),
                String::new(),
            )
        })
        .collect();

    db.import_entries(entries, None)
}

/// Import phone numbers from a JSON file
///
/// # Arguments
/// * `db` - Phone database to import into
/// * `filepath` - Path to JSON file
/// * `source_name` - Name to use as source for imported entries
///
/// # JSON Format
/// Expected: array of objects with "phone" or "number" field
pub fn import_json(
    db: &mut PhoneDatabase,
    filepath: &str,
    source_name: &str,
) -> crate::Result<crate::database::ImportResult> {
    let content = fs::read_to_string(filepath)?;
    let json: serde_json::Value = serde_json::from_str(&content)?;

    let mut entries = Vec::new();

    match json {
        serde_json::Value::Array(arr) => {
            for item in arr {
                match item {
                    serde_json::Value::Object(obj) => {
                        let phone_number = obj
                            .get("phone")
                            .or_else(|| obj.get("number"))
                            .or_else(|| obj.get("phone_number"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();

                        if phone_number.is_empty() {
                            continue;
                        }

                        let owner_info = obj
                            .get("owner")
                            .or_else(|| obj.get("name"))
                            .and_then(|v| v.as_str())
                            .unwrap_or(&format!("Imported from {}", source_name))
                            .to_string();

                        let notes = obj
                            .get("notes")
                            .or_else(|| obj.get("type"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();

                        entries.push((phone_number, owner_info, source_name.to_string(), notes));
                    }
                    serde_json::Value::String(phone_number) => {
                        let phone_number = phone_number.trim().to_string();
                        if !phone_number.is_empty() {
                            let owner_info = format!("Imported from {}", source_name);
                            entries.push((
                                phone_number,
                                owner_info,
                                source_name.to_string(),
                                String::new(),
                            ));
                        }
                    }
                    _ => continue,
                }
            }
        }
        serde_json::Value::Object(obj) => {
            if let Some(serde_json::Value::Array(numbers)) = obj.get("numbers") {
                for number in numbers {
                    if let Some(phone_number) = number.as_str() {
                        let phone_number = phone_number.trim().to_string();
                        if !phone_number.is_empty() {
                            let owner_info = format!("Imported from {}", source_name);
                            entries.push((
                                phone_number,
                                owner_info,
                                source_name.to_string(),
                                String::new(),
                            ));
                        }
                    }
                }
            }
        }
        _ => return Err(Error::Import("Invalid JSON structure".to_string())),
    }

    db.import_entries(entries, None)
}

/// Detect file format from extension and import
pub fn import_file(
    db: &mut PhoneDatabase,
    filepath: &str,
    source_name: Option<&str>,
) -> crate::Result<crate::database::ImportResult> {
    let path = Path::new(filepath);
    let source = source_name.unwrap_or_else(|| {
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
    });

    match path.extension().and_then(|ext| ext.to_str()) {
        Some("csv") => import_csv(db, filepath, source, true),
        Some("txt") | Some("text") => import_text(db, filepath, source),
        Some("json") => import_json(db, filepath, source),
        _ => Err(Error::Import(format!(
            "Unsupported file format: {:?}",
            path.extension()
        ))),
    }
}
