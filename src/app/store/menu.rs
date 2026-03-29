use crate::app::store::categories::category_repository::{CategoryRepository, CategoryRepositoryImpl};
use crate::app::shared::helpers::{read_i32, read_optional_i32, read_string};
use crate::app::store::product_repository::{ProductRepository, ProductRepositoryImpl};
use crate::app::state::AppState;

async fn categories_menu(state: &AppState) {
    let category_repository = CategoryRepositoryImpl::new(state.clone());

    loop {
        println!("\n╔══════════════════════════════════╗");
        println!("║     GESTION DES CATÉGORIES       ║");
        println!("╠══════════════════════════════════╣");
        println!("║  1. Lister les catégories        ║");
        println!("║  2. Chercher une catégorie       ║");
        println!("║  3. Ajouter une catégorie        ║");
        println!("║  4. Modifier une catégorie       ║");
        println!("║  5. Supprimer une catégorie      ║");
        println!("║  0. Retour au menu principal     ║");
        println!("╚══════════════════════════════════╝");

        let choice = read_i32("Choisissez une option: ");

        match choice {
            1 => {
                println!("\n-- Liste des catégories ---");
                category_repository.get_all_categories().await;
            }
            2 => {
                let id = read_i32("Entrez l'ID de la catégorie à chercher: ");
                category_repository.get_category_by_id(id).await;
            }
            3 => {
                let name = read_string("Nom de la catégorie: ");
                category_repository.create_category(&name).await;
            }
            4 => {
                let id = read_i32("Entrez l'ID de la catégorie à modifier: ");
                let name = read_string("Nouveau nom de la catégorie: ");
                category_repository.update_category(id, &name).await;
            }
            5 => {
                let id = read_i32("Entrez l'ID de la catégorie à supprimer: ");
                category_repository.delete_category(id).await;
            }
            0 => break,
            _ => println!("Choix invalide")
        }
    }
}

async fn products_menu(state: &AppState) {
    let product_repository = ProductRepositoryImpl::new(state.clone());
    let category_repository = CategoryRepositoryImpl::new(state.clone());

    loop {
        println!("\n╔══════════════════════════════════╗");
        println!("║      GESTION DES PRODUITS        ║");
        println!("╠══════════════════════════════════╣");
        println!("║  1. Lister les produits          ║");
        println!("║  2. Chercher un produit          ║");
        println!("║  3. Ajouter un produit           ║");
        println!("║  4. Modifier un produit          ║");
        println!("║  5. Supprimer un produit         ║");
        println!("║  0. Retour au menu principal     ║");
        println!("╚══════════════════════════════════╝");

        let choice = read_i32("Choisissez une option: ");

        match choice {
            1 => {
                println!("\n-- Liste des produits ---");
                product_repository.get_all_products().await;
            }
            2 => {
                let id = read_i32("Entrez l'ID du produit à chercher: ");
                if let Some(product) = product_repository.get_product_by_id(id).await {
                    println!("\n-- Produit trouvé ---");
                    println!("ID: {}", product.id);
                    println!("Nom: {}", product.name);
                    println!("Prix: {} FCFA", product.price);

                    match product.category_name {
                        Some(cat_name) => println!("Catégorie: {}", cat_name),
                        None => println!("Catégorie: -")
                    }
                } else {
                    println!("\n-- Produit non trouvé ---");
                }
            }
            3 => {
                let name = read_string("Nom du produit: ");
                let price = read_i32("Prix du produit(FCFA): ");

                println!("\n--- Categories disponibles ----");
                category_repository.get_all_categories().await;

                let cat_id = read_optional_i32("ID de la catégorie(vide = sans catégorie):");
                product_repository.create_product(&name, price, cat_id).await;
            }
            4 => {
                let id = read_i32("Id du produit à modifier: ");
                let name = read_string("Nouveau nom du produit: ");
                let price = read_i32("Nouveau prix du produit(FCFA): ");

                println!("\n--- Categories disponibles ----");
                category_repository.get_all_categories().await;

                let cat_id = read_optional_i32("ID de la catégorie(vide = sans catégorie):");
                product_repository.update_product(id, &name, price, cat_id).await;
            }
            5 => {
                let id = read_i32("Id du produit à supprimer: ");
                product_repository.delete_product(id).await;
            }
            0 => break,
            _ => println!("Choix invalide")
        }
    }

}

pub async fn run(state: &AppState) {
    loop {
        println!("\n╔══════════════════════════════════╗");
        println!("║      GESTION DU MAGASIN          ║");
        println!("╠══════════════════════════════════╣");
        println!("║  1. Gestion des catégories       ║");
        println!("║  2. Gestion des produits         ║");
        println!("║  0. Retour                       ║");
        println!("╚══════════════════════════════════╝");

        let choice = read_i32("Choisissez une option: ");

        match choice {
            1 => categories_menu(state).await,
            2 => products_menu(state).await,
            0 => break,
            _ => println!("Choix invalide"),
        }
    }
}