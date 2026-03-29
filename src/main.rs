use crate::app::run;

mod app;

#[tokio::main]
async fn main() {
   if let Err(e) = run().await {
       eprintln!("Erreur: {}", e);
       std::process::exit(1);
   }
}
