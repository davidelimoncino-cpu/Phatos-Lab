// Modulo comandi Tauri
// Tutti i commenti in italiano

use tauri::State;
use std::sync::Mutex;
use crate::catalog::*;
use crate::export::*;
use base64::Engine as _;
use image::codecs::png::PngEncoder;
use image::ImageEncoder;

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

/// Applica la pipeline di sviluppo completa
#[tauri::command]
pub fn apply_develop_pipeline(image_path: String, params: crate::image::operations::DevelopParams) -> Result<String, String> {
    use crate::image::operations;
    
    let mut processable = crate::image::load_image(&image_path).map_err(|e| e.to_string())?;
    
    // Applica la pipeline
    let result = operations::apply_develop_pipeline(&processable.data, &params)
        .map_err(|e| e.to_string())?;
    
    // Aggiorna l'immagine
    processable.data = result;
    processable.is_modified = true;
    
    // Converti in base64 per preview
    let mut buffer = Vec::new();
    processable.data.write_to(&mut std::io::Cursor::new(&mut buffer), image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    
    let encoded = base64::prelude::BASE64_STANDARD.encode(&buffer);
    Ok(format!("data:image/png;base64,{}", encoded))
}

/// Parametri per crop
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct CropParams {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Applica crop all'immagine
#[tauri::command]
pub fn apply_crop(image_path: String, params: CropParams) -> Result<String, String> {
    use crate::image;
    
    let mut processable = image::load_image(&image_path).map_err(|e| e.to_string())?;
    
    // Applica crop
    let cropped = processable.data.crop(
        params.x as u32,
        params.y as u32,
        params.width as u32,
        params.height as u32
    );
    
    processable.data = cropped;
    processable.is_modified = true;
    
    // Converti in base64
    let mut buffer = Vec::new();
    let encoder = PngEncoder::new(std::io::Cursor::new(&mut buffer));
    encoder.write_image(
        processable.data.as_bytes(),
        processable.data.width(),
        processable.data.height(),
        processable.data.color().into()
    ).map_err(|e| e.to_string())?;
    
    let encoded = base64::prelude::BASE64_STANDARD.encode(&buffer);
    Ok(format!("data:image/png;base64,{}", encoded))
}

/// Applica rotazione all'immagine
#[tauri::command]
pub fn apply_rotation(image_path: String, degrees: i32) -> Result<String, String> {
    use crate::image;
    
    let mut processable = image::load_image(&image_path).map_err(|e| e.to_string())?;
    
    // Applica rotazione
    let rotated = match degrees {
        90 => processable.data.rotate90(),
        -90 => processable.data.rotate270(),
        180 => processable.data.rotate180(),
        270 => processable.data.rotate270(),
        -180 => processable.data.rotate180(),
        _ => return Err("Angolo di rotazione non supportato".to_string())
    };
    
    processable.data = rotated;
    processable.is_modified = true;
    
    // Converti in base64
    let mut buffer = Vec::new();
    let encoder = PngEncoder::new(std::io::Cursor::new(&mut buffer));
    encoder.write_image(
        processable.data.as_bytes(),
        processable.data.width(),
        processable.data.height(),
        processable.data.color().into()
    ).map_err(|e| e.to_string())?;
    
    let encoded = base64::prelude::BASE64_STANDARD.encode(&buffer);
    Ok(format!("data:image/png;base64,{}", encoded))
}

// ===== COMANDI PER HISTORY, SNAPSHOTS E VIRTUAL COPIES =====

/// Aggiunge una voce alla cronologia delle modifiche
#[tauri::command]
pub fn add_history_entry(state: State<AppState>, image_id: i64, develop_params: String, description: Option<String>) -> Result<i64, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::add_history_entry(&conn, image_id, &develop_params, description.as_deref())
        .map_err(|e| e.to_string())
}

/// Ottiene la cronologia di un'immagine
#[tauri::command]
pub fn get_image_history(state: State<AppState>, image_id: i64) -> Result<Vec<crate::catalog::HistoryEntry>, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::get_image_history(&conn, image_id)
        .map_err(|e| e.to_string())
}

/// Aggiorna i develop_params correnti di un'immagine
#[tauri::command]
pub fn update_image_develop_params(state: State<AppState>, image_id: i64, develop_params: String) -> Result<(), String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::update_image_develop_params(&conn, image_id, &develop_params)
        .map_err(|e| e.to_string())
}

/// Crea uno snapshot
#[tauri::command]
pub fn create_snapshot(state: State<AppState>, image_id: i64, name: String, develop_params: String) -> Result<i64, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::create_snapshot(&conn, image_id, &name, &develop_params)
        .map_err(|e| e.to_string())
}

/// Ottiene gli snapshot di un'immagine
#[tauri::command]
pub fn get_image_snapshots(state: State<AppState>, image_id: i64) -> Result<Vec<crate::catalog::Snapshot>, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::get_image_snapshots(&conn, image_id)
        .map_err(|e| e.to_string())
}

/// Elimina uno snapshot
#[tauri::command]
pub fn delete_snapshot(state: State<AppState>, snapshot_id: i64) -> Result<(), String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::delete_snapshot(&conn, snapshot_id)
        .map_err(|e| e.to_string())
}

/// Ripristina uno snapshot
#[tauri::command]
pub fn restore_snapshot(state: State<AppState>, snapshot_id: i64) -> Result<(), String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::restore_snapshot(&conn, snapshot_id)
        .map_err(|e| e.to_string())
}

/// Crea una copia virtuale
#[tauri::command]
pub fn create_virtual_copy(state: State<AppState>, source_image_id: i64, copy_name: String, develop_params: String) -> Result<i64, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::create_virtual_copy(&conn, source_image_id, &copy_name, &develop_params)
        .map_err(|e| e.to_string())
}

/// Ottiene le copie virtuali di un'immagine
#[tauri::command]
pub fn get_virtual_copies(state: State<AppState>, source_image_id: i64) -> Result<Vec<crate::catalog::VirtualCopy>, String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::get_virtual_copies(&conn, source_image_id)
        .map_err(|e| e.to_string())
}

/// Aggiorna i params di una copia virtuale
#[tauri::command]
pub fn update_virtual_copy_params(state: State<AppState>, copy_id: i64, develop_params: String) -> Result<(), String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::update_virtual_copy_params(&conn, copy_id, &develop_params)
        .map_err(|e| e.to_string())
}

/// Elimina una copia virtuale
#[tauri::command]
pub fn delete_virtual_copy(state: State<AppState>, copy_id: i64) -> Result<(), String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::delete_virtual_copy(&conn, copy_id)
        .map_err(|e| e.to_string())
}

/// Rinomina una copia virtuale
#[tauri::command]
pub fn rename_virtual_copy(state: State<AppState>, copy_id: i64, new_name: String) -> Result<(), String> {
    let db_path = state.db_path.lock().unwrap();
    let db_path = db_path.as_ref().ok_or("Database non inizializzato")?;
    
    let conn = crate::catalog::init_database(std::path::Path::new(db_path))
        .map_err(|e| e.to_string())?;
    
    crate::catalog::rename_virtual_copy(&conn, copy_id, &new_name)
        .map_err(|e| e.to_string())
}
