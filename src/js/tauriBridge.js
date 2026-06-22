/**
 * tauriBridge.js
 * Bridge per la comunicazione tra JavaScript e Rust tramite Tauri 2 invoke
 * Tutti i commenti in italiano
 */

// Verifica se siamo in ambiente Tauri
const isTauri = typeof window.__TAURI__ !== 'undefined';

/**
 * Invoca un comando Rust dal frontend
 * @param {string} command - Nome del comando Rust da invocare
 * @param {Object} args - Argomenti da passare al comando
 * @returns {Promise<any>} Risposta dal backend Rust
 */
async function invokeCommand(command, args = {}) {
    if (!isTauri) {
        console.warn('Non in ambiente Tauri, mock command:', command);
        return null;
    }

    try {
        // API Tauri 2 - invoke dei comandi Rust
        const result = await window.__TAURI__.core.invoke(command, args);
        return result;
    } catch (error) {
        console.error(`Errore invocando comando ${command}:`, error);
        throw error;
    }
}

/**
 * API per il modulo Catalog
 */
const catalogAPI = {
    // Carica l'albero delle cartelle
    loadCatalogTree: () => invokeCommand('load_catalog_tree'),

    // Carica le immagini di una cartella
    loadFolderImages: (folderPath) => invokeCommand('load_folder_images', { folderPath }),

    // Cerca immagini nel database
    searchImages: (query) => invokeCommand('search_images', { query }),

    // Aggiorna metadata di un'immagine
    updateImageMetadata: (imageId, metadata) => invokeCommand('update_image_metadata', { imageId, metadata })
};

/**
 * API per il modulo Image Pipeline
 */
const imagePipelineAPI = {
    // Carica un'immagine RAW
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
const aiAPI = {
    // Invia richiesta a Ollama
    sendToOllama: (prompt, imageData) => invokeCommand('send_to_ollama', { prompt, imageData }),

    // Verifica disponibilità Ollama
    checkOllamaAvailability: () => invokeCommand('check_ollama_availability')
};

/**
 * API per il modulo Calibration
 */
const calibrationAPI = {
    // Carica profilo ICC
    loadICCProfile: (profilePath) => invokeCommand('load_icc_profile', { profilePath }),

    // Applica LUT
    applyLUT: (imageId, lutPath) => invokeCommand('apply_lut', { imageId, lutPath })
};

/**
 * API per il modulo Export
 */
const exportAPI = {
    // Esporta immagine JPEG
    exportJPEG: (imageId, outputPath, quality) => invokeCommand('export_jpeg', { imageId, outputPath, quality }),

    // Esporta immagine WebP
    exportWebP: (imageId, outputPath, quality) => invokeCommand('export_webp', { imageId, outputPath, quality }),

    // Esporta in batch
    exportBatch: (imageIds, outputPath, format, quality) => invokeCommand('export_batch', { imageIds, outputPath, format, quality })
};

/**
 * API per il modulo File System Watcher
 */
const fsWatcherAPI = {
    // Avvia watcher su una cartella
    startWatcher: (folderPath) => invokeCommand('start_watcher', { folderPath }),

    // Ferma watcher
    stopWatcher: () => invokeCommand('stop_watcher'),

    // Ottieni eventi recenti
    getRecentEvents: () => invokeCommand('get_recent_events')
};

/**
 * API per il sistema (dialoghi, ecc.)
 */
const systemAPI = {
    // Apri dialogo di selezione file
    openFileDialog: (options) => invokeCommand('open_file_dialog', { options }),

    // Salva dialogo
    saveFileDialog: (options) => invokeCommand('save_file_dialog', { options }),

    // Mostra messaggio
    showMessage: (title, message) => invokeCommand('show_message', { title, message })
};

// Esporta le API per uso globale
if (typeof module !== 'undefined' && module.exports) {
    module.exports = {
        invokeCommand,
        catalogAPI,
        imagePipelineAPI,
        aiAPI,
        calibrationAPI,
        exportAPI,
        fsWatcherAPI,
        systemAPI
    };
}
