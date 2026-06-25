// Sotto-modulo Collections - Gestione collezioni (cartelle manuali, smart collections)
// Tutti i commenti in italiano

use rusqlite::{Connection, Result, params};
use chrono::Utc;
use crate::catalog::schema::CatalogFolder;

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

/// Ottiene le sottocartelle di una cartella specifica
pub fn get_subfolders(conn: &Connection, parent_id: i64) -> Result<Vec<CatalogFolder>> {
    get_subfolders_inner(conn, parent_id)
}

/// Elimina una cartella dal catalog
pub fn delete_folder(conn: &Connection, folder_id: i64) -> Result<()> {
    conn.execute("DELETE FROM folders WHERE id = ?1", params![folder_id])?;
    Ok(())
}
