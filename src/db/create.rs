use apca::data::v2::stream::{Bar, Data};
use chrono::{TimeZone, Timelike, Utc};
use hyper_util::client::legacy::Error;
use num_decimal::Num;
use rand::Rng;
use std::time::Duration;
use std::{str::FromStr, thread::sleep};
use surrealdb::{
    engine::local::{Db, Mem},
    Surreal,
};

use crate::db::models::Stock;

#[derive(Clone, Debug)]
pub struct DBMem {
    pub con: Surreal<Db>,
}

impl DBMem {
    pub async fn new(ns: &str, db: &str) -> surrealdb::Result<DBMem> {
        let surreal = Surreal::new::<Mem>(()).await?;
        surreal.use_ns(ns).await?;
        surreal.use_db(db).await?;
        Ok(DBMem { con: surreal })
    }

    /// Create a new stock record
    pub async fn create_stock(
        &self,
        table: &str,
        stock: Stock,
        id: Option<surrealdb::sql::Thing>,
    ) -> surrealdb::Result<Option<Stock>> {
        println!("Creating stock: {:?}", stock);
        
        let created: Option<Stock> = if let Some(record_id) = id {
            self.con
                .create(record_id)
                .content(stock)
                .await?
        } else {
            self.con
                .create(table)
                .content(stock)
                .await?
        };

        println!("Created stock: {:?}", created);
        Ok(created)
    }

    /// Create a stock with minimal information (backwards compatibility)
    pub async fn create(
        &self,
        table: String,
        stock_name: String,
        id: Option<surrealdb::sql::Thing>,
    ) -> surrealdb::Result<()> {
        println!("Creating stock with name: {}", stock_name);
        
        let stock = Stock::new(stock_name.clone(), stock_name); // Use name as symbol for backwards compatibility
        
        let created: Option<Stock> = self
            .con
            .create(table)
            .content(stock)
            .await?;

        println!("Created stock: {:?}", created);
        Ok(())
    }

    /// Select all stocks from a table
    pub async fn select_stock(
        &self,
        table: String,
        _stock_name: String, // Kept for backwards compatibility but not used in query
    ) -> surrealdb::Result<Vec<Stock>> {
        let q = format!("SELECT * FROM {};", table);
        println!("Executing query: {:?}", q);
        let mut response = self.con.query(q).await?;
        let stocks: Vec<Stock> = response.take(0)?;
        println!("Retrieved stocks: {:?}", stocks);

        Ok(stocks)
    }

    /// Select stocks by symbol
    pub async fn select_stock_by_symbol(
        &self,
        table: &str,
        symbol: &str,
    ) -> surrealdb::Result<Vec<Stock>> {
        let q = format!("SELECT * FROM {} WHERE symbol = $symbol;", table);
        println!("Executing query: {:?} with symbol: {}", q, symbol);
        
        let mut response = self.con.query(q).bind(("symbol", symbol)).await?;
        let stocks: Vec<Stock> = response.take(0)?;
        println!("Retrieved stocks by symbol: {:?}", stocks);

        Ok(stocks)
    }

    /// Select stocks by name
    pub async fn select_stock_by_name(
        &self,
        table: &str,
        name: &str,
    ) -> surrealdb::Result<Vec<Stock>> {
        let q = format!("SELECT * FROM {} WHERE name = $name;", table);
        println!("Executing query: {:?} with name: {}", q, name);
        
        let mut response = self.con.query(q).bind(("name", name)).await?;
        let stocks: Vec<Stock> = response.take(0)?;
        println!("Retrieved stocks by name: {:?}", stocks);

        Ok(stocks)
    }

    /// Select stocks by ISIN
    pub async fn select_stock_by_isin(
        &self,
        table: &str,
        isin: &str,
    ) -> surrealdb::Result<Vec<Stock>> {
        let q = format!("SELECT * FROM {} WHERE isin = $isin;", table);
        println!("Executing query: {:?} with isin: {}", q, isin);
        
        let mut response = self.con.query(q).bind(("isin", isin)).await?;
        let stocks: Vec<Stock> = response.take(0)?;
        println!("Retrieved stocks by ISIN: {:?}", stocks);

        Ok(stocks)
    }

    /// Select stocks by WKN
    pub async fn select_stock_by_wkn(
        &self,
        table: &str,
        wkn: &str,
    ) -> surrealdb::Result<Vec<Stock>> {
        let q = format!("SELECT * FROM {} WHERE wkn = $wkn;", table);
        println!("Executing query: {:?} with wkn: {}", q, wkn);
        
        let mut response = self.con.query(q).bind(("wkn", wkn)).await?;
        let stocks: Vec<Stock> = response.take(0)?;
        println!("Retrieved stocks by WKN: {:?}", stocks);

        Ok(stocks)
    }

    /// Update stock information
    pub async fn update_stock(
        &self,
        record_id: surrealdb::sql::Thing,
        stock: Stock,
    ) -> surrealdb::Result<Option<Stock>> {
        println!("Updating stock: {:?}", stock);
        
        let updated: Option<Stock> = self
            .con
            .update(record_id)
            .content(stock)
            .await?;

        println!("Updated stock: {:?}", updated);
        Ok(updated)
    }

    /// Delete a stock record
    pub async fn delete_stock(
        &self,
        record_id: surrealdb::sql::Thing,
    ) -> surrealdb::Result<Option<Stock>> {
        println!("Deleting stock with ID: {:?}", record_id);
        
        let deleted: Option<Stock> = self.con.delete(record_id).await?;
        println!("Deleted stock: {:?}", deleted);
        Ok(deleted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;
    use surrealdb::engine::local::Mem;
    use surrealdb::Surreal;

    #[tokio::test]
    async fn test_add_stock_to_db() -> surrealdb::Result<()> {
        // Setup: Create a new in-memory SurrealDB instance for the test
        let test_stock_name = "TEST".to_string();
        let db = DBMem::new("ns", "db").await?;
        let stock_name = "TEST".to_string();
        let id = surrealdb::sql::Thing::from(("user", "john_doe"));
        let tb = "stocks".to_string();

        db.create(tb.clone(), stock_name, Some(id)).await?;
        let stocks = db.select_stock(tb, "TEST".to_string()).await?;
        
        let stock_check = vec![Stock::new(test_stock_name.clone(), test_stock_name.clone())];
        println!("{stocks:?}");
        let stock = stocks.get(0).unwrap().name.clone();
        let stock_check = stock_check.get(0).unwrap().name.clone();
        
        // Compare only the name fields for equality
        assert_eq!(stock, stock_check);

        Ok(())
    }

    #[tokio::test]
    async fn test_create_comprehensive_stock() -> surrealdb::Result<()> {
        let db = DBMem::new("test_ns", "test_db").await?;
        
        let apple_stock = Stock::new_complete(
            "Apple Inc.".to_string(),
            Some("865985".to_string()),
            Some("US0378331005".to_string()),
            "AAPL".to_string(),
            Some(2_800_000_000_000.0),
            Some(394_328_000_000.0),
        );

        let created = db.create_stock("stocks", apple_stock.clone(), None).await?;
        assert!(created.is_some());
        
        let created_stock = created.unwrap();
        assert_eq!(created_stock.name, apple_stock.name);
        assert_eq!(created_stock.symbol, apple_stock.symbol);
        assert_eq!(created_stock.wkn, apple_stock.wkn);
        assert_eq!(created_stock.isin, apple_stock.isin);
        assert_eq!(created_stock.market_cap, apple_stock.market_cap);
        assert_eq!(created_stock.revenue, apple_stock.revenue);

        Ok(())
    }

    #[tokio::test]
    async fn test_select_by_symbol() -> surrealdb::Result<()> {
        let db = DBMem::new("test_ns", "test_db").await?;
        
        let apple_stock = Stock::new("Apple Inc.".to_string(), "AAPL".to_string());
        db.create_stock("stocks", apple_stock, None).await?;
        
        let stocks = db.select_stock_by_symbol("stocks", "AAPL").await?;
        assert_eq!(stocks.len(), 1);
        assert_eq!(stocks[0].symbol, "AAPL");

        Ok(())
    }

    #[tokio::test]
    async fn test_select_by_isin() -> surrealdb::Result<()> {
        let db = DBMem::new("test_ns", "test_db").await?;
        
        let apple_stock = Stock::new("Apple Inc.".to_string(), "AAPL".to_string())
            .with_isin("US0378331005".to_string());
        db.create_stock("stocks", apple_stock, None).await?;
        
        let stocks = db.select_stock_by_isin("stocks", "US0378331005").await?;
        assert_eq!(stocks.len(), 1);
        assert_eq!(stocks[0].isin, Some("US0378331005".to_string()));

        Ok(())
    }

    #[tokio::test]
    async fn test_update_stock() -> surrealdb::Result<()> {
        let db = DBMem::new("test_ns", "test_db").await?;
        
        let apple_stock = Stock::new("Apple Inc.".to_string(), "AAPL".to_string());
        let created = db.create_stock("stocks", apple_stock, None).await?;
        assert!(created.is_some());
        
        let mut updated_stock = created.unwrap();
        updated_stock.market_cap = Some(3_000_000_000_000.0);
        
        let record_id = updated_stock.id.clone().unwrap();
        let updated = db.update_stock(record_id, updated_stock).await?;
        
        assert!(updated.is_some());
        assert_eq!(updated.unwrap().market_cap, Some(3_000_000_000_000.0));

        Ok(())
    }
}