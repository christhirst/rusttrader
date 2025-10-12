use crate::db::{DBMem, Stock, SchemaManager};
use surrealdb::sql::Thing;

/// Example usage of the Stock schema and database operations
pub async fn example_usage() -> surrealdb::Result<()> {
    // Initialize the database
    let db = DBMem::new("stocks_ns", "stocks_db").await?;
    
    // Initialize schema (create table and indexes)
    let schema_manager = SchemaManager::new(db.con.clone());
    schema_manager.initialize().await?;
    
    println!("=== Creating Stock Records ===");
    
    // Example 1: Create a minimal stock record
    let minimal_stock = Stock::new(
        "Tesla Inc.".to_string(),
        "TSLA".to_string()
    );
    
    let created_tesla = db.create_stock("Stock", minimal_stock, None).await?;
    println!("Created Tesla stock: {:?}", created_tesla);
    
    // Example 2: Create a comprehensive stock record
    let apple_stock = Stock::new_complete(
        "Apple Inc.".to_string(),
        Some("865985".to_string()),          // WKN
        Some("US0378331005".to_string()),    // ISIN
        "AAPL".to_string(),                  // Symbol
        Some(2_800_000_000_000.0),          // Market Cap ($2.8T)
        Some(394_328_000_000.0),            // Revenue ($394.3B)
    );
    
    let created_apple = db.create_stock("Stock", apple_stock, None).await?;
    println!("Created Apple stock: {:?}", created_apple);
    
    // Example 3: Create using builder pattern
    let microsoft_stock = Stock::new("Microsoft Corporation".to_string(), "MSFT".to_string())
        .with_wkn("870747".to_string())
        .with_isin("US5949181045".to_string())
        .with_market_cap(2_500_000_000_000.0)
        .with_revenue(211_915_000_000.0);
    
    let created_microsoft = db.create_stock("Stock", microsoft_stock, None).await?;
    println!("Created Microsoft stock: {:?}", created_microsoft);
    
    println!("\n=== Querying Stock Records ===");
    
    // Query by symbol
    let apple_by_symbol = db.select_stock_by_symbol("Stock", "AAPL").await?;
    println!("Apple by symbol: {:?}", apple_by_symbol);
    
    // Query by name
    let tesla_by_name = db.select_stock_by_name("Stock", "Tesla Inc.").await?;
    println!("Tesla by name: {:?}", tesla_by_name);
    
    // Query by ISIN
    let microsoft_by_isin = db.select_stock_by_isin("Stock", "US5949181045").await?;
    println!("Microsoft by ISIN: {:?}", microsoft_by_isin);
    
    // Query all stocks
    let all_stocks = db.select_stock("Stock".to_string(), "".to_string()).await?;
    println!("All stocks ({}): {:?}", all_stocks.len(), all_stocks);
    
    println!("\n=== Updating Stock Records ===");
    
    // Update Tesla with more information
    if let Some(tesla) = created_tesla {
        if let Some(record_id) = tesla.id {
            let updated_tesla = Stock {
                id: Some(record_id.clone()),
                name: tesla.name,
                wkn: Some("A1CX3T".to_string()),
                isin: Some("US88160R1014".to_string()),
                symbol: tesla.symbol,
                market_cap: Some(800_000_000_000.0), // $800B
                revenue: Some(96_773_000_000.0),      // $96.7B
            };
            
            let updated = db.update_stock(record_id, updated_tesla).await?;
            println!("Updated Tesla: {:?}", updated);
        }
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_comprehensive_stock_operations() -> surrealdb::Result<()> {
        // This test demonstrates all the major operations
        example_usage().await
    }

    #[tokio::test]
    async fn test_stock_constraints() -> surrealdb::Result<()> {
        let db = DBMem::new("test_ns", "test_db").await?;
        
        // Test creating stocks with various field combinations
        let stocks = vec![
            Stock::new("Company A".to_string(), "A".to_string()),
            Stock::new("Company B".to_string(), "B".to_string())
                .with_market_cap(1_000_000.0),
            Stock::new("Company C".to_string(), "C".to_string())
                .with_wkn("123456".to_string())
                .with_isin("US1234567890".to_string()),
        ];
        
        for stock in stocks {
            let created = db.create_stock("Stock", stock.clone(), None).await?;
            assert!(created.is_some());
            println!("Created: {:?}", created);
        }
        
        Ok(())
    }
}