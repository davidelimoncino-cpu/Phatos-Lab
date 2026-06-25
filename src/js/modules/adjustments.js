/**
 * adjustments.js
 * Gestore delle regolazioni (Adjustments Manager)
 */

import { canvasRenderer } from './canvas.js';
import { histogramManager } from './histogram.js';
import { historyManager } from './editing.js';
import { imagePipelineAPI, exportAPI } from '../tauriBridge.js';

export const adjustmentsManager = {
    adjustments: {
        exposure: 0,
        contrast: 0,
        brightness: 0,
        saturation: 0,
        temperature: 6500, // Default 6500K (luce solare)
        tint: 0,
        highlights: 0,
        shadows: 0,
        whites: 0,
        blacks: 0,
        clarity: 0,
        vibrance: 0
    },

    defaultAdjustments: {
        exposure: 0,
        contrast: 0,
        brightness: 0,
        saturation: 0,
        temperature: 6500, // Default 6500K (luce solare)
        tint: 0,
        highlights: 0,
        shadows: 0,
        whites: 0,
        blacks: 0,
        clarity: 0,
        vibrance: 0
    },

    /**
     * Inizializza i controlli di regolazione
     */
    init() {
        const controlsContainer = document.getElementById('adjustments-controls');
        if (!controlsContainer) return;

        // Crea i controlli slider
        this.renderControls(controlsContainer);

        // Crea controlli export
        this.renderExportControls(controlsContainer);
    },

    /**
     * Renderizza i controlli slider
     */
    renderControls(container) {
        const sliderConfig = [
            { id: 'exposure', label: 'Esposizione', min: -5.0, max: 5.0, value: 0, unit: 'EV' },
            { id: 'contrast', label: 'Contrasto', min: -100, max: 100, value: 0, unit: '' },
            { id: 'brightness', label: 'Luminosità', min: -100, max: 100, value: 0, unit: '' },
            { id: 'saturation', label: 'Saturazione', min: -100, max: 100, value: 0, unit: '' },
            { id: 'temperature', label: 'Temperatura', min: 2000, max: 50000, value: 6500, unit: 'K' },
            { id: 'tint', label: 'Tinta', min: -150, max: 150, value: 0, unit: '' },
            { id: 'highlights', label: 'Alti luci', min: -100, max: 100, value: 0, unit: '' },
            { id: 'shadows', label: 'Ombre', min: -100, max: 100, value: 0, unit: '' },
            { id: 'whites', label: 'Bianchi', min: -100, max: 100, value: 0, unit: '' },
            { id: 'blacks', label: 'Neri', min: -100, max: 100, value: 0, unit: '' },
            { id: 'clarity', label: 'Chiarità', min: -100, max: 100, value: 0, unit: '' },
            { id: 'vibrance', label: 'Vibrance', min: -100, max: 100, value: 0, unit: '' }
        ];

        for (const config of sliderConfig) {
            const controlGroup = this.createSliderControl(config);
            container.appendChild(controlGroup);
        }

        // Aggiungi pulsante di reset
        const resetButton = this.createResetButton();
        container.appendChild(resetButton);
    },

    /**
     * Renderizza i controlli export
     */
    renderExportControls(container) {
        const separator = document.createElement('div');
        separator.className = 'adjustment-separator';
        separator.textContent = 'Export';
        container.appendChild(separator);

        // Format selection
        const formatGroup = document.createElement('div');
        formatGroup.className = 'export-format-group';

        const formatLabel = document.createElement('div');
        formatLabel.className = 'export-label';
        formatLabel.textContent = 'Formato:';
        formatGroup.appendChild(formatLabel);

        const formatSelect = document.createElement('select');
        formatSelect.id = 'export-format';
        formatSelect.className = 'export-select';

        const jpegOption = document.createElement('option');
        jpegOption.value = 'jpeg';
        jpegOption.textContent = 'JPEG';
        formatSelect.appendChild(jpegOption);

        const webpOption = document.createElement('option');
        webpOption.value = 'webp';
        webpOption.textContent = 'WebP';
        formatSelect.appendChild(webpOption);

        const pngOption = document.createElement('option');
        pngOption.value = 'png';
        pngOption.textContent = 'PNG';
        formatSelect.appendChild(pngOption);

        formatGroup.appendChild(formatSelect);
        container.appendChild(formatGroup);

        // Quality slider
        const qualityGroup = document.createElement('div');
        qualityGroup.className = 'export-quality-group';

        const qualityLabel = document.createElement('div');
        qualityLabel.className = 'export-label';
        qualityLabel.textContent = 'Qualità:';
        qualityGroup.appendChild(qualityLabel);

        const qualitySlider = document.createElement('input');
        qualitySlider.id = 'export-quality';
        qualitySlider.type = 'range';
        qualitySlider.min = '1';
        qualitySlider.max = '100';
        qualitySlider.value = '85';
        qualitySlider.className = 'export-slider';

        const qualityValue = document.createElement('span');
        qualityValue.id = 'export-quality-value';
        qualityValue.className = 'export-quality-value';
        qualityValue.textContent = '85';

        qualitySlider.addEventListener('input', (e) => {
            qualityValue.textContent = e.target.value;
        });

        qualityGroup.appendChild(qualitySlider);
        qualityGroup.appendChild(qualityValue);
        container.appendChild(qualityGroup);

        // Export button
        const exportButton = document.createElement('button');
        exportButton.className = 'export-button';
        exportButton.textContent = 'Esporta immagine';
        
        exportButton.addEventListener('click', () => {
            this.exportImage();
        });

        container.appendChild(exportButton);
    },

    /**
     * Esporta l'immagine corrente
     */
    async exportImage() {
        if (!canvasRenderer.currentImage || !canvasRenderer.imageLoaded) {
            alert('Nessuna immagine caricata');
            return;
        }

        try {
            // Ottieni formato e qualità selezionati
            const formatSelect = document.getElementById('export-format');
            const qualitySlider = document.getElementById('export-quality');
            
            const format = formatSelect ? formatSelect.value : 'jpeg';
            const quality = qualitySlider ? parseInt(qualitySlider.value, 10) : 85;

            // Mostra dialogo per salvare
            const outputPath = await this.showSaveDialog(format);
            
            if (!outputPath) {
                return; // Utente annullato
            }

            // Esegui export appropriato
            switch (format) {
                case 'jpeg':
                    await exportAPI.exportJPEG(canvasRenderer.currentImage.src, outputPath, quality);
                    break;
                case 'webp':
                    await exportAPI.exportWebP(canvasRenderer.currentImage.src, outputPath, quality);
                    break;
                case 'png':
                    await exportAPI.exportPNG(canvasRenderer.currentImage.src, outputPath);
                    break;
            }

            alert('Immagine esportata con successo!');

        } catch (error) {
            console.error('Errore export:', error);
            alert('Errore durante export: ' + error.message);
        }
    },

    /**
     * Mostra dialogo per salvare file
     */
    async showSaveDialog(format) {
        try {
            // In futuro: usare systemAPI.saveFileDialog quando implementato
            // Per ora: usa prompt semplice
            const defaultFileName = `immagine_export.${format}`;
            const outputPath = prompt('Inserisci percorso di export:', defaultFileName);
            
            return outputPath;
        } catch (error) {
            console.error('Errore dialogo:', error);
            return null;
        }
    },

    /**
     * Crea un controllo slider
     */
    createSliderControl(config) {
        const group = document.createElement('div');
        group.className = 'adjustment-control';

        // Header con label e valore
        const header = document.createElement('div');
        header.className = 'adjustment-header';

        const label = document.createElement('label');
        label.className = 'adjustment-label';
        label.setAttribute('for', config.id);
        label.textContent = config.label;

        const valueDisplay = document.createElement('span');
        valueDisplay.className = 'adjustment-value';
        valueDisplay.textContent = config.value;
        valueDisplay.setAttribute('data-adjustment', config.id);

        header.appendChild(label);
        header.appendChild(valueDisplay);
        group.appendChild(header);

        // Slider input
        const slider = document.createElement('input');
        slider.type = 'range';
        slider.id = config.id;
        slider.className = 'adjustment-slider';
        slider.min = config.min;
        slider.max = config.max;
        slider.value = config.value;
        slider.setAttribute('data-adjustment', config.id);

        // Event listener per input (live preview)
        slider.addEventListener('input', (e) => {
            const value = parseInt(e.target.value, 10);
            this.updateAdjustment(config.id, value);
        });

        group.appendChild(slider);

        return group;
    },

    /**
     * Crea pulsante di reset
     */
    createResetButton() {
        const button = document.createElement('button');
        button.className = 'adjustment-reset-btn';
        button.textContent = 'Reset regolazioni';
        
        button.addEventListener('click', () => {
            this.resetAllAdjustments();
        });

        return button;
    },

    /**
     * Aggiorna una regolazione
     */
    updateAdjustment(id, value) {
        this.adjustments[id] = value;

        // Aggiorna display valore
        const valueDisplay = document.querySelector(`.adjustment-value[data-adjustment="${id}"]`);
        if (valueDisplay) {
            valueDisplay.textContent = value;
        }

        // Applica le regolazioni all'immagine
        this.applyAdjustments();

        // Aggiorna istogramma live
        histogramManager.updateLive(this.adjustments);
    },

    /**
     * Applica tutte le regolazioni all'immagine
     */
    async applyAdjustments() {
        try {
            if (!canvasRenderer.currentImage || !canvasRenderer.imageLoaded) {
                console.warn('Nessuna immagine caricata per applicare regolazioni');
                return;
            }

            const imagePath = canvasRenderer.currentImage.src;
            
            // Prepara i parametri di sviluppo
            const developParams = {
                temperature: this.adjustments.temperature,
                tint: this.adjustments.tint,
                exposure: this.adjustments.exposure,
                contrast: this.adjustments.contrast,
                highlights: this.adjustments.highlights,
                shadows: this.adjustments.shadows,
                whites: this.adjustments.whites || 0,
                blacks: this.adjustments.blacks || 0,
                clarity: this.adjustments.clarity,
                vibrance: this.adjustments.vibrance,
                saturation: this.adjustments.saturation,
                brightness: this.adjustments.brightness
            };

            // Chiama il backend Rust per applicare la pipeline completa
            const resultImage = await imagePipelineAPI.applyDevelopPipeline(imagePath, developParams);
            
            if (resultImage) {
                // Aggiorna l'immagine nel canvas renderer
                const img = new Image();
                img.src = resultImage; // resultImage è già data: URL base64
                
                await new Promise((resolve, reject) => {
                    img.onload = resolve;
                    img.onerror = reject;
                });
                
                canvasRenderer.currentImage = img;
                canvasRenderer.render();
                
                // Salva nella history dopo applicazione riuscita
                await historyManager.addEntry(developParams, 'Modifica regolazioni');
                
                // Aggiorna istogramma
                histogramManager.updateLive(this.adjustments);
            }
        } catch (error) {
            console.error('Errore applicazione regolazioni:', error);
            alert('Errore durante applicazione delle regolazioni: ' + error.message);
        }
    },

    /**
     * Aggiorna gli slider UI per riflettere i valori interni correnti
     */
    updateUI() {
        for (const id of Object.keys(this.adjustments)) {
            const slider = document.getElementById(id);
            const valueDisplay = document.querySelector(`.adjustment-value[data-adjustment="${id}"]`);

            if (slider) {
                slider.value = this.adjustments[id];
            }
            if (valueDisplay) {
                valueDisplay.textContent = this.adjustments[id];
            }
        }
    },

    /**
     * Reset di tutte le regolazioni
     */
    resetAllAdjustments() {
        // Reset valori
        this.adjustments = { ...this.defaultAdjustments };

        // Reset UI
        this.updateUI();

        // Applica reset
        this.applyAdjustments();
    },

    /**
     * Imposta le regolazioni da un oggetto
     */
    setAdjustments(adjustments) {
        for (const id of Object.keys(adjustments)) {
            if (this.adjustments.hasOwnProperty(id)) {
                this.adjustments[id] = adjustments[id];
            }
        }

        this.updateUI();
        this.applyAdjustments();
    }
};
