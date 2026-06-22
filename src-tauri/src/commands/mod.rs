// Modulo comandi Tauri
// Tutti i commenti in italiano

use tauri::State;
use std::sync::Mutex;
use crate::catalog::*;
use crate::export::*;
use base64::Engine as _;

/// Stato dell'applicazione condiviso
#[derive(Default)]
pub struct AppState {
    pub db_path: Mutex<Option<String>>,
}

/// Aggiunge una nuova cartella al catalog
#[tauri::command]
pub fn add_catalog_folder(state: State<AppState>, parent_id: Option<i64>, name: String, path: String) -> Result<i64, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    add_folder(&conn, parent_id, &name, &path)
        .map_err(|e| e.to_string())
}

/// Ottiene tutte le cartelle radice
#[tauri::command]
pub fn get_root_folders(state: State<AppState>) -> Result<Vec<CatalogFolder>, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    get_root_folders_inner(&conn)
        .map_err(|e| e.to_string())
}

/// Ottiene le sottocartelle
#[tauri::command]
pub fn get_subfolders(state: State<AppState>, parent_id: i64) -> Result<Vec<CatalogFolder>, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    get_subfolders_inner(&conn, parent_id)
        .map_err(|e| e.to_string())
}

/// Aggiunge un'immagine al catalog
#[tauri::command]
pub fn add_catalog_image(state: State<AppState>, folder_id: i64, path: String, filename: String, file_size: i64) -> Result<i64, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    add_image(&conn, folder_id, &path, &filename, file_size)
        .map_err(|e| e.to_string())
}

/// Ottiene le immagini di una cartella
#[tauri::command]
pub fn get_folder_images(state: State<AppState>, folder_id: i64) -> Result<Vec<CatalogImage>, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    get_folder_images_inner(&conn, folder_id)
        .map_err(|e| e.to_string())
}

/// Carica un'immagine dal filesystem
#[tauri::command]
pub fn load_image(path: String) -> Result<ImageData, String> {
    let processable = crate::image::load_image(&path).map_err(|e| e.to_string())?;
    
    Ok(ImageData {
        id: processable.id,
        width: processable.metadata.width,
        height: processable.metadata.height,
        format: processable.metadata.format,
    })
}

/// Genera preview dell'immagine
#[tauri::command]
pub fn generate_image_preview(path: String, max_width: u32, max_height: u32) -> Result<String, String> {
    let processable = crate::image::load_image(&path).map_err(|e| e.to_string())?;
    let params = crate::image::PreviewParams {
        max_width,
        max_height,
        quality: 85,
    };
    
    let preview = crate::image::generate_preview(&processable, &params).map_err(|e| e.to_string())?;
    
    // Converti in base64 con nuova API
    let mut buffer = Vec::new();
    preview.write_to(&mut std::io::Cursor::new(&mut buffer), image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    
    let encoded = base64::prelude::BASE64_STANDARD.encode(&buffer);
    Ok(format!("data:image/png;base64,{}", encoded))
}

/// Aggiorna valutazione immagine
#[tauri::command]
pub fn update_image_rating(state: State<AppState>, image_id: i64, rating: i32) -> Result<(), String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    update_image_rating_inner(&conn, image_id, rating)
        .map_err(|e| e.to_string())
}

/// Aggiorna stato preferito
#[tauri::command]
pub fn update_image_favorite(state: State<AppState>, image_id: i64, is_favorite: bool) -> Result<(), String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    update_image_favorite_inner(&conn, image_id, is_favorite)
        .map_err(|e| e.to_string())
}

/// Cerca immagini
#[tauri::command]
pub fn search_catalog_images(state: State<AppState>, params: SearchParams) -> Result<Vec<CatalogImage>, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    search_images(&conn, params)
        .map_err(|e| e.to_string())
}

/// Esporta immagine come JPEG
#[tauri::command]
pub fn export_image_jpeg(image_path: String, output_path: String, quality: u8) -> Result<(), String> {
    // Carica immagine
    let processable = crate::image::load_image(&image_path)
        .map_err(|e| e.to_string())?;
    
    // Esporta
    export_jpeg(&processable.data, std::path::Path::new(&output_path), quality)
        .map_err(|e| e.to_string())
}

/// Esporta immagine come WebP
#[tauri::command]
pub fn export_image_webp(image_path: String, output_path: String, quality: u8) -> Result<(), String> {
    // Carica immagine
    let processable = crate::image::load_image(&image_path)
        .map_err(|e| e.to_string())?;
    
    // Esporta
    export_webp(&processable.data, std::path::Path::new(&output_path), quality)
        .map_err(|e| e.to_string())
}

/// Esporta immagine come PNG
#[tauri::command]
pub fn export_image_png(image_path: String, output_path: String) -> Result<(), String> {
    // Carica immagine
    let processable = crate::image::load_image(&image_path)
        .map_err(|e| e.to_string())?;
    
    // Esporta
    export_png(&processable.data, std::path::Path::new(&output_path))
        .map_err(|e| e.to_string())
}

/// Dati immagine compressi per il frontend
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct ImageData {
    pub id: i64,
    pub width: u32,
    pub height: u32,
    pub format: String,
}
