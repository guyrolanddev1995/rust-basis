use crate::app::cache::Cacheable;
use crate::app::store::categories::models::Category;

impl Cacheable for Category {
    fn cache_id(&self) -> i32 { self.id }
    fn cache_prefix() -> &'static str {"category"}
}