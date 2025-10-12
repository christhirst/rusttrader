use serde::{Deserialize, Serialize};
use surrealdb::sql::Thing;

/// Stock entity representing a stock/security in the database
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Stock {
    /// Optional SurrealDB record ID
    pub id: Option<Thing>,
    /// The name of the stock/company
    pub name: String,
    /// WKN (Wertpapier-Kenn-Nummer) - German security identification number
    pub wkn: Option<String>,
    /// ISIN (International Securities Identification Number)
    pub isin: Option<String>,
    /// Trading symbol/ticker
    pub symbol: String,
    /// Market capitalization in the stock's primary currency
    pub market_cap: Option<f64>,
    /// Annual revenue in the stock's primary currency
    pub revenue: Option<f64>,
}

impl Stock {
    /// Creates a new Stock instance with required fields
    pub fn new(name: String, symbol: String) -> Self {
        Self {
            id: None,
            name,
            wkn: None,
            isin: None,
            symbol,
            market_cap: None,
            revenue: None,
        }
    }

    /// Creates a new Stock instance with all fields
    pub fn new_complete(
        name: String,
        wkn: Option<String>,
        isin: Option<String>,
        symbol: String,
        market_cap: Option<f64>,
        revenue: Option<f64>,
    ) -> Self {
        Self {
            id: None,
            name,
            wkn,
            isin,
            symbol,
            market_cap,
            revenue,
        }
    }

    /// Sets the WKN for the stock
    pub fn with_wkn(mut self, wkn: String) -> Self {
        self.wkn = Some(wkn);
        self
    }

    /// Sets the ISIN for the stock
    pub fn with_isin(mut self, isin: String) -> Self {
        self.isin = Some(isin);
        self
    }

    /// Sets the market cap for the stock
    pub fn with_market_cap(mut self, market_cap: f64) -> Self {
        self.market_cap = Some(market_cap);
        self
    }

    /// Sets the revenue for the stock
    pub fn with_revenue(mut self, revenue: f64) -> Self {
        self.revenue = Some(revenue);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stock_creation() {
        let stock = Stock::new("Apple Inc.".to_string(), "AAPL".to_string());
        
        assert_eq!(stock.name, "Apple Inc.");
        assert_eq!(stock.symbol, "AAPL");
        assert!(stock.wkn.is_none());
        assert!(stock.isin.is_none());
        assert!(stock.market_cap.is_none());
        assert!(stock.revenue.is_none());
    }

    #[test]
    fn test_stock_with_builder_methods() {
        let stock = Stock::new("Apple Inc.".to_string(), "AAPL".to_string())
            .with_wkn("865985".to_string())
            .with_isin("US0378331005".to_string())
            .with_market_cap(2_800_000_000_000.0)
            .with_revenue(394_328_000_000.0);

        assert_eq!(stock.name, "Apple Inc.");
        assert_eq!(stock.symbol, "AAPL");
        assert_eq!(stock.wkn, Some("865985".to_string()));
        assert_eq!(stock.isin, Some("US0378331005".to_string()));
        assert_eq!(stock.market_cap, Some(2_800_000_000_000.0));
        assert_eq!(stock.revenue, Some(394_328_000_000.0));
    }

    #[test]
    fn test_stock_complete_constructor() {
        let stock = Stock::new_complete(
            "Microsoft Corporation".to_string(),
            Some("870747".to_string()),
            Some("US5949181045".to_string()),
            "MSFT".to_string(),
            Some(2_500_000_000_000.0),
            Some(211_915_000_000.0),
        );

        assert_eq!(stock.name, "Microsoft Corporation");
        assert_eq!(stock.symbol, "MSFT");
        assert_eq!(stock.wkn, Some("870747".to_string()));
        assert_eq!(stock.isin, Some("US5949181045".to_string()));
        assert_eq!(stock.market_cap, Some(2_500_000_000_000.0));
        assert_eq!(stock.revenue, Some(211_915_000_000.0));
    }
}