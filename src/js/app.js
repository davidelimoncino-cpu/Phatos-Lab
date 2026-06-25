/**
 * Phatos Lab v2.0 - Entry point principale dell'applicazione (ES Module)
 * Tutti i commenti in italiano
 */

import { catalogTreeManager, catalogGridManager } from './modules/catalog.js';
import { canvasRenderer } from './modules/canvas.js';
import { adjustmentsManager } from './modules/adjustments.js';
import { histogramManager } from './modules/histogram.js';
import { filmstripManager } from './modules/filmstrip.js';
import { editToolsManager } from './modules/editTools.js';
import { historyManager, snapshotManager, virtualCopyManager } from './modules/editing.js';
import { initPanelResizers, initZoomControls } from './modules/uiUtils.js';

// Wait for DOM ready
document.addEventListener('DOMContentLoaded', function() {
    console.log('Phatos Lab v2.0 inizializzato');

    // Inizializza l'applicazione
    initApp();
});

/**
 * Inizializza l'applicazione
 */
function initApp() {
    console.log('App inizializzata');

    // Inizializza il catalog tree
    catalogTreeManager.loadRootFolders();

    // Inizializza il catalog grid (griglia vuota all'avvio)
    catalogGridManager.render();

    // Inizializza il canvas renderer
    canvasRenderer.init();

    // Inizializza le regolazioni
    adjustmentsManager.init();

    // Inizializza l'istogramma
    histogramManager.init();

    // Inizializza il filmstrip
    filmstripManager.init();

    // Inizializza i controlli zoom
    initZoomControls();

    // Inizializza dimensioni persistenti dei pannelli
    initPanelResizers();

    // Inizializza strumenti editing
    editToolsManager.init();

    // Inizializza manager editing non distruttivo
    historyManager.init();
    snapshotManager.init();
    virtualCopyManager.init();
}
