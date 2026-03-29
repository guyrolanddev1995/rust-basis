use sqlx::PgPool;
use crate::app::store::models::{Product, ProductWithCategory};
use crate::app::state::AppState;

pub trait ProductRepository {
    async fn get_all_products(&self) -> Vec<ProductWithCategory>;
    async fn get_product_by_id(&self, id: i32) -> Option<ProductWithCategory>;
    async fn create_product(
        &self,
        name: &str,
        price: i32,
        category_id: Option<i32>,
    ) -> Product;
    async fn update_product(
        &self,
        id: i32,
        name: &str,
        price: i32,
        category_id: Option<i32>,
    ) -> Option<Product>;
    async fn delete_product(&self, id: i32) -> bool;
}

pub struct ProductRepositoryImpl {
    state: AppState,
}

impl ProductRepositoryImpl {
    pub fn new(state: AppState) -> Self {
        Self { state }
    }
}

impl ProductRepository for ProductRepositoryImpl {
    async fn get_all_products(&self) -> Vec<ProductWithCategory> {
        let products: Vec<ProductWithCategory> = sqlx::query_as(
            r#"SELECT p.id, p.name, p.price, c.name as category_name
                    FROM products p
                    LEFT JOIN categories c ON p.category_id = c.id
                    ORDER BY p.id
                "#,
        )
        .fetch_all(&self.state.db)
        .await
        .unwrap();

        if products.is_empty() {
            println!("Aucun produit trouvé")
        } else {
            for product in &products {
                let cat = product.category_name.as_deref().unwrap_or("-");
                println!(
                    "ID: {}, Nom: {}, Prix: {}, Catégorie: {:?}",
                    product.id, product.name, product.price, cat
                );
            }
        }

        products
    }

    async fn get_product_by_id(&self, id: i32) -> Option<ProductWithCategory> {
        let product: Option<ProductWithCategory> = sqlx::query_as(
            r#"SELECT p.id, p.name, p.price, c.name as category_name
                    FROM products p
                    LEFT JOIN categories c on p.category_id = c.id
                    WHERE p.id = $1
                   "#
        )
            .bind(id)
            .fetch_optional(&self.state.db)
            .await
            .unwrap();

        if product.is_none() {
            println!("Aucun produit trouvé avec l'id {}", id);
        }

        product
    }

    async fn create_product(
        &self,
        name: &str,
        price: i32,
        category_id: Option<i32>,
    ) -> Product {
        let product: Product = sqlx::query_as(
            r#"INSERT INTO products (name, price, category_id)
                    VALUES ($1, $2, $3)
                    RETURNING id, name, price, category_id
                "#,
        )
            .bind(name)
            .bind(price)
            .bind(category_id)
            .fetch_one(&self.state.db)
            .await
            .unwrap();

        println!("Produit ajouté avec succès");
        product
    }

    async fn update_product(
        &self,
        id: i32,
        name: &str,
        price: i32,
        category_id: Option<i32>,
    ) -> Option<Product> {
        let product: Option<Product> = sqlx::query_as(
            r#"UPDATE products SET name = $1, price = $2, category_id = $3
                    WHERE id = $4
                    RETURNING id, name, price, category_id
                "#,
        )
            .bind(name)
            .bind(price)
            .bind(category_id)
            .bind(id)
            .fetch_optional(&self.state.db)
            .await
            .unwrap();

        if product.is_none() {
            println!("Aucun produit trouvé avec l'id {}", id);
        }

        product
    }

    async fn delete_product(&self, id: i32) -> bool {
        let result = sqlx::query("DELETE FROM products WHERE id = $1")
            .bind(id)
            .execute(&self.state.db)
            .await
            .unwrap();

        let deleted = result.rows_affected() > 0;

        if !deleted {
            println!("Aucun produit trouvé avec l'id {}", id);
            return false;
        }

        println!("Produit supprimé avec succès");
        true
    }
}
