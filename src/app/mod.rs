use crate::app::config::AppConfig;
use crate::app::database::connect;
use crate::app::redis::RedisClient;
use crate::app::shared::helpers::read_i32;
use crate::app::state::AppState;

mod state;
mod store;
mod redis;
mod config;
mod shared;
mod database;
mod cache;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config = AppConfig::default();

    println!("Starting the application...");
    let pool = connect(&config.database_url).await;
    let redis = RedisClient::new(&config.redis_url)?;

    let state = AppState::new(pool, redis);
    launch_app(&state).await;

    Ok(())
}

async fn launch_app(state: &AppState) {
    println!("Bienvenue dans l'application de gestion de magasin!");

    loop {
        println!("\n╔══════════════════════════════════╗");
        println!("║   APPLICATION DE GESTION STORE   ║");
        println!("╠══════════════════════════════════╣");
        println!("║  1. Gestion du magasin           ║");
        println!("║  2. Gestion des clients          ║");
        println!("║  0. Quitter                      ║");
        println!("╚══════════════════════════════════╝");

        let choice = read_i32("Choisissez une option: ");

        match choice {
            1 => store::menu::run(state).await,
            0 => {
                println!("Au revoir!");
                break;
            }
            _ => println!("Choix invalide, veuillez réessayer"),
        }
    }
}