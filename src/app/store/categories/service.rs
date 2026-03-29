use std::sync::Arc;
use crate::app::cache::RedisCache;
use crate::app::state::AppState;
use crate::app::store::categories::category_repository::{CategoryRepository};
use crate::app::store::categories::models::Category;

#[derive(Clone)]
pub struct CategoryService {
    repository: Arc<dyn CategoryRepository>,
    cache: RedisCache<Category>,
}

impl CategoryService {
    pub fn new(repository: Arc<dyn CategoryRepository>, cache: RedisCache<Category>) -> Self {
        Self {
            repository,
            cache
        }
    }

    pub async fn get_all(&self) -> Result<Vec<Category>, Box<dyn std::error::Error>> {
        if let Ok(Some(cached)) = self.cache.get_all().await {
            println!("⚡ Catégories depuis le cache");
            return Ok(cached);
        }

        let categories = self.repository.find_all().await?;
        self.cache.set_all(&categories).await.ok();

        Ok(categories)
    }

    pub async fn get_by_id(&self, id: i32) -> Result<Option<Category>, Box<dyn std::error::Error>> {
        if let Ok(Some(cached)) = self.cache.get(id).await {
            println!("⚡ Catégorie #{} depuis le cache", id);
            return Ok(Some(cached));
        }

        let category = self.repository.find_by_id(id).await?;

        if let Some(ref cat) = category {
            self.cache.set(cat).await.ok();
        }

        Ok(category)
    }

    pub async fn create(&self, name: &str) -> Result<Category, Box<dyn std::error::Error>> {
        let name = name.trim();

        if name.is_empty() {
            return Err("Le nom de la catégorie est obligatoire".into());
        }

        if name.len() < 2 {
            return Err("Le nom de la catégorie doit contenir au moins 2 caractères".into());
        }

        let existing = self.repository.find_all().await?;
        if existing.iter().any(|cat| cat.name == name) {
            return Err("Une catégorie avec ce nom existe déjà".into());
        }

        let category = self.repository.create(name).await?;
        self.cache.delete_all().await.ok();

        println!("✅ Catégorie créée : [{}] {}", category.id, category.name);
        Ok(category)
    }

    pub async fn update(&self, id: i32, name: &str) -> Result<Option<Category>, Box<dyn std::error::Error>> {
        let name = name.trim();
        if name.is_empty() {
            return Err("Le nom de la catégorie ne peut pas être vide".into());
        }

        let category = self.repository.update(id, name).await?;

        // Invalider les caches
        self.cache.delete(id).await.ok();
        self.cache.delete_all().await.ok();

        match &category {
            Some(c) => println!("✅ Catégorie mise à jour : [{}] {}", c.id, c.name),
            None => println!("⚠️ Catégorie #{} non trouvée", id),
        }

        Ok(category)
    }

    pub async fn delete(&self, id: i32) -> Result<bool, Box<dyn std::error::Error>> {
        let deleted = self.repository.delete(id).await?;

        if deleted {
            self.cache.delete(id).await.ok();
            self.cache.delete_all().await.ok();
            println!("✅ Catégorie #{} supprimée", id);
        } else {
            println!("⚠️ Catégorie #{} non trouvée", id);
        }

        Ok(deleted)
    }
}