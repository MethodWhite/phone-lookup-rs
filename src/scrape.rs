//! Web scraping utilities for phone numbers
//!
//! This module provides functions to scrape phone numbers from websites.

use crate::{Error, PhoneDatabase};
use regex::Regex;

/// Extract phone numbers from text using regex patterns
pub fn extract_phone_numbers(text: &str) -> Vec<String> {
    // Regex patterns for phone numbers
    // Note: This is a simple implementation, may need adjustment for different formats
    let patterns = [
        r#"\+\d{1,3}[\s\-]?\d{6,14}"#, // International format
        r#"\d{6,14}"#,                 // Plain numbers
    ];

    let mut numbers = Vec::new();

    for pattern in patterns.iter() {
        let re = Regex::new(pattern).unwrap();
        for capture in re.captures_iter(text) {
            if let Some(matched) = capture.get(0) {
                let num = matched.as_str().to_string();
                // Remove non-digit characters for normalization
                let clean: String = num.chars().filter(|c| c.is_digit(10)).collect();
                if clean.len() >= 8 && clean.len() <= 15 {
                    numbers.push(clean);
                }
            }
        }
    }

    // Remove duplicates
    numbers.sort();
    numbers.dedup();
    numbers
}

/// Scrape phone numbers from a URL
pub fn scrape_url(url: &str, source_name: &str) -> crate::Result<Vec<String>> {
    println!(
        "Scraping {} for phone numbers (source: {})",
        url, source_name
    );

    // Note: This is a blocking request. In production, use async.
    let response = reqwest::blocking::get(url)?;
    let text = response.text()?;

    let numbers = extract_phone_numbers(&text);
    println!("Found {} potential phone numbers", numbers.len());
    Ok(numbers)
}

/// Add scraped numbers to database
pub fn add_scraped_numbers(
    db: &mut PhoneDatabase,
    numbers: Vec<String>,
    source_name: &str,
) -> crate::Result<crate::database::ImportResult> {
    let entries: Vec<_> = numbers
        .into_iter()
        .map(|phone| {
            let owner_info = format!("Scraped from {}", source_name);
            (
                format!("+{}", phone),
                owner_info,
                source_name.to_string(),
                "web-scraped".to_string(),
            )
        })
        .collect();

    db.import_entries(entries, None)
}
