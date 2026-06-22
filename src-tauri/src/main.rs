// Phatos Lab v2.0 - Punto di ingresso principale
// Tutti i commenti in italiano

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use phatos_lab::commands::{self, AppState};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::add_catalog_folder,
            commands::get_root_folders,
            commands::get_subfolders,
            commands::add_catalog_image,
            commands::get_folder_images,
            commands::load_image,
            commands::generate_image_preview,
            commands::update_image_rating,
            commands::update_image_favorite,
            commands::search_catalog_images,
            commands::export_image_jpeg,
            commands::export_image_webp,
            commands::export_image_png,
        ])
        .run(tauri::generate_context!())
        .expect("Errore durante l'avvio di Tauri");
}
