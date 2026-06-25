// Modulo Catalog - Database e gestione immagini
// Tutti i commenti in italiano

// Sotto-moduli
pub mod schema;
pub mod queries;
pub mod collections;
pub mod metadata;
pub mod editing;

// Re-export pubblici per compatibilità API
pub use schema::{CatalogImage, CatalogFolder, CatalogImageMetadata, SearchParams, HistoryEntry, Snapshot, VirtualCopy};
pub use schema::init_database;
pub use collections::{add_folder, get_root_folders, get_subfolders, delete_folder};
pub use collections::{get_root_folders_inner, get_subfolders_inner};
pub use queries::{add_image, get_folder_images, get_image_by_id, search_images, delete_image};
pub use queries::get_folder_images_inner;
pub use metadata::{update_image_metadata, update_image_rating, update_image_favorite};
pub use metadata::{update_image_rating_inner, update_image_favorite_inner};
pub use editing::{
    add_history_entry, get_image_history, get_latest_history_entry, cleanup_old_history,
    update_image_develop_params, get_image_develop_params,
    create_snapshot, get_image_snapshots, delete_snapshot, restore_snapshot,
    create_virtual_copy, get_virtual_copies, get_virtual_copy_by_id, update_virtual_copy_params,
    delete_virtual_copy, rename_virtual_copy
};
