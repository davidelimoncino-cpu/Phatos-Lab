/**
 * histogram.js
 * Gestore dell'istogramma live
 */

import { canvasRenderer } from './canvas.js';

export const histogramManager = {
    canvas: null,
    ctx: null,
    histogramData: null,
    
    // Colore canali
    colors: {
        red: '#ff6b6b',
        green: '#51cf66',
        blue: '#339af0'
    },

    /**
     * Inizializza l'istogramma
     */
    init() {
        this.canvas = document.getElementById('histogram');
        if (!this.canvas) return;

        this.ctx = this.canvas.getContext('2d');
        
        // Imposta dimensioni iniziali
        this.resize();
        
        // Listener per resize
        window.addEventListener('resize', () => this.resize());
    },

    /**
     * Ridimensiona il canvas
     */
    resize() {
        if (!this.canvas || !this.canvas.parentElement) return;

        const container = this.canvas.parentElement;
        const rect = container.getBoundingClientRect();

        this.canvas.width = rect.width;
        this.canvas.height = rect.height;

        // Ridisegna se ci sono dati
        if (this.histogramData) {
            this.render();
        } else {
            this.renderEmpty();
        }
    },

    /**
     * Calcola l'istogramma dai dati immagine
     */
    calculateFromImageData(imageData) {
        const data = imageData.data;
        const histogram = {
            red: new Array(256).fill(0),
            green: new Array(256).fill(0),
            blue: new Array(256).fill(0),
            luminance: new Array(256).fill(0)
        };

        // Itera sui pixel
        for (let i = 0; i < data.length; i += 4) {
            const r = data[i];
            const g = data[i + 1];
            const b = data[i + 2];
            
            histogram.red[r]++;
            histogram.green[g]++;
            histogram.blue[b]++;
            
            // Calcolo luminance (formula standard)
            const luminance = Math.round(0.299 * r + 0.587 * g + 0.114 * b);
            histogram.luminance[luminance]++;
        }

        this.histogramData = histogram;
        this.render();
    },

    /**
     * Calcola istogramma da elemento canvas
     */
    calculateFromCanvas(canvas) {
        if (!canvas) return;

        const ctx = canvas.getContext('2d');
        const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height);
        
        this.calculateFromImageData(imageData);
    },

    /**
     * Renderizza l'istogramma
     */
    render() {
        if (!this.ctx || !this.histogramData) {
            this.renderEmpty();
            return;
        }

        // Pulisci canvas
        this.ctx.fillStyle = '#1a1a1a';
        this.ctx.fillRect(0, 0, this.canvas.width, this.canvas.height);

        // Trova il valore massimo per normalizzazione
        const maxRed = Math.max(...this.histogramData.red);
        const maxGreen = Math.max(...this.histogramData.green);
        const maxBlue = Math.max(...this.histogramData.blue);
        const maxLuminance = Math.max(...this.histogramData.luminance);
        const maxValue = Math.max(maxRed, maxGreen, maxBlue, maxLuminance);

        // Parametri rendering
        const padding = 2;
        const width = this.canvas.width - padding * 2;
        const height = this.canvas.height - padding * 2;
        const barWidth = width / 256;

        // Renderizza luminance (sfondo grigio)
        this.renderChannel(this.histogramData.luminance, maxValue, '#888888', barWidth, height, padding, 0.3);

        // Renderizza canali RGB sovrapposti
        this.renderChannel(this.histogramData.blue, maxValue, this.colors.blue, barWidth, height, padding, 0.5);
        this.renderChannel(this.histogramData.green, maxValue, this.colors.green, barWidth, height, padding, 0.5);
        this.renderChannel(this.histogramData.red, maxValue, this.colors.red, barWidth, height, padding, 0.5);
    },

    /**
     * Renderizza un canale dell'istogramma
     */
    renderChannel(channelData, maxValue, color, barWidth, height, padding, alpha = 1.0) {
        this.ctx.fillStyle = color;
        this.ctx.globalAlpha = alpha;

        for (let i = 0; i < 256; i++) {
            const barHeight = (channelData[i] / maxValue) * height;
            const x = padding + i * barWidth;
            const y = padding + height - barHeight;

            this.ctx.fillRect(x, y, barWidth, barHeight);
        }

        this.ctx.globalAlpha = 1.0;
    },

    /**
     * Renderizza istogramma vuoto
     */
    renderEmpty() {
        if (!this.ctx) return;

        this.ctx.fillStyle = '#1a1a1a';
        this.ctx.fillRect(0, 0, this.canvas.width, this.canvas.height);

        this.ctx.fillStyle = '#606060';
        this.ctx.font = '12px sans-serif';
        this.ctx.textAlign = 'center';
        this.ctx.textBaseline = 'middle';
        
        const centerX = this.canvas.width / 2;
        const centerY = this.canvas.height / 2;
        
        this.ctx.fillText('Nessuna immagine', centerX, centerY);
    },

    /**
     * Pulisci istogramma
     */
    clear() {
        this.histogramData = null;
        this.renderEmpty();
    },

    /**
     * Aggiorna istogramma live dalle regolazioni
     */
    updateLive(adjustments) {
        // In futuro: applicare regolazioni temporanee e ricalcolare istogramma
        // Per ora: ricalcola dall'immagine corrente del canvas
        if (canvasRenderer.canvas && canvasRenderer.imageLoaded) {
            this.calculateFromCanvas(canvasRenderer.canvas);
        }
    }
};
