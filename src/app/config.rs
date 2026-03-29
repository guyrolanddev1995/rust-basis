pub struct AppConfig {
    pub database_url: String,
    pub redis_url: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            database_url: String::from("postgres://localhost:5432/store"),
            redis_url: String::from("redis://localhost:6379"),
        }
    }
}