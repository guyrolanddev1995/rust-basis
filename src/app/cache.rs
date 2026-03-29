use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use crate::app::state::AppState;

pub trait Cacheable {
    fn cache_id(&self) -> i32;
    fn cache_prefix() -> &'static str;
}

#[derive(Clone)]
pub struct RedisCache<T> {
    state: AppState,
    ttl: u64,
    _marker: std::marker::PhantomData<T>
}

impl<T> RedisCache<T>
where
    T: Serialize + for<'de> Deserialize<'de> + Cacheable
{
    pub fn new(state: AppState) -> Self {
        Self { state, ttl: 3600, _marker: std::marker::PhantomData }
    }

    pub fn with_ttl(mut self, ttl: u64) -> Self {
        self.ttl = ttl;
        self
    }

    fn key_one(id: i32) -> String {
        format!("{}:{}", T::cache_prefix(), id)
    }

    fn key_all() -> String {
        format!("{}:all", T::cache_prefix())
    }

    pub async fn set(&self, item: &T) -> Result<(), redis::RedisError> {
        let mut conn = self.state.redis.get_connection().await?;
        let key = Self::key_one(item.cache_id());
        let json = serde_json::to_string(item).unwrap();

        conn.set_ex(&key, json, self.ttl).await
    }

    pub async fn get(&self, id: i32) -> Result<Option<T>, redis::RedisError> {
        let mut conn = self.state.redis.get_connection().await?;
        let key = Self::key_one(id);
        let result: Option<String> = conn.get(&key).await?;

        Ok(result.and_then(|json| serde_json::from_str(&json).ok()))
    }

    pub async fn delete(&self, id: i32) -> Result<(), redis::RedisError> {
        let mut conn = self.state.redis.get_connection().await?;
        conn.del(Self::key_one(id)).await
    }

    pub async fn set_all(&self, items: &Vec<T>) -> Result<(), redis::RedisError> {
        let mut conn = self.state.redis.get_connection().await?;
        let json = serde_json::to_string(items).unwrap();
        conn.set_ex(Self::key_all(), json, self.ttl).await
    }

    pub async fn get_all(&self) -> Result<Option<Vec<T>>, redis::RedisError> {
        let mut conn = self.state.redis.get_connection().await?;
        let result: Option<String> = conn.get(Self::key_all()).await?;
        Ok(result.and_then(|json| serde_json::from_str(&json).ok()))
    }

    pub async fn delete_all(&self) -> Result<(), redis::RedisError> {
        let mut conn = self.state.redis.get_connection().await?;
        conn.del(Self::key_all()).await
    }
}