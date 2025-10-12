# Stock Schema for SurrealDB

This module provides a comprehensive schema and API for managing stock data in SurrealDB.

## Schema Overview

The Stock table contains the following fields:

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `id` | `Thing` | No | SurrealDB record ID (auto-generated) |
| `name` | `String` | Yes | Full company name (e.g., "Apple Inc.") |
| `wkn` | `Option<String>` | No | German WKN identifier (6 characters) |
| `isin` | `Option<String>` | No | International ISIN identifier (12 characters) |
| `symbol` | `String` | Yes | Trading symbol/ticker (e.g., "AAPL") |
| `market_cap` | `Option<f64>` | No | Market capitalization |
| `revenue` | `Option<f64>` | No | Annual revenue |

## Database Structure

```
src/db/
├── mod.rs          # Module exports
├── models.rs       # Stock struct definition with builder methods
├── create.rs       # Database operations (CRUD)
├── schema.rs       # Schema management utilities
├── schema.surql    # SurrealDB schema definition file
└── examples.rs     # Usage examples and tests
```

## Quick Start

### 1. Initialize Database and Schema

```rust
use crate::db::{DBMem, SchemaManager};

// Create database connection
let db = DBMem::new("stocks_ns", "stocks_db").await?;

// Apply schema (creates table and indexes)
let schema_manager = SchemaManager::new(db.con.clone());
schema_manager.initialize().await?;
```

### 2. Create Stock Records

```rust
use crate::db::Stock;

// Minimal stock creation
let stock = Stock::new("Apple Inc.".to_string(), "AAPL".to_string());
let created = db.create_stock("Stock", stock, None).await?;

// Complete stock with all fields
let comprehensive_stock = Stock::new_complete(
    "Apple Inc.".to_string(),
    Some("865985".to_string()),          // WKN
    Some("US0378331005".to_string()),    // ISIN
    "AAPL".to_string(),                  // Symbol
    Some(2_800_000_000_000.0),          // Market Cap
    Some(394_328_000_000.0),            // Revenue
);

// Using builder pattern
let builder_stock = Stock::new("Microsoft Corporation".to_string(), "MSFT".to_string())
    .with_wkn("870747".to_string())
    .with_isin("US5949181045".to_string())
    .with_market_cap(2_500_000_000_000.0)
    .with_revenue(211_915_000_000.0);
```

### 3. Query Stock Records

```rust
// Query by symbol
let stocks = db.select_stock_by_symbol("Stock", "AAPL").await?;

// Query by company name
let stocks = db.select_stock_by_name("Stock", "Apple Inc.").await?;

// Query by ISIN
let stocks = db.select_stock_by_isin("Stock", "US0378331005").await?;

// Query by WKN
let stocks = db.select_stock_by_wkn("Stock", "865985").await?;

// Get all stocks
let all_stocks = db.select_stock("Stock".to_string(), "".to_string()).await?;
```

### 4. Update and Delete Records

```rust
// Update stock
let updated_stock = Stock { /* modified fields */ };
let result = db.update_stock(record_id, updated_stock).await?;

// Delete stock
let deleted = db.delete_stock(record_id).await?;
```

## Schema Features

### Indexes

The schema creates the following indexes for efficient querying:

- `idx_symbol`: Unique index on symbol field
- `idx_name`: Non-unique index on name field
- `idx_isin`: Unique index on ISIN field
- `idx_wkn`: Unique index on WKN field

### Data Validation

- **Name**: Required, must not be empty
- **Symbol**: Required, 1-10 characters max
- **WKN**: Optional, exactly 6 characters when provided
- **ISIN**: Optional, exactly 12 characters when provided
- **Market Cap**: Optional, must be >= 0 when provided
- **Revenue**: Optional, must be >= 0 when provided

### Event Logging

The schema includes automatic event logging for:
- Stock creation events
- Stock update events

Logs are stored in a separate `log` table with timestamps and operation details.

## SurrealDB Schema File

The complete schema is defined in `src/db/schema.surql` and can be applied directly to SurrealDB:

```sql
-- Apply the schema to your SurrealDB instance
DEFINE TABLE Stock SCHEMALESS;

-- Field definitions with constraints
DEFINE FIELD name ON TABLE Stock TYPE string 
    ASSERT $value != NONE AND string::len($value) > 0;

DEFINE FIELD symbol ON TABLE Stock TYPE string 
    ASSERT $value != NONE AND string::len($value) <= 10;

-- Indexes for efficient querying
DEFINE INDEX idx_symbol ON TABLE Stock COLUMNS symbol UNIQUE;
DEFINE INDEX idx_name ON TABLE Stock COLUMNS name;
-- ... (see schema.surql for complete definition)
```

## Usage Examples

See `src/db/examples.rs` for comprehensive examples including:

- Creating various types of stock records
- Querying with different criteria
- Updating existing records
- Error handling patterns
- Performance considerations

## API Reference

### DBMem Methods

| Method | Description |
|--------|-------------|
| `new(ns, db)` | Create new database connection |
| `create_stock(table, stock, id)` | Create new stock record |
| `select_stock_by_symbol(table, symbol)` | Find stocks by symbol |
| `select_stock_by_name(table, name)` | Find stocks by name |
| `select_stock_by_isin(table, isin)` | Find stocks by ISIN |
| `select_stock_by_wkn(table, wkn)` | Find stocks by WKN |
| `update_stock(id, stock)` | Update existing stock |
| `delete_stock(id)` | Delete stock record |

### Stock Constructors

| Constructor | Description |
|-------------|-------------|
| `Stock::new(name, symbol)` | Create minimal stock |
| `Stock::new_complete(...)` | Create stock with all fields |
| `stock.with_wkn(wkn)` | Add WKN using builder pattern |
| `stock.with_isin(isin)` | Add ISIN using builder pattern |
| `stock.with_market_cap(cap)` | Add market cap using builder pattern |
| `stock.with_revenue(revenue)` | Add revenue using builder pattern |

This schema provides a robust foundation for stock data management with SurrealDB, including proper validation, indexing, and comprehensive CRUD operations.