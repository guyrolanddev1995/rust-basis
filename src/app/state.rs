use sqlx::PgPool;
use crate::app::redis::RedisClient;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: RedisClient
}

impl AppState {
    pub fn new(db: PgPool, redis: RedisClient) -> Self {
        Self { db, redis }
    }
}