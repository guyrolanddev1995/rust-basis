pub mod monomorphize {
    trait Summarizable {
        fn summarize(&self) -> String;
    }

    pub struct Tweet {
        username: String,
        content: String
    }

    pub struct NewsArticle {
        headline: String,
        author: String
    }

    impl Tweet {
        fn display_username(&self) -> String {
            format!("@{}", self.username)
        }
    }

    impl NewsArticle {
        fn get_headline(&self) -> String {
            self.headline.clone()
        }
    }

    impl Summarizable for Tweet {
        fn summarize(&self) -> String {
            format!("{}: {}", self.username, self.content)
        }
    }

    impl Summarizable for NewsArticle {
        fn summarize(&self) -> String {
            format!("{}, by {}", self.headline, self.author)
        }
    }

    pub fn notify(item: &Box<dyn Summarizable>) {
        println!("Breaking news: {}", item.summarize());
    }

    pub fn run() {
        let tweet = Tweet {
            username: "rustacean".into(),
            content: "Trait are cool".into()
        };
        let article = NewsArticle {
            headline: "Rust Released".into(),
            author: "The rust team".into()
        };

        let items: Vec<Box<dyn Summarizable>> = vec![Box::new(tweet), Box::new(article)];
        for item in items {
            notify(&item);
        }
    }
}