/**
 * tauriBridge.js
 * Bridge per la comunicazione tra JavaScript e Rust tramite Tauri 2 invoke
 * Tutti i commenti in italiano
 */

import { invoke as tauriInvoke } from '@tauri-apps/api/core';

// Verifica se siamo in ambiente Tauri
const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

/**
 * Invoca un comando Rust dal frontend
 * @param {string} command - Nome del comando Rust da invocare
 * @param {Object} args - Argomenti da passare al comando
 * @returns {Promise<any>} Risposta dal backend Rust
 */
export async function invokeCommand(command, args = {}) {
    if (!isTauri) {
        console.warn('Non in ambiente Tauri, mock command:', command);
        return null;
    }

    try {
        // API Tauri 2 - invoke dei comandi Rust
        const result = await tauriInvoke(command, args);
        return result;
    } catch (error) {
        console.error(`Errore invocando comando ${command}:`, error);
        throw error;
    }
}

/**
 * API per il modulo Catalog
 */
export const catalogAPI = {
    // Aggiunge una nuova cartella al catalog
    addCatalogFolder: (parentId, name, path) => invokeCommand('add_catalog_folder', { parent_id: parentId, name, path }),

    // Ottiene tutte le cartelle radice
    getRootFolders: () => invokeCommand('get_root_folders'),

    // Ottiene le sottocartelle
    getSubfolders: (parentId) => invokeCommand('get_subfolders', { parent_id: parentId }),

    // Aggiunge un'immagine al catalog
    addCatalogImage: (folderId, path, filename, fileSize) => invokeCommand('add_catalog_image', { folder_id: folderId, path, filename, file_size: fileSize }),

    // Ottiene le immagini di una cartella
    getFolderImages: (folderId) => invokeCommand('get_folder_images', { folder_id: folderId }),

    // Carica un'immagine dal filesystem
    loadImage: (path) => invokeCommand('load_image', { path }),

    // Genera preview dell'immagine
    generateImagePreview: (path, maxWidth, maxHeight) => invokeCommand('generate_image_preview', { path, max_width: maxWidth, max_height: maxHeight }),

    // Aggiorna valutazione immagine
    updateImageRating: (imageId, rating) => invokeCommand('update_image_rating', { image_id: imageId, rating }),

    // Aggiorna stato preferito
    updateImageFavorite: (imageId, isFavorite) => invokeCommand('update_image_favorite', { image_id: imageId, is_favorite: isFavorite }),

    // Cerca immagini
    searchCatalogImages: (params) => invokeCommand('search_catalog_images', { params }),

    // API legacy per compatibilitÃ 
    loadCatalogTree: () => catalogAPI.getRootFolders(),
    loadFolderImages: (folderId) => catalogAPI.getFolderImages(folderId),
    searchImages: (query) => catalogAPI.searchCatalogImages({ query }),
    updateImageMetadata: (imageId, metadata) => console.warn('updateImageMetadata da implementare')
};

/**
 * API per il modulo Image Pipeline
 */
export const imagePipelineAPI = {
    // Applica la pipeline completa di sviluppo
    applyDevelopPipeline: (imagePath, developParams) => invokeCommand('apply_develop_pipeline', { image_path: imagePath, params: developParams }),

    // Applica crop all'immagine
    applyCrop: (imagePath, cropParams) => invokeCommand('apply_crop', { image_path: imagePath, params: cropParams }),

    // Applica rotazione all'immagine
    applyRotation: (imagePath, degrees) => invokeCommand('apply_rotation', { image_path: imagePath, degrees }),

    // API legacy per compatibilitÃ 
    loadRawImage: (filePath) => invokeCommand('load_raw_image', { filePath }),

    // Applica operazioni di elaborazione
    applyOperations: (imageId, operations) => invokeCommand('apply_operations', { imageId, operations }),

    // Genera preview
    generatePreview: (imageId, width, height) => invokeCommand('generate_preview', { imageId, width, height }),

    // Reset operazioni
    resetOperations: (imageId) => invokeCommand('reset_operations', { imageId })
};

/**
 * API per il modulo AI Bridge
 */
export const aiAPI = {
    // Invia richiesta a Ollama
    sendToOllama: (prompt, imageData) => invokeCommand('send_to_ollama', { prompt, imageData }),

    // Verifica disponibilitÃ  Ollama
    checkOllamaAvailability: () => invokeCommand('check_ollama_availability')
};

