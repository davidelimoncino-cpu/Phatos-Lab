// Sotto-modulo Metadata - Gestione rating/flag/color label/keyword/IPTC
// Tutti i commenti in italiano

use rusqlite::{Connection, Result, params};
use chrono::Utc;

/// Aggiorna i metadata di un'immagine
pub fn update_image_metadata(conn: &Connection, image_id: i64, metadata: &str) -> anyhow::Result<()> {
    let modified_at = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE images SET metadata = ?1, modified_at = ?2 WHERE id = ?3",
        params![metadata, modified_at, image_id],
    )?;
    Ok(())
}

/// Aggiorna valutazione immagine - versione interna riutilizzabile
pub fn update_image_rating_inner(conn: &Connection, image_id: i64, rating: i32) -> Result<()> {
    let modified_at = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE images SET rating = ?1, modified_at = ?2 WHERE id = ?3",
        params![rating, modified_at, image_id],
    )?;
    Ok(())
}

/// Aggiorna valutazione immagine
pub fn update_image_rating(conn: &Connection, image_id: i64, rating: i32) -> Result<()> {
    update_image_rating_inner(conn, image_id, rating)
}

/// Aggiorna stato preferito - versione interna riutilizzabile
pub fn update_image_favorite_inner(conn: &Connection, image_id: i64, is_favorite: bool) -> Result<()> {
    let modified_at = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE images SET is_favorite = ?1, modified_at = ?2 WHERE id = ?3",
        params![is_favorite, modified_at, image_id],
    )?;
    Ok(())
}

/// Aggiorna stato preferito
pub fn update_image_favorite(conn: &Connection, image_id: i64, is_favorite: bool) -> Result<()> {
    update_image_favorite_inner(conn, image_id, is_favorite)
}
