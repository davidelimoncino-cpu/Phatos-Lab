// Sotto-modulo Schema - Definizione tabelle e inizializzazione database
// Tutti i commenti in italiano

use rusqlite::{Connection, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Rappresenta un'immagine nel catalog
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CatalogImage {
    pub id: i64,
    pub folder_id: i64,
    pub path: String,
    pub filename: String,
    pub file_size: i64,
    pub created_at: String,
    pub modified_at: String,
    pub metadata: String, // JSON string di CatalogImageMetadata
    pub rating: i32,      // Valutazione 0-5
    pub is_favorite: bool,
}

/// Rappresenta una cartella nel catalog
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CatalogFolder {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub path: String,
    pub image_count: i64,
    pub created_at: String,
}

/// Metadata immagine - Catalog
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CatalogImageMetadata {
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub camera: Option<String>,
    pub lens: Option<String>,
    pub iso: Option<u32>,
    pub aperture: Option<String>,
    pub shutter_speed: Option<String>,
    pub focal_length: Option<String>,
    pub date_taken: Option<String>,
}

/// Parametri di ricerca immagini
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SearchParams {
    pub query: Option<String>,
    pub folder_id: Option<i64>,
    pub rating_min: Option<i32>,
    pub favorites_only: bool,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

/// Entry di cronologia modifiche
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HistoryEntry {
    pub id: i64,
    pub image_id: i64,
    pub develop_params: String, // JSON di DevelopParams
    pub timestamp: String,
    pub description: Option<String>,
}

/// Snapshot dello stato editing
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Snapshot {
    pub id: i64,
    pub image_id: i64,
    pub name: String,
    pub develop_params: String, // JSON di DevelopParams
    pub created_at: String,
}

/// Copia virtuale di un'immagine
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VirtualCopy {
    pub id: i64,
    pub source_image_id: i64,
    pub copy_name: String,
    pub develop_params: String, // JSON di DevelopParams per questa copia
    pub created_at: String,
    pub modified_at: String,
}

/// Inizializza il database e crea le tabelle necessarie
pub fn init_database(db_path: &Path) -> Result<Connection> {
    let conn = Connection::open(db_path)?;
    
    // Creazione tabella folders
    conn.execute(
        "CREATE TABLE IF NOT EXISTS folders (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            parent_id INTEGER,
            name TEXT NOT NULL,
            path TEXT NOT NULL UNIQUE,
            image_count INTEGER DEFAULT 0,
            created_at TEXT NOT NULL,
            FOREIGN KEY (parent_id) REFERENCES folders(id) ON DELETE CASCADE
        )",
        [],
    )?;
    
    // Creazione tabella images
    conn.execute(
        "CREATE TABLE IF NOT EXISTS images (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            folder_id INTEGER NOT NULL,
            path TEXT NOT NULL UNIQUE,
            filename TEXT NOT NULL,
            file_size INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            modified_at TEXT NOT NULL,
            metadata TEXT,
            develop_params TEXT DEFAULT '{}',
            rating INTEGER DEFAULT 0,
            is_favorite BOOLEAN DEFAULT 0,
            FOREIGN KEY (folder_id) REFERENCES folders(id) ON DELETE CASCADE
        )",
        [],
    )?;
    
    // Creazione indici per performance
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_images_folder ON images(folder_id)",
        [],
    )?;
    
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_images_rating ON images(rating)",
        [],
    )?;
    
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_images_favorite ON images(is_favorite)",
        [],
    )?;
    
    // Creazione tabella history_entries
    conn.execute(
        "CREATE TABLE IF NOT EXISTS history_entries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            image_id INTEGER NOT NULL,
            develop_params TEXT NOT NULL,
            timestamp TEXT NOT NULL,
            description TEXT,
            FOREIGN KEY (image_id) REFERENCES images(id) ON DELETE CASCADE
        )",
        [],
    )?;
    
    // Creazione tabella snapshots
    conn.execute(
        "CREATE TABLE IF NOT EXISTS snapshots (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            image_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            develop_params TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (image_id) REFERENCES images(id) ON DELETE CASCADE
        )",
        [],
    )?;
    
    // Creazione tabella virtual_copies
    conn.execute(
        "CREATE TABLE IF NOT EXISTS virtual_copies (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            source_image_id INTEGER NOT NULL,
            copy_name TEXT NOT NULL,
            develop_params TEXT NOT NULL,
            created_at TEXT NOT NULL,
            modified_at TEXT NOT NULL,
            FOREIGN KEY (source_image_id) REFERENCES images(id) ON DELETE CASCADE
        )",
        [],
    )?;
    
    // Indici per performance delle nuove tabelle
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_history_image ON history_entries(image_id)",
        [],
    )?;
    
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_history_timestamp ON history_entries(timestamp)",
        [],
    )?;
    
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_snapshots_image ON snapshots(image_id)",
        [],
    )?;
    
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_virtual_copies_source ON virtual_copies(source_image_id)",
        [],
    )?;
    
    // Migrazione: aggiungi colonna develop_params se non esiste
    conn.execute(
        "ALTER TABLE images ADD COLUMN develop_params TEXT DEFAULT '{}'",
        [],
    ).ok(); // Ignore error se colonna già esiste
    
    Ok(conn)
}
