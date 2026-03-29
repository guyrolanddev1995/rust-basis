use sqlx::PgPool;
use crate::app::store::categories::models::Category;

#[async_trait::async_trait]
pub trait CategoryRepository: Send + Sync {
    async fn create(&self, name: &str) -> Result<Category, sqlx::Error>;
    async fn find_all(&self) -> Result<Vec<Category>, sqlx::Error>;
    async fn find_by_id(&self, id: i32) -> Result<Option<Category>, sqlx::Error>;
    async fn update(&self, id: i32, name: &str) -> Result<Option<Category>, sqlx::Error>;
    async fn delete(&self, id: i32) -> Result<bool, sqlx::Error>;
}

pub struct CategoryRepositoryImpl {
    pub pool: PgPool
}

impl CategoryRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl CategoryRepository for CategoryRepositoryImpl {
    async fn create(&self, name: &str) -> Result<Category, sqlx::Error> {
        sqlx::query_as("INSERT INTO categories (name) VALUES ($1) RETURNING id, name")
            .bind(name)
            .fetch_one(&self.pool)
            .await
    }

    async fn find_all(&self) -> Result<Vec<Category>, sqlx::Error> {
        sqlx::query_as("SELECT id, name FROM categories ORDER BY id")
            .fetch_all(&self.pool)
            .await
    }

    async fn find_by_id(&self, id: i32) -> Result<Option<Category>, sqlx::Error> {
        sqlx::query_as("SELECT id, name, FROM categories WHERE id = $id")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    async fn update(&self, id: i32, name: &str) -> Result<Option<Category>, sqlx::Error> {
        sqlx::query_as(
            "UPDATE categories SET name = $1 WHERE id = $2 RETURNING id, name"
        )
            .bind(name)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    async fn delete(&self, id: i32) -> Result<bool, sqlx::Error> {
       let result = sqlx::query("DELETE FROM categories WHERE id = $1")
           .bind(id)
           .execute(&self.pool)
           .await?;

       Ok(result.rows_affected() > 0)
    }
}