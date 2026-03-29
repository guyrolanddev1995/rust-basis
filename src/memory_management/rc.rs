pub mod rc_exemple1 {
    use std::rc::Rc;

    #[derive(Debug)]
    struct SharedConfig {
        version: String,
        api_key: String,
    }

    #[derive(Debug)]
    struct ServiceA {
        id: u32,
        config: Rc<SharedConfig>,
    }

    #[derive(Debug)]
    struct ServiceB {
        name: String,
        config: Rc<SharedConfig>,
    }

    pub fn run() {
        let shared_config = Rc::new(SharedConfig {
            version: "v1.2.3".to_string(),
            api_key: "123456789".to_string(),
        });

        println!(
            "Shared Config: Version={}, API Key={}",
            shared_config.version, shared_config.api_key
        );

        let service_a = ServiceA {
            id: 1,
            config: Rc::clone(&shared_config),
        };
        let service_b = ServiceB {
            name: "Service B".to_string(),
            config: Rc::clone(&shared_config),
        };

        println!(
            "After service B created: strong count = {}",
            Rc::strong_count(&shared_config)
        );

        println!("---------");

        println!(
            "Service A: Version={}, API Key={}",
            service_a.config.version, service_a.config.api_key
        );
        println!(
            "Service B: Version={}, API Key={}",
            service_b.config.version, service_b.config.api_key
        );

        println!("Pointer service A {:p}", &*service_a.config);
        println!("Pointer service B {:p}", &*service_b.config);
        println!("Pointer shared config {:p}", &*shared_config);
        println!("---------")
    }
}

pub mod database_exemple {
    use std::rc::Rc;

    struct DatabaseConnection {
        connection: String,
    }

    impl DatabaseConnection {
        fn query(&self, sql: &str) {
            println!("Executing query on {}: {}", self.connection, sql);
        }
    }

    struct UsersService {
        db: Rc<DatabaseConnection>,
    }

    impl UsersService {
        fn do_work(&self) {
            self.db.query("SELECT * FROM users");
        }
    }

    struct OrderService {
        db: Rc<DatabaseConnection>,
    }

    impl OrderService {
        fn do_work(&self) {
            self.db.query("SELECT * FROM orders");
        }
    }

    pub fn run() {
        let db = Rc::new(DatabaseConnection {
            connection: "localhost:5432".to_string(),
        });

        let user_service = UsersService { db: Rc::clone(&db) };
        let order_service = OrderService { db: Rc::clone(&db) };

        println!(
            "Same db? {}",
            Rc::ptr_eq(&user_service.db, &order_service.db)
        );

        user_service.do_work();
        order_service.do_work();
    }
}

pub mod shared_cache_exemple {
    use std::collections::HashMap;
    use std::rc::Rc;

    struct CacheEntry {
        data: String,
        size_bytes: usize,
    }

    struct ImageProcessor {
        cache: Rc<HashMap<String, CacheEntry>>,
    }

    struct ThumbnailGenerator {
        cache: Rc<HashMap<String, CacheEntry>>,
    }

    struct ReportBuilder {
        cache: Rc<HashMap<String, CacheEntry>>,
    }

    pub fn run() {
        let cache = Rc::new(HashMap::from([
            (
                "logo.png".into(),
                CacheEntry {
                    data: "...binary...".into(),
                    size_bytes: 1024,
                },
            ),
            (
                "header.jpg".into(),
                CacheEntry {
                    data: "...binary...".into(),
                    size_bytes: 1024,
                },
            ),
        ]));

        let processor = ImageProcessor {
            cache: Rc::clone(&cache),
        };
        let thumbnail_generator = ThumbnailGenerator {
            cache: Rc::clone(&cache),
        };
        let report_builder = ReportBuilder {
            cache: Rc::clone(&cache),
        };

        println!("Cache size: {}", Rc::strong_count(&cache));
    }
}

pub mod shared_state {
    use std::rc::Rc;

    struct AppState {
        user: String,
        theme: String,
    }

    struct Header {
        state: Rc<AppState>,
    }
    struct Sidebar {
        state: Rc<AppState>,
    }
    struct Content {
        state: Rc<AppState>,
    }

    impl Header {
        fn render(&self) {
            println!("Header welcome: {}", self.state.user)
        }
    }

    impl Sidebar {
        fn render(&self) {
            println!("Sidebar: Theme = {}", self.state.theme)
        }
    }

    impl Content {
        fn render(&self) {
            println!("Content for {}", self.state.user)
        }
    }

    pub fn run() {
        let state = Rc::new(AppState {
            user: String::from("Guy Roland"),
            theme: String::from("dark"),
        });

        let header = Header {
            state: Rc::clone(&state),
        };
        let sidebar = Sidebar {
            state: Rc::clone(&state),
        };
        let content = Content {
            state: Rc::clone(&state),
        };

        header.render();
        sidebar.render();
        content.render();
    }
}
