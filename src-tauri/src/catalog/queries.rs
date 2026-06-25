// Sotto-modulo Queries - Funzioni di lettura/ricerca/filtro
// Tutti i commenti in italiano

use rusqlite::{Connection, Result, params};
use chrono::Utc;
use crate::catalog::schema::{CatalogImage, SearchParams};
use anyhow::Context;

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

/// Cerca immagini con parametri avanzati
pub fn search_images(conn: &Connection, params: SearchParams) -> Result<Vec<CatalogImage>> {
    let mut conditions = Vec::new();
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
