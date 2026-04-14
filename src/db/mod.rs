pub mod repository;
pub mod models;

use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};
use anyhow::Result;
use std::path::Path;

/// Database connection manager
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    /// Create a new database connection
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(database_url)
            .await?;

        Ok(Self { pool })
    }

    /// Initialize database with schema
    pub async fn init(&self) -> Result<()> {
        let migrations_path = Path::new("migrations/001_init.sql");

        if migrations_path.exists() {
            let sql = tokio::fs::read_to_string(migrations_path).await?;

            // Split by semicolon and execute each statement
            for statement in sql.split(';') {
                let trimmed = statement.trim();
                if !trimmed.is_empty() {
                    sqlx::query(trimmed)
                        .execute(&self.pool)
                        .await?;
                }
            }

            tracing::info!("Database initialized successfully");
        }

        Ok(())
    }

    /// Get a reference to the connection pool
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Close the database connection
    pub async fn close(self) {
        self.pool.close().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_database_init() {
        let db = Database::new("sqlite::memory:").await.unwrap();
        db.init().await.unwrap();
    }
}
