// Sotto-modulo Editing - Funzioni per editing non distruttivo (history, snapshots, virtual copies)
// Tutti i commenti in italiano

use rusqlite::{Connection, Result, params};
use chrono::Utc;
use crate::catalog::schema::{HistoryEntry, Snapshot, VirtualCopy};

// ===== FUNZIONI PER GESTIONE HISTORY =====

/// Aggiunge una voce alla cronologia delle modifiche
pub fn add_history_entry(conn: &Connection, image_id: i64, develop_params: &str, description: Option<&str>) -> Result<i64> {
    let timestamp = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO history_entries (image_id, develop_params, timestamp, description) 
         VALUES (?1, ?2, ?3, ?4)",
        params![image_id, develop_params, timestamp, description],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Ottiene tutta la cronologia per un'immagine (ordine cronologico)
pub fn get_image_history(conn: &Connection, image_id: i64) -> Result<Vec<HistoryEntry>> {
    let mut stmt = conn.prepare(
        "SELECT id, image_id, develop_params, timestamp, description 
         FROM history_entries WHERE image_id = ?1 ORDER BY timestamp ASC"
    )?;
    
    let history = stmt.query_map([image_id], |row| {
        Ok(HistoryEntry {
            id: row.get(0)?,
            image_id: row.get(1)?,
            develop_params: row.get(2)?,
            timestamp: row.get(3)?,
            description: row.get(4)?,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;
    
    Ok(history)
}

/// Ottiene l'ultima voce di cronologia per un'immagine
pub fn get_latest_history_entry(conn: &Connection, image_id: i64) -> Result<Option<HistoryEntry>> {
    let mut stmt = conn.prepare(
        "SELECT id, image_id, develop_params, timestamp, description 
         FROM history_entries WHERE image_id = ?1 ORDER BY timestamp DESC LIMIT 1"
    )?;
    
    let mut entries = stmt.query_map([image_id], |row| {
        Ok(HistoryEntry {
            id: row.get(0)?,
            image_id: row.get(1)?,
            develop_params: row.get(2)?,
            timestamp: row.get(3)?,
            description: row.get(4)?,
        })
    })?;
    
    match entries.next() {
        Some(Ok(entry)) => Ok(Some(entry)),
        _ => Ok(None),
    }
}

/// Elimina le voci di cronologia più vecchie (cleanup)
pub fn cleanup_old_history(conn: &Connection, image_id: i64, keep_count: i64) -> Result<()> {
    let total_count = {
        let mut stmt = conn.prepare("SELECT COUNT(*) FROM history_entries WHERE image_id = ?1")?;
        let mut count = stmt.query_map([image_id], |row| row.get::<_, i64>(0))?;
        count.next().unwrap_or(Ok(0)).unwrap_or(0)
    };
    
    if total_count > keep_count {
        let to_delete = total_count - keep_count;
        conn.execute(
            "DELETE FROM history_entries WHERE id IN (
                SELECT id FROM history_entries WHERE image_id = ?1 ORDER BY timestamp ASC LIMIT ?2
            )",
            params![image_id, to_delete],
        )?;
    }
    
    Ok(())
}

/// Aggiorna i develop_params correnti di un'immagine
pub fn update_image_develop_params(conn: &Connection, image_id: i64, develop_params: &str) -> Result<()> {
    let modified_at = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE images SET develop_params = ?1, modified_at = ?2 WHERE id = ?3",
        params![develop_params, modified_at, image_id],
    )?;
    Ok(())
}

/// Ottiene i develop_params correnti di un'immagine
pub fn get_image_develop_params(conn: &Connection, image_id: i64) -> Result<Option<String>> {
    let mut stmt = conn.prepare(
        "SELECT develop_params FROM images WHERE id = ?1"
    )?;
    
    let mut params = stmt.query_map([image_id], |row| row.get::<_, String>(0))?;
    match params.next() {
        Some(Ok(p)) => Ok(Some(p)),
        _ => Ok(None),
    }
}

// ===== FUNZIONI PER GESTIONE SNAPSHOTS =====

/// Crea uno snapshot dello stato corrente
pub fn create_snapshot(conn: &Connection, image_id: i64, name: &str, develop_params: &str) -> Result<i64> {
    let created_at = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO snapshots (image_id, name, develop_params, created_at) 
         VALUES (?1, ?2, ?3, ?4)",
        params![image_id, name, develop_params, created_at],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Ottieni tutti gli snapshot di un'immagine
pub fn get_image_snapshots(conn: &Connection, image_id: i64) -> Result<Vec<Snapshot>> {
    let mut stmt = conn.prepare(
        "SELECT id, image_id, name, develop_params, created_at 
         FROM snapshots WHERE image_id = ?1 ORDER BY created_at DESC"
    )?;
    
    let snapshots = stmt.query_map([image_id], |row| {
        Ok(Snapshot {
            id: row.get(0)?,
            image_id: row.get(1)?,
            name: row.get(2)?,
            develop_params: row.get(3)?,
            created_at: row.get(4)?,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;
    
    Ok(snapshots)
}

/// Elimina uno snapshot
pub fn delete_snapshot(conn: &Connection, snapshot_id: i64) -> Result<()> {
    conn.execute("DELETE FROM snapshots WHERE id = ?1", params![snapshot_id])?;
    Ok(())
}

/// Ripristina uno snapshot (aggiorna develop_params correnti)
pub fn restore_snapshot(conn: &Connection, snapshot_id: i64) -> Result<()> {
    let mut stmt = conn.prepare(
        "SELECT image_id, develop_params FROM snapshots WHERE id = ?1"
    )?;
    
    let mut snapshot = stmt.query_map([snapshot_id], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;
    
    if let Some(Ok((image_id, develop_params))) = snapshot.next() {
        update_image_develop_params(conn, image_id, &develop_params)?;
    }
    
    Ok(())
}

// ===== FUNZIONI PER GESTIONE VIRTUAL COPIES =====

/// Crea una copia virtuale di un'immagine
pub fn create_virtual_copy(conn: &Connection, source_image_id: i64, copy_name: &str, develop_params: &str) -> Result<i64> {
    let created_at = Utc::now().to_rfc3339();
    let modified_at = created_at.clone();
    
    conn.execute(
        "INSERT INTO virtual_copies (source_image_id, copy_name, develop_params, created_at, modified_at) 
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![source_image_id, copy_name, develop_params, created_at, modified_at],
    )?;
    
    Ok(conn.last_insert_rowid())
}

/// Ottiene tutte le copie virtuali di un'immagine
pub fn get_virtual_copies(conn: &Connection, source_image_id: i64) -> Result<Vec<VirtualCopy>> {
    let mut stmt = conn.prepare(
        "SELECT id, source_image_id, copy_name, develop_params, created_at, modified_at 
         FROM virtual_copies WHERE source_image_id = ?1 ORDER BY created_at ASC"
    )?;
    
    let copies = stmt.query_map([source_image_id], |row| {
        Ok(VirtualCopy {
            id: row.get(0)?,
            source_image_id: row.get(1)?,
            copy_name: row.get(2)?,
            develop_params: row.get(3)?,
            created_at: row.get(4)?,
            modified_at: row.get(5)?,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;
    
    Ok(copies)
}

/// Ottiene una copia virtuale per ID
pub fn get_virtual_copy_by_id(conn: &Connection, copy_id: i64) -> Result<Option<VirtualCopy>> {
    let mut stmt = conn.prepare(
        "SELECT id, source_image_id, copy_name, develop_params, created_at, modified_at 
         FROM virtual_copies WHERE id = ?1"
    )?;
    
    let mut copies = stmt.query_map([copy_id], |row| {
        Ok(VirtualCopy {
            id: row.get(0)?,
            source_image_id: row.get(1)?,
            copy_name: row.get(2)?,
            develop_params: row.get(3)?,
            created_at: row.get(4)?,
            modified_at: row.get(5)?,
        })
    })?;
    
    match copies.next() {
        Some(Ok(copy)) => Ok(Some(copy)),
        _ => Ok(None),
    }
}

/// Aggiorna i develop_params di una copia virtuale
pub fn update_virtual_copy_params(conn: &Connection, copy_id: i64, develop_params: &str) -> Result<()> {
    let modified_at = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE virtual_copies SET develop_params = ?1, modified_at = ?2 WHERE id = ?3",
        params![develop_params, modified_at, copy_id],
    )?;
    Ok(())
}

/// Elimina una copia virtuale
pub fn delete_virtual_copy(conn: &Connection, copy_id: i64) -> Result<()> {
    conn.execute("DELETE FROM virtual_copies WHERE id = ?1", params![copy_id])?;
    Ok(())
}

/// Rinomina una copia virtuale
pub fn rename_virtual_copy(conn: &Connection, copy_id: i64, new_name: &str) -> Result<()> {
    conn.execute(
        "UPDATE virtual_copies SET copy_name = ?1 WHERE id = ?2",
        params![new_name, copy_id],
    )?;
    Ok(())
}
