// Modulo Catalog - Database e gestione immagini
// Tutti i commenti in italiano

use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};
use std::path::Path;
use chrono::Utc;
use anyhow::Context;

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
    
    Ok(conn)
}

/// Aggiunge una nuova cartella al catalog
pub fn add_folder(conn: &Connection, parent_id: Option<i64>, name: &str, path: &str) -> Result<i64> {
    let created_at = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO folders (parent_id, name, path, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![parent_id, name, path, created_at],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Ottiene tutte le cartelle radice (senza parent) - versione interna riutilizzabile
pub fn get_root_folders_inner(conn: &Connection) -> Result<Vec<CatalogFolder>> {
    let mut stmt = conn.prepare(
        "SELECT id, parent_id, name, path, image_count, created_at FROM folders WHERE parent_id IS NULL"
    )?;
    
    let folders = stmt.query_map([], |row| {
        Ok(CatalogFolder {
            id: row.get(0)?,
            parent_id: row.get(1)?,
            name: row.get(2)?,
            path: row.get(3)?,
            image_count: row.get(4)?,
            created_at: row.get(5)?,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;
    
    Ok(folders)
}

/// Ottiene tutte le cartelle radice (senza parent) - wrapper per compatibilità
pub fn get_root_folders(conn: &Connection) -> Result<Vec<CatalogFolder>> {
    get_root_folders_inner(conn)
}

/// Ottiene le sottocartelle di una cartella specifica - versione interna riutilizzabile
pub fn get_subfolders_inner(conn: &Connection, parent_id: i64) -> Result<Vec<CatalogFolder>> {
    let mut stmt = conn.prepare(
        "SELECT id, parent_id, name, path, image_count, created_at FROM folders WHERE parent_id = ?1"
    )?;
    
    let folders = stmt.query_map([parent_id], |row| {
        Ok(CatalogFolder {
            id: row.get(0)?,
            parent_id: row.get(1)?,
            name: row.get(2)?,
            path: row.get(3)?,
            image_count: row.get(4)?,
            created_at: row.get(5)?,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;
    
    Ok(folders)
}

/// Aggiunge una nuova immagine al catalog
pub fn add_image(conn: &Connection, folder_id: i64, path: &str, filename: &str, file_size: i64) -> Result<i64> {
    let created_at = Utc::now().to_rfc3339();
    let modified_at = created_at.clone();
    let empty_metadata = "{}";
    
    conn.execute(
        "INSERT INTO images (folder_id, path, filename, file_size, created_at, modified_at, metadata, rating, is_favorite) 
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![folder_id, path, filename, file_size, created_at, modified_at, empty_metadata, 0, false],
    )?;
    
    let image_id = conn.last_insert_rowid();
    
    // Aggiorna il contatore immagini nella cartella
    conn.execute(
        "UPDATE folders SET image_count = image_count + 1 WHERE id = ?1",
        params![folder_id],
    )?;
    
    Ok(image_id)
}

/// Ottiene tutte le immagini di una cartella - wrapper per compatibilità
pub fn get_folder_images(conn: &Connection, folder_id: i64) -> Result<Vec<CatalogImage>> {
    get_folder_images_inner(conn, folder_id)
}

/// Ottiene tutte le immagini di una cartella - versione interna riutilizzabile
pub fn get_folder_images_inner(conn: &Connection, folder_id: i64) -> Result<Vec<CatalogImage>> {
    let mut stmt = conn.prepare(
        "SELECT id, folder_id, path, filename, file_size, created_at, modified_at, metadata, rating, is_favorite 
         FROM images WHERE folder_id = ?1 ORDER BY filename"
    )?;
    
    let images = stmt.query_map([folder_id], |row| {
        Ok(CatalogImage {
            id: row.get(0)?,
            folder_id: row.get(1)?,
            path: row.get(2)?,
            filename: row.get(3)?,
            file_size: row.get(4)?,
            created_at: row.get(5)?,
            modified_at: row.get(6)?,
            metadata: row.get(7)?,
            rating: row.get(8)?,
            is_favorite: row.get(9)?,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;
    
    Ok(images)
}

/// Ottiene un'immagine per ID
pub fn get_image_by_id(conn: &Connection, image_id: i64) -> Result<Option<CatalogImage>> {
    let mut stmt = conn.prepare(
        "SELECT id, folder_id, path, filename, file_size, created_at, modified_at, metadata, rating, is_favorite 
         FROM images WHERE id = ?1"
    )?;
    
    let mut images = stmt.query_map([image_id], |row| {
        Ok(CatalogImage {
            id: row.get(0)?,
            folder_id: row.get(1)?,
            path: row.get(2)?,
            filename: row.get(3)?,
            file_size: row.get(4)?,
            created_at: row.get(5)?,
            modified_at: row.get(6)?,
            metadata: row.get(7)?,
            rating: row.get(8)?,
            is_favorite: row.get(9)?,
        })
    })?;
    
    match images.next() {
        Some(Ok(image)) => Ok(Some(image)),
        _ => Ok(None),
    }
}

/// Aggiorna i metadata di un'immagine
pub fn update_image_metadata(conn: &Connection, image_id: i64, metadata: &str) -> Result<()> {
    let modified_at = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE images SET metadata = ?1, modified_at = ?2 WHERE id = ?3",
        params![metadata, modified_at, image_id],
    )?;
    Ok(())
}

/// Aggiorna la valutazione di un'immagine - versione interna riutilizzabile
pub fn update_image_rating_inner(conn: &Connection, image_id: i64, rating: i32) -> anyhow::Result<()> {
    let modified_at = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE images SET rating = ?1, modified_at = ?2 WHERE id = ?3",
        params![rating, modified_at, image_id],
    )?;
    Ok(())
}

/// Aggiorna la valutazione di un'immagine - wrapper per compatibilità
pub fn update_image_rating(conn: &Connection, image_id: i64, rating: i32) -> anyhow::Result<()> {
    update_image_rating_inner(conn, image_id, rating)
}

/// Aggiorna lo stato preferito di un'immagine - versione interna riutilizzabile
pub fn update_image_favorite_inner(conn: &Connection, image_id: i64, is_favorite: bool) -> anyhow::Result<()> {
    let modified_at = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE images SET is_favorite = ?1, modified_at = ?2 WHERE id = ?3",
        params![is_favorite, modified_at, image_id],
    )?;
    Ok(())
}

/// Aggiorna lo stato preferito di un'immagine - wrapper per compatibilità
pub fn update_image_favorite(conn: &Connection, image_id: i64, is_favorite: bool) -> anyhow::Result<()> {
    update_image_favorite_inner(conn, image_id, is_favorite)
}

/// Cerca immagini con parametri specifici
pub fn search_images(conn: &Connection, params: SearchParams) -> Result<Vec<CatalogImage>> {
    let mut conditions: Vec<String> = Vec::new();
    let mut sql_params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    
    if let Some(query_text) = &params.query {
        conditions.push("(filename LIKE ? OR path LIKE ?)".to_string());
        sql_params.push(Box::new(format!("%{}%", query_text)));
        sql_params.push(Box::new(format!("%{}%", query_text)));
    }
    
    if let Some(folder_id) = params.folder_id {
        conditions.push("folder_id = ?".to_string());
        sql_params.push(Box::new(folder_id));
    }
    
    if let Some(rating_min) = params.rating_min {
        conditions.push("rating >= ?".to_string());
        sql_params.push(Box::new(rating_min));
    }
    
    if params.favorites_only {
        conditions.push("is_favorite = 1".to_string());
    }
    
    if let Some(date_from) = &params.date_from {
        conditions.push("created_at >= ?".to_string());
        sql_params.push(Box::new(date_from.clone()));
    }
    
    if let Some(date_to) = &params.date_to {
        conditions.push("created_at <= ?".to_string());
        sql_params.push(Box::new(date_to.clone()));
    }
    
    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    };
    
    let query = format!(
        "SELECT id, folder_id, path, filename, file_size, created_at, modified_at, metadata, rating, is_favorite 
         FROM images{} ORDER BY created_at DESC", where_clause
    );
    
    let params_refs: Vec<&dyn rusqlite::ToSql> =
        sql_params.iter().map(|b| b.as_ref()).collect();
    
    let mut stmt = conn.prepare(&query)?;
    let images = stmt.query_map(params_refs.as_slice(), |row| {
        Ok(CatalogImage {
            id: row.get(0)?,
            folder_id: row.get(1)?,
            path: row.get(2)?,
            filename: row.get(3)?,
            file_size: row.get(4)?,
            created_at: row.get(5)?,
            modified_at: row.get(6)?,
            metadata: row.get(7)?,
            rating: row.get(8)?,
            is_favorite: row.get(9)?,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;
    
    Ok(images)
}

/// Elimina un'immagine dal catalog
pub fn delete_image(conn: &Connection, image_id: i64) -> anyhow::Result<()> {
    // Prima ottieni il folder_id
    let image = get_image_by_id(conn, image_id)?
        .context("Immagine non trovata")?;
    let folder_id = image.folder_id;
    
    conn.execute("DELETE FROM images WHERE id = ?1", params![image_id])?;
    
    // Aggiorna il contatore immagini nella cartella
    conn.execute(
        "UPDATE folders SET image_count = image_count - 1 WHERE id = ?1",
        params![folder_id],
    )?;
    
    Ok(())
}

/// Elimina una cartella dal catalog
pub fn delete_folder(conn: &Connection, folder_id: i64) -> Result<()> {
    conn.execute("DELETE FROM folders WHERE id = ?1", params![folder_id])?;
    Ok(())
}
