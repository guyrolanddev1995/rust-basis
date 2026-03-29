use redis::AsyncCommands;
use crate::app::state::AppState;
use crate::app::store::models::Category;

pub struct CategoryCache {
    state: AppState
}

impl CategoryCache {
    pub fn new(state: AppState) -> Self {
        Self { state }
    }

    fn get_key(id: i32) -> String {
        format!("category:{}", id)
    }

    pub async fn set_categories(&self, categories: &Vec<Category>) -> Result<(), redis::RedisError> {
        let mut conn = self.state.redis.get_connection().await?;
        let json = serde_json::to_string(categories).unwrap();
        conn.set_ex("categories", json, 3600).await
    }

    pub async fn get_cached_categories(&self) -> Result<Option<Vec<Category>>, redis::RedisError> {
        let mut conn = self.state.redis.get_connection().await?;
        let result: Option<String> = conn.get("categories").await?;
        Ok(result.and_then(|json| serde_json::from_str(&json).ok()))
    }

    pub async fn set_category(&self, category: &Category) -> Result<(), redis::RedisError> {
        let key = CategoryCache::get_key(category.id);
        let json = serde_json::to_string(category).unwrap();

        let mut conn = self.state.redis.get_connection().await?;
        conn.set_ex(&key, json, 3600).await
    }

    pub async fn get_cached_category(&self, id: i32) -> Result<Option<Category>, redis::RedisError> {
        let mut conn = self.state.redis.get_connection().await?;
        let key = CategoryCache::get_key(id);
        let result: Option<String> = conn.get(&key).await?;

        Ok(result.and_then(|json| serde_json::from_str(&json).ok()))
    }

    pub async fn clear_category_cache(&self, id: i32) -> Result<(), redis::RedisError> {
        let mut conn = self.state.redis.get_connection().await?;
        let key = CategoryCache::get_key(id);
        conn.del(&key).await
    }
}