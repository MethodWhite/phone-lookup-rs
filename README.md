# Phone Lookup Database (Rust)

A secure phone number lookup database with Post-Quantum Cryptography (PQC) encryption, written in Rust.

## Features

- **PQC Encryption**: Secure encryption of sensitive owner information using Post-Quantum Cryptography
- **Fast Search**: Hash-based indexing for quick phone number lookups
- **Multiple Import Formats**: CSV, JSON, and text file support
- **Web Scraping**: Extract phone numbers from websites
- **CLI Interface**: Easy-to-use command-line interface
- **Local LLM Integration**: Optional analysis with Ollama (local LLM)

## Installation

### Prerequisites

- Rust 1.70+ (install via [rustup](https://rustup.rs/))
- For PQC encryption: Synapsis MCP server with PQC support (optional)

### Build from Source

```bash
git clone <repository>
cd phone-lookup-rs
cargo build --release
```

The binary will be at `target/release/phone-lookup`.

### Quick Start

```bash
# Add a phone number
./target/release/phone-lookup add "+56969308945" "Unknown caller" user-report ""

# Search for a number
./target/release/phone-lookup search "+56969308945"

# Quick "who called" lookup
./target/release/phone-lookup who-called "+56969308945"

# Import from CSV file
./target/release/phone-lookup import numbers.csv --source spam-list

# Show database statistics
./target/release/phone-lookup stats
```

## Usage

### Adding Phone Numbers

```bash
phone-lookup add <phone_number> <owner_info> [--source <source>] [--notes <notes>]
```

Example:
```bash
phone-lookup add "+56912345678" "John Doe" --source "manual" --notes "Known contact"
```

### Searching

```bash
# Exact search
phone-lookup search "+56912345678"

# Partial search
phone-lookup search "569" --mode partial
```

### Importing Data

```bash
# Import from CSV (auto-detects format)
phone-lookup import numbers.csv

# Specify source name
phone-lookup import spam-list.csv --source spam-db

# Specify format
phone-lookup import numbers.txt --format text
```

### Web Scraping

```bash
# Scrape phone numbers from a website
phone-lookup scrape https://example.com/spam-numbers.html --source website
```

### Database Management

```bash
# List all entries
phone-lookup list

# List with source filter
phone-lookup list --source spam-list

# Show statistics
phone-lookup stats

# Check PQC encryption status
phone-lookup pqc-status
```

## Database Structure

The database is stored as JSON by default (`phone_db.json`). Each entry contains:

```json
{
  "id": "uuid",
  "phone_number": "+56912345678",
  "phone_hash": "sha256 hash",
  "encrypted_info": "PQC-encrypted owner information",
  "source": "manual",
  "notes": "Additional notes",
  "added_date": "2024-01-01T00:00:00Z",
  "last_updated": "2024-01-01T00:00:00Z"
}
```

## PQC Encryption Integration

### Current Status

- **Mock Encryption**: Uses SHA-256 with `PQC_MOCK:` prefix (development mode)
- **Real PQC**: Ready for integration with Synapsis MCP server

### Enabling Real PQC

1. Ensure Synapsis MCP server is running with PQC support
2. Update `encryption.rs` to call `synapsis_pqc_encrypt`
3. Configure decryption for display (if needed)

See `PQC_INTEGRATION.md` for detailed instructions.

## Performance

- **Search**: O(1) for exact matches using hash-based indexing
- **Import**: Batch operations with progress indicators
- **Memory**: Efficient storage with lazy loading

## Security Considerations

- Phone numbers stored in plaintext for search efficiency
- Owner information encrypted with PQC
- Hash-based indexing prevents reverse engineering of numbers
- Database file should be stored securely
- Regular backups recommended

## Legal Considerations

- Only store publicly available or user-provided data
- Comply with local privacy laws and regulations
- Respect "Do Not Call" lists
- Implement data deletion mechanisms

## Example Workflow

```bash
# 1. Initialize database
phone-lookup stats

# 2. Add unknown number
phone-lookup add "+56969308945" "Unknown caller" user-report ""

# 3. Search later when you have more information
phone-lookup who-called "+56969308945"

# 4. Import spam lists
phone-lookup import spam-numbers.csv --source spamhaus

# 5. Check if a new call is in spam database
phone-lookup search "+56912345678"
```

## Development

### Building

```bash
cargo build
cargo test
cargo clippy
cargo fmt
```

### Project Structure

```
src/
├── main.rs          # CLI entry point
├── lib.rs           # Library exports
├── cli.rs           # Command-line interface
├── database.rs      # Database management
├── models.rs        # Data structures
├── encryption.rs    # PQC encryption
├── import.rs        # File import utilities
└── scrape.rs        # Web scraping
```

### Adding New Features

1. Define data structures in `models.rs`
2. Implement business logic in `database.rs`
3. Add CLI commands in `cli.rs`
4. Update `main.rs` to handle new commands

## License

[Specify license]

## Contributing

[Contribution guidelines]