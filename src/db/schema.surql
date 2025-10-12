-- Stock table schema for SurrealDB
-- This file defines the structure and constraints for the Stock table

-- Define the Stock table with field specifications
DEFINE TABLE Stock SCHEMALESS;

-- Define fields with their types and constraints
DEFINE FIELD name ON TABLE Stock TYPE string
    ASSERT $value != NONE AND string::len($value) > 0
    COMMENT "The full name of the company/stock";

DEFINE FIELD wkn ON TABLE Stock TYPE option<string>
    ASSERT $value == NONE OR string::len($value) == 6
    COMMENT "WKN (Wertpapier-Kenn-Nummer) - German security identification number, 6 characters";

DEFINE FIELD isin ON TABLE Stock TYPE option<string>
    ASSERT $value == NONE OR string::len($value) == 12
    COMMENT "ISIN (International Securities Identification Number) - 12 characters";

DEFINE FIELD symbol ON TABLE Stock TYPE string
    ASSERT $value != NONE AND string::len($value) > 0 AND string::len($value) <= 10
    COMMENT "Trading symbol/ticker, typically 1-10 characters";

DEFINE FIELD market_cap ON TABLE Stock TYPE option<float>
    ASSERT $value == NONE OR $value >= 0
    COMMENT "Market capitalization in the stock's primary currency";

DEFINE FIELD revenue ON TABLE Stock TYPE option<float>
    ASSERT $value == NONE OR $value >= 0
    COMMENT "Annual revenue in the stock's primary currency";

-- Create indexes for efficient querying
DEFINE INDEX idx_symbol ON TABLE Stock COLUMNS symbol UNIQUE;
DEFINE INDEX idx_name ON TABLE Stock COLUMNS name;
DEFINE INDEX idx_isin ON TABLE Stock COLUMNS isin UNIQUE;
DEFINE INDEX idx_wkn ON TABLE Stock COLUMNS wkn UNIQUE;

-- Optional: Create event handlers for data validation and logging
DEFINE EVENT stock_created ON TABLE Stock WHEN $event = "CREATE" THEN {
    CREATE log SET
        timestamp = time::now(),
        event = "stock_created",
        table = "Stock",
        record_id = $value.id,
        symbol = $value.symbol,
        name = $value.name
};

DEFINE EVENT stock_updated ON TABLE Stock WHEN $event = "UPDATE" THEN {
    CREATE log SET
        timestamp = time::now(),
        event = "stock_updated",
        table = "Stock",
        record_id = $value.id,
        symbol = $value.symbol,
        changes = $after
};

-- Comments explaining the schema
/*
Stock Table Schema

This table stores information about stocks/securities with the following structure:

Fields:
- name: Required string - The full company name
- wkn: Optional string - German WKN identifier (exactly 6 characters)
- isin: Optional string - International ISIN identifier (exactly 12 characters)  
- symbol: Required string - Trading ticker symbol (1-10 characters)
- market_cap: Optional float - Market capitalization (must be >= 0)
- revenue: Optional float - Annual revenue (must be >= 0)

Indexes:
- symbol: UNIQUE index for fast lookups by ticker
- name: Non-unique index for company name searches
- isin: UNIQUE index for ISIN lookups
- wkn: UNIQUE index for WKN lookups

Events:
- Logs are created for all CREATE and UPDATE operations
*/