use serde::{Deserialize, Serialize};

#[derive(Debug, sqlx::FromRow)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub price: i32,
    pub category_id: Option<i32>
}

#[derive(Debug, sqlx::FromRow)]
pub struct ProductWithCategory {
    pub id: i32,
    pub name: String,
    pub price: i32,
    pub category_name: Option<String>
}