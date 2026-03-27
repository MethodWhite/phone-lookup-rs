//! Command-line interface for phone lookup database

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "phone-lookup")]
#[command(about = "Phone number lookup database with PQC encryption")]
#[command(version)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Database file path
    #[arg(short, long, default_value = "phone_db.json")]
    pub db: PathBuf,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Add a new phone number entry
    Add {
        /// Phone number (international format, e.g., +56912345678)
        phone_number: String,

        /// Owner information
        owner_info: String,

        /// Source of this information
        #[arg(short, long, default_value = "manual")]
        source: String,

        /// Additional notes
        #[arg(short, long, default_value = "")]
        notes: String,
    },

    /// Search for a phone number
    Search {
        /// Phone number to search for
        phone_number: String,

        /// Search mode
        #[arg(short, long, default_value = "exact")]
        mode: SearchMode,
    },

    /// List all entries
    List {
        /// Filter by source
        #[arg(short, long)]
        source: Option<String>,

        /// Show all details (including encrypted info)
        #[arg(short, long)]
        verbose: bool,
    },

    /// Show database statistics
    Stats,

    /// Import phone numbers from file
    Import {
        /// File to import from
        file: PathBuf,

        /// Source name for imported entries
        #[arg(short, long)]
        source: Option<String>,

        /// File format (auto-detected from extension if not specified)
        #[arg(short, long)]
        format: Option<FileFormat>,
    },

    /// Scrape phone numbers from URL
    Scrape {
        /// URL to scrape
        url: String,

        /// Source name for scraped entries
        #[arg(short, long, default_value = "web-scraped")]
        source: String,
    },

    /// Check PQC encryption status
    PqcStatus,

    /// Look up who called (quick search with suggestions)
    WhoCalled {
        /// Phone number that called
        phone_number: String,
    },
}

#[derive(ValueEnum, Clone, Debug)]
pub enum SearchMode {
    /// Exact phone number match
    Exact,
    /// Partial phone number match
    Partial,
}

#[derive(ValueEnum, Clone, Debug)]
pub enum FileFormat {
    Csv,
    Json,
    Text,
}

impl Cli {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
