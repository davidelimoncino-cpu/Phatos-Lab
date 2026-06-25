/**
 * uiUtils.js
 * Helper comuni e inizializzazione controlli interfaccia
 */

import { canvasRenderer } from './canvas.js';

/**
 * Inizializza i resizer dei pannelli per dimensioni persistenti
 */
export function initPanelResizers() {
    // In futuro: implementare resizer per dimensioni persistenti
    console.log('Resizer dei pannelli da implementare');
}

/**
 * Inizializza i controlli zoom
 */
export function initZoomControls() {
    const fitScreenBtn = document.getElementById('fit-screen-btn');
    const zoom100Btn = document.getElementById('zoom-100-btn');

    if (fitScreenBtn) {
        fitScreenBtn.addEventListener('click', () => {
            canvasRenderer.fitToScreen();
        });
    }

    if (zoom100Btn) {
        zoom100Btn.addEventListener('click', () => {
            canvasRenderer.setZoom100();
        });
    }
}
