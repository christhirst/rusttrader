use surrealdb::Surreal;
use surrealdb::engine::local::Db;
use std::fs;

/// Schema management for the SurrealDB stock database
pub struct SchemaManager {
    db: Surreal<Db>,
}

impl SchemaManager {
    /// Create a new schema manager with the given database connection
    pub fn new(db: Surreal<Db>) -> Self {
        Self { db }
    }

    /// Load and apply the schema from the schema.surql file
    pub async fn apply_schema(&self) -> surrealdb::Result<()> {
        let schema_path = "src/db/schema.surql";
        
        match fs::read_to_string(schema_path) {
            Ok(schema_content) => {
                println!("Loading schema from {}", schema_path);
                
                // Split the schema into individual statements and execute them
                let statements: Vec<&str> = schema_content
                    .split(';')
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty() && !s.starts_with("--") && !s.starts_with("/*"))
                    .collect();

                for statement in statements {
                    if !statement.is_empty() {
                        println!("Executing: {}", statement);
                        let mut response = self.db.query(statement).await?;
                        // Consume the response to ensure it's processed
                        let _result: surrealdb::Response = response.check()?;
                    }
                }
                
                println!("Schema applied successfully");
                Ok(())
            },
            Err(e) => {
                eprintln!("Warning: Could not load schema file {}: {}. Continuing without schema constraints.", schema_path, e);
                Ok(()) // Don't fail if schema file isn't found
            }
        }
    }

    /// Create the Stock table with minimal setup (without loading full schema)
    pub async fn create_stock_table(&self) -> surrealdb::Result<()> {
        let create_table_sql = "DEFINE TABLE Stock SCHEMALESS;";
        println!("Creating Stock table");
        
        let mut response = self.db.query(create_table_sql).await?;
        let _result: surrealdb::Response = response.check()?;
        
        println!("Stock table created successfully");
        Ok(())
    }

    /// Apply basic indexes for the Stock table
    pub async fn create_indexes(&self) -> surrealdb::Result<()> {
        let index_statements = vec![
            "DEFINE INDEX idx_symbol ON TABLE Stock COLUMNS symbol UNIQUE;",
            "DEFINE INDEX idx_name ON TABLE Stock COLUMNS name;", 
            "DEFINE INDEX idx_isin ON TABLE Stock COLUMNS isin UNIQUE;",
            "DEFINE INDEX idx_wkn ON TABLE Stock COLUMNS wkn UNIQUE;",
        ];

        println!("Creating indexes for Stock table");
        
        for statement in index_statements {
            println!("Executing: {}", statement);
            let mut response = self.db.query(statement).await?;
            let _result: surrealdb::Response = response.check()?;
        }
        
        println!("Indexes created successfully");
        Ok(())
    }

    /// Initialize the database with table and indexes (convenience method)
    pub async fn initialize(&self) -> surrealdb::Result<()> {
        self.create_stock_table().await?;
        self.create_indexes().await?;
        println!("Database initialization completed");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use surrealdb::engine::local::Mem;
    use surrealdb::Surreal;

    #[tokio::test]
    async fn test_schema_manager_initialization() -> surrealdb::Result<()> {
        // Create an in-memory database for testing
        let db = Surreal::new::<Mem>(()).await?;
        db.use_ns("test_ns").await?;
        db.use_db("test_db").await?;
        
        let schema_manager = SchemaManager::new(db);
        
        // Test table creation
        schema_manager.create_stock_table().await?;
        
        // Test index creation
        schema_manager.create_indexes().await?;
        
        Ok(())
    }

    #[tokio::test]
    async fn test_full_initialization() -> surrealdb::Result<()> {
        // Create an in-memory database for testing
        let db = Surreal::new::<Mem>(()).await?;
        db.use_ns("test_ns").await?;
        db.use_db("test_db").await?;
        
        let schema_manager = SchemaManager::new(db);
        
        // Test full initialization
        schema_manager.initialize().await?;
        
        Ok(())
    }
}