//! Phone number lookup database with PQC encryption - CLI tool

use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use phone_lookup_rs as pl;

mod cli;
use cli::{Cli, Commands, FileFormat, SearchMode};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse_args();

    // Convert PathBuf to string
    let db_path = cli
        .db
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("Invalid database path"))?;

    match cli.command {
        Commands::Add {
            phone_number,
            owner_info,
            source,
            notes,
        } => {
            cmd_add(db_path, &phone_number, &owner_info, &source, &notes)?;
        }
        Commands::Search { phone_number, mode } => {
            cmd_search(db_path, &phone_number, mode)?;
        }
        Commands::List { source, verbose } => {
            cmd_list(db_path, source.as_deref(), verbose)?;
        }
        Commands::Stats => {
            cmd_stats(db_path)?;
        }
        Commands::Import {
            file,
            source,
            format,
        } => {
            cmd_import(db_path, &file, source.as_deref(), format)?;
        }
        Commands::Scrape { url, source } => {
            cmd_scrape(db_path, &url, &source)?;
        }
        Commands::PqcStatus => {
            cmd_pqc_status()?;
        }
        Commands::WhoCalled { phone_number } => {
            cmd_who_called(db_path, &phone_number)?;
        }
    }

    Ok(())
}

fn cmd_add(
    db_path: &str,
    phone_number: &str,
    owner_info: &str,
    source: &str,
    notes: &str,
) -> anyhow::Result<()> {
    let mut db = pl::PhoneDatabase::new(db_path)?;

    println!("Adding phone number: {}", phone_number);

    match db.add_entry(phone_number, owner_info, source, notes) {
        Ok(id) => {
            println!("✓ Added entry with ID: {}", id);
            Ok(())
        }
        Err(pl::Error::Database(msg)) if msg.contains("already exists") => {
            println!("⚠️  Entry already exists");
            Ok(())
        }
        Err(e) => Err(anyhow::anyhow!("Failed to add entry: {}", e)),
    }
}

fn cmd_search(db_path: &str, phone_number: &str, mode: SearchMode) -> anyhow::Result<()> {
    let db = pl::PhoneDatabase::new(db_path)?;

    match mode {
        SearchMode::Exact => {
            if let Some(entry) = db.search_by_number_exact(phone_number) {
                println!("📞 Found exact match:");
                print_entry(&entry);
            } else {
                println!("❌ No exact match found for: {}", phone_number);
            }
        }
        SearchMode::Partial => {
            let results = db.search_by_number_partial(phone_number);
            if !results.is_empty() {
                println!("🔍 Found {} partial matches:", results.len());
                for (i, record) in results.iter().enumerate() {
                    println!("\n--- Match {} ---", i + 1);
                    print_record(record);
                }
            } else {
                println!("❌ No partial matches found for: {}", phone_number);
            }
        }
    }

    Ok(())
}

fn cmd_list(db_path: &str, source_filter: Option<&str>, verbose: bool) -> anyhow::Result<()> {
    let db = pl::PhoneDatabase::new(db_path)?;
    let entries = db.get_all_entries();

    let filtered: Vec<_> = if let Some(source) = source_filter {
        entries.into_iter().filter(|e| e.source == source).collect()
    } else {
        entries
    };

    if filtered.is_empty() {
        println!(
            "No entries found{}",
            source_filter
                .map(|s| format!(" with source '{}'", s))
                .unwrap_or_default()
        );
        return Ok(());
    }

    println!("Total entries: {}", filtered.len());
    for (i, record) in filtered.iter().enumerate() {
        println!("\n--- Entry {} ---", i + 1);
        print_record(record);

        if verbose {
            // Note: In verbose mode, we might want to show encrypted info
            // but we don't have access to it from PhoneRecord
            // Would need to get full PhoneEntry
            println!("   (Full details not available in this view)");
        }
    }

    Ok(())
}

fn cmd_stats(db_path: &str) -> anyhow::Result<()> {
    let db = pl::PhoneDatabase::new(db_path)?;
    let stats = db.get_stats();

    println!("📊 Database Statistics:");
    println!("  Total entries: {}", stats.total_entries);
    println!("  Unique sources: {}", stats.unique_sources);

    if let Some(oldest) = stats.oldest_entry {
        println!("  Oldest entry: {}", oldest.format("%Y-%m-%d %H:%M:%S"));
    }

    if let Some(newest) = stats.newest_entry {
        println!("  Newest entry: {}", newest.format("%Y-%m-%d %H:%M:%S"));
    }

    Ok(())
}

fn cmd_import(
    db_path: &str,
    file: &std::path::Path,
    source: Option<&str>,
    format: Option<FileFormat>,
) -> anyhow::Result<()> {
    let mut db = pl::PhoneDatabase::new(db_path)?;

    let file_str = file
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("Invalid file path"))?;

    let source_name = source.unwrap_or_else(|| {
        file.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
    });

    println!("Importing from: {}", file_str);
    println!("Source name: {}", source_name);

    // Create progress bar
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner} {msg}")?
            .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ "),
    );
    pb.set_message("Importing...");

    let result = match format {
        Some(FileFormat::Csv) => pl::import::import_csv(&mut db, file_str, source_name, true)?,
        Some(FileFormat::Json) => pl::import::import_json(&mut db, file_str, source_name)?,
        Some(FileFormat::Text) => pl::import::import_text(&mut db, file_str, source_name)?,
        None => pl::import::import_file(&mut db, file_str, Some(source_name))?,
    };

    pb.finish_with_message("Import complete");

    println!("Import results:");
    println!("  Imported: {}", result.imported);
    println!("  Skipped (duplicates): {}", result.skipped);
    println!("  Errors: {}", result.errors);

    Ok(())
}

fn cmd_scrape(db_path: &str, url: &str, source: &str) -> anyhow::Result<()> {
    let mut db = pl::PhoneDatabase::new(db_path)?;

    println!("Scraping URL: {}", url);
    println!("Source name: {}", source);

    let numbers = pl::scrape::scrape_url(url, source)?;
    println!("Found {} potential phone numbers", numbers.len());

    if numbers.is_empty() {
        println!("No numbers found to import");
        return Ok(());
    }

    let result = pl::scrape::add_scraped_numbers(&mut db, numbers, source)?;

    println!("Scrape results:");
    println!("  Imported: {}", result.imported);
    println!("  Skipped (duplicates): {}", result.skipped);
    println!("  Errors: {}", result.errors);

    Ok(())
}

fn cmd_pqc_status() -> anyhow::Result<()> {
    println!("🔐 PQC Encryption Status:");

    if pl::encryption::check_pqc_available() {
        println!("  ✓ Synapsis PQC tool is available");
        println!("  Note: Real PQC encryption requires proper Synapsis configuration");
    } else {
        println!("  ⚠️  Synapsis PQC tool not found");
        println!("  Using mock encryption (PQC_MOCK: prefix)");
    }

    // Test encryption
    let test_text = "test message";
    match pl::encryption::encrypt_pqc(test_text) {
        Ok(ciphertext) => {
            println!(
                "  Test encryption: {}",
                &ciphertext[..50.min(ciphertext.len())]
            );
            if ciphertext.starts_with("PQC_MOCK:") {
                println!("  ⚠️  Using mock encryption (development mode)");
            }
        }
        Err(e) => {
            println!("  ✗ Encryption test failed: {}", e);
        }
    }

    Ok(())
}

fn cmd_who_called(db_path: &str, phone_number: &str) -> anyhow::Result<()> {
    let db = pl::PhoneDatabase::new(db_path)?;

    println!("🔍 Looking up: {}", phone_number);
    println!("{}", "=".repeat(50));

    if let Some(entry) = db.search_by_number_exact(phone_number) {
        println!("📞 Found in database:");
        print_entry(&entry);

        if entry.source.contains("spam") || entry.notes.to_lowercase().contains("spam") {
            println!("\n🚫 WARNING: This number is marked as spam!");
        }

        if entry.source == "manual" || entry.source == "user-report" {
            println!("\n⚠️  This number has been manually reported.");
        }
    } else {
        println!("❌ No records found for: {}", phone_number);

        println!("\n💡 Suggestions:");
        println!("1. Add this number to the database:");
        println!(
            "   phone-lookup add \"{}\" \"Unknown caller\" user-report \"\"",
            phone_number
        );
        println!("2. Search online for this number");
        println!("3. Check spam number databases");

        println!("\n🔍 Online search suggestions:");
        let clean_num = phone_number.trim_start_matches('+');
        println!(
            "   • Truecaller: https://www.truecaller.com/search/chile/{}",
            clean_num
        );
        println!(
            "   • Google: https://www.google.com/search?q={}",
            phone_number
        );
        println!("   • Whitepages Chile: https://www.paginasblancas.cl/");
    }

    println!("\n{}", "=".repeat(50));
    println!("💡 Tip: Contribute to the database by reporting numbers!");

    Ok(())
}

fn print_record(record: &pl::PhoneRecord) {
    println!("  Phone: {}", record.phone_number);
    println!("  Source: {}", record.source);
    println!("  Notes: {}", record.notes);
    println!("  Added: {}", record.added_date.format("%Y-%m-%d %H:%M:%S"));
}

fn print_entry(entry: &pl::PhoneEntry) {
    println!("  Phone: {}", entry.phone_number);
    println!("  Source: {}", entry.source);
    println!("  Notes: {}", entry.notes);
    println!("  Added: {}", entry.added_date.format("%Y-%m-%d %H:%M:%S"));
    println!(
        "  Encrypted Info: {}...",
        &entry.encrypted_info[..50.min(entry.encrypted_info.len())]
    );
}