/**
 * API per il modulo Calibration
 */
export const calibrationAPI = {
    // Carica profilo ICC
    loadICCProfile: (profilePath) => invokeCommand('load_icc_profile', { profilePath }),

    // Applica LUT
    applyLUT: (imageId, lutPath) => invokeCommand('apply_lut', { imageId, lutPath })
};

/**
 * API per il modulo Export
 */
export const exportAPI = {
    // Esporta immagine JPEG
    exportJPEG: (imagePath, outputPath, quality) => invokeCommand('export_image_jpeg', { image_path: imagePath, output_path: outputPath, quality }),

    // Esporta immagine WebP
    exportWebP: (imagePath, outputPath, quality) => invokeCommand('export_image_webp', { image_path: imagePath, output_path: outputPath, quality }),

    // Esporta immagine PNG
    exportPNG: (imagePath, outputPath) => invokeCommand('export_image_png', { image_path: imagePath, output_path: outputPath }),

    // Esporta in batch
    exportBatch: (imagePaths, outputPath, format, quality) => invokeCommand('export_batch', { image_paths: imagePaths, output_path: outputPath, format, quality })
};

/**
 * API per il modulo File System Watcher
 */
export const fsWatcherAPI = {
    // Avvia watcher su una cartella
    startWatcher: (folderPath) => invokeCommand('start_watcher', { folderPath }),

    // Ferma watcher
    stopWatcher: () => invokeCommand('stop_watcher'),

    // Ottieni eventi recenti
    getRecentEvents: () => invokeCommand('get_recent_events')
};

/**
 * API per il sistema di editing non distruttivo (History, Snapshots, Virtual Copies)
 */
export const editingAPI = {
    // Aggiunge una voce alla cronologia
    addHistoryEntry: (imageId, developParams, description) => invokeCommand('add_history_entry', { image_id: imageId, develop_params: developParams, description }),

    // Ottiene la cronologia di un'immagine
    getImageHistory: (imageId) => invokeCommand('get_image_history', { image_id: imageId }),

    // Aggiorna i develop_params correnti
    updateImageDevelopParams: (imageId, developParams) => invokeCommand('update_image_develop_params', { image_id: imageId, develop_params: developParams }),

    // Crea uno snapshot
    createSnapshot: (imageId, name, developParams) => invokeCommand('create_snapshot', { image_id: imageId, name, develop_params: developParams }),

    // Ottiene gli snapshot di un'immagine
    getImageSnapshots: (imageId) => invokeCommand('get_image_snapshots', { image_id: imageId }),

    // Elimina uno snapshot
    deleteSnapshot: (snapshotId) => invokeCommand('delete_snapshot', { snapshot_id: snapshotId }),

    // Ripristina uno snapshot
    restoreSnapshot: (snapshotId) => invokeCommand('restore_snapshot', { snapshot_id: snapshotId }),

    // Crea una copia virtuale
    createVirtualCopy: (sourceImageId, copyName, developParams) => invokeCommand('create_virtual_copy', { source_image_id: sourceImageId, copy_name: copyName, develop_params: developParams }),

    // Ottiene le copie virtuali di un'immagine
    getVirtualCopies: (sourceImageId) => invokeCommand('get_virtual_copies', { source_image_id: sourceImageId }),

    // Aggiorna i params di una copia virtuale
    updateVirtualCopyParams: (copyId, developParams) => invokeCommand('update_virtual_copy_params', { copy_id: copyId, develop_params: developParams }),

    // Elimina una copia virtuale
    deleteVirtualCopy: (copyId) => invokeCommand('delete_virtual_copy', { copy_id: copyId }),

    // Rinomina una copia virtuale
    renameVirtualCopy: (copyId, newName) => invokeCommand('rename_virtual_copy', { copy_id: copyId, new_name: newName })
};

/**
 * API per il sistema (dialoghi, ecc.)
 */
export const systemAPI = {
    // Apri dialogo di selezione file
    openFileDialog: (options) => invokeCommand('open_file_dialog', { options }),

    // Salva dialogo
    saveFileDialog: (options) => invokeCommand('save_file_dialog', { options }),

    // Mostra messaggio
    showMessage: (title, message) => invokeCommand('show_message', { title, message })
};
