/**
 * canvas.js
 * Canvas Renderer e Zoom Engine stile Lightroom
 */

import { catalogAPI } from '../tauriBridge.js';
import { histogramManager } from './histogram.js';

export const canvasRenderer = {
    canvas: null,
    ctx: null,
    currentImage: null,
    imageLoaded: false,

    /**
     * Inizializza il canvas
     */
    init() {
        this.canvas = document.getElementById('main-canvas');
        if (!this.canvas) return;

        this.ctx = this.canvas.getContext('2d');
        
        // Imposta dimensioni iniziali
        this.resize();
        
        // Inizializza lo zoom engine
        zoomEngine.init(this.canvas);
        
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

        // Ridisegna l'immagine se caricata
        if (this.currentImage && this.imageLoaded) {
            this.render();
        }
    },

    /**
     * Carica un'immagine dal percorso
     */
    async loadImage(imagePath) {
        try {
            // Carica i dati immagine dal backend
            const imageData = await catalogAPI.loadImage(imagePath);
            
            // Carica l'immagine sul canvas usando data URL o asset URL
            const img = new Image();
            
            // In futuro: usare generateImagePreview per ottenere una preview ottimizzata
            // Per ora: caricamento diretto
            img.src = imagePath;
            
            await new Promise((resolve, reject) => {
                img.onload = resolve;
                img.onerror = reject;
            });

            this.currentImage = img;
            this.imageLoaded = true;
            
            // Imposta l'immagine nello zoom engine
            zoomEngine.setImage(img);
            
            // Fit to screen
            zoomEngine.fitToScreen();

            // Calcola istogramma
            histogramManager.calculateFromCanvas(this.canvas);

        } catch (error) {
            console.error('Errore caricamento immagine:', error);
            this.showPlaceholder('Errore caricamento');
        }
    },

    /**
     * Calcola i bounds dell'immagine nel canvas (per crop overlay)
     */
    getImageBounds() {
        if (!this.currentImage || !this.imageLoaded) {
            return { x: 0, y: 0, width: 0, height: 0 };
        }

        const canvasRect = this.canvas.getBoundingClientRect();
        const imgAspect = this.currentImage.naturalWidth / this.currentImage.naturalHeight;
        const canvasAspect = canvasRect.width / canvasRect.height;

        let renderWidth, renderHeight;

        if (imgAspect > canvasAspect) {
            // Immagine più larga del canvas
            renderWidth = canvasRect.width;
            renderHeight = renderWidth / imgAspect;
        } else {
            // Immagine più alta del canvas
            renderHeight = canvasRect.height;
            renderWidth = renderHeight * imgAspect;
        }

        // Centra l'immagine nel canvas
        const x = (canvasRect.width - renderWidth) / 2;
        const y = (canvasRect.height - renderHeight) / 2;

        return { x, y, width: renderWidth, height: renderHeight };
    },

    /**
     * Renderizza l'immagine sul canvas
     */
    render() {
        if (!this.ctx || !this.currentImage || !this.imageLoaded) {
            this.showPlaceholder('Nessuna immagine');
            return;
        }

        // Usa lo zoom engine per renderizzare
        zoomEngine.render();
    },

    /**
     * Mostra un placeholder quando nessuna immagine è caricata
     */
    showPlaceholder(text) {
        if (!this.ctx) return;

        this.ctx.fillStyle = '#1a1a1a';
        this.ctx.fillRect(0, 0, this.canvas.width, this.canvas.height);

        this.ctx.fillStyle = '#606060';
        this.ctx.font = '14px sans-serif';
        this.ctx.textAlign = 'center';
        this.ctx.textBaseline = 'middle';
        
        const centerX = this.canvas.width / 2;
        const centerY = this.canvas.height / 2;
        
        this.ctx.fillText(text || 'Nessuna immagine selezionata', centerX, centerY);
    },

    /**
     * Pulisci il canvas
     */
    clear() {
        if (!this.ctx) return;

        this.ctx.fillStyle = '#1a1a1a';
        this.ctx.fillRect(0, 0, this.canvas.width, this.canvas.height);
        this.currentImage = null;
        this.imageLoaded = false;
        zoomEngine.setImage(null);
        histogramManager.clear();
    },

    /**
     * Fit image to screen
     */
    fitToScreen() {
        zoomEngine.fitToScreen();
    },

    /**
     * 100% zoom
     */
    setZoom100() {
        zoomEngine.setZoom100();
    }
};

export const zoomEngine = {
    canvas: null,
    ctx: null,
    image: null,
    
    // Stato zoom e pan
    zoomLevel: 1.0,
    minZoom: 0.1,
    maxZoom: 10.0,
    panOffset: { x: 0, y: 0 },
    
    // Gestione drag
    isDragging: false,
    dragStart: { x: 0, y: 0 },
    panStart: { x: 0, y: 0 },
    
    // Opzioni
    zoomStep: 0.1,
    smoothFactor: 0.1,
    
    // Event listeners
    eventListeners: [],

    /**
     * Inizializza lo zoom engine
     */
    init(canvasElement) {
        if (!canvasElement) return;
        
        this.canvas = canvasElement;
        this.ctx = canvasElement.getContext('2d');
        
        this.setupEventListeners();
    },

    /**
     * Configura gli event listeners per zoom e pan
     */
    setupEventListeners() {
        // Wheel per zoom
        const wheelHandler = (e) => this.handleWheel(e);
        this.canvas.addEventListener('wheel', wheelHandler, { passive: false });
        this.eventListeners.push({ element: this.canvas, event: 'wheel', handler: wheelHandler });

        // Mouse down per inizio drag
        const mouseDownHandler = (e) => this.handleMouseDown(e);
        this.canvas.addEventListener('mousedown', mouseDownHandler);
        this.eventListeners.push({ element: this.canvas, event: 'mousedown', handler: mouseDownHandler });

        // Mouse move per pan
        const mouseMoveHandler = (e) => this.handleMouseMove(e);
        this.canvas.addEventListener('mousemove', mouseMoveHandler);
        this.eventListeners.push({ element: this.canvas, event: 'mousemove', handler: mouseMoveHandler });

        // Mouse up per fine drag
        const mouseUpHandler = () => this.handleMouseUp();
        this.canvas.addEventListener('mouseup', mouseUpHandler);
        this.eventListeners.push({ element: this.canvas, event: 'mouseup', handler: mouseUpHandler });

        // Mouse leave per fine drag
        const mouseLeaveHandler = () => this.handleMouseUp();
        this.canvas.addEventListener('mouseleave', mouseLeaveHandler);
        this.eventListeners.push({ element: this.canvas, event: 'mouseleave', handler: mouseLeaveHandler });

        // Touch support per dispositivi mobile
        this.setupTouchListeners();
    },

    /**
     * Configura i listener touch
     */
    setupTouchListeners() {
        // Touch start
        const touchStartHandler = (e) => this.handleTouchStart(e);
        this.canvas.addEventListener('touchstart', touchStartHandler, { passive: false });
        this.eventListeners.push({ element: this.canvas, event: 'touchstart', handler: touchStartHandler });

        // Touch move
        const touchMoveHandler = (e) => this.handleTouchMove(e);
        this.canvas.addEventListener('touchmove', touchMoveHandler, { passive: false });
        this.eventListeners.push({ element: this.canvas, event: 'touchmove', handler: touchMoveHandler });

        // Touch end
        const touchEndHandler = () => this.handleTouchEnd();
        this.canvas.addEventListener('touchend', touchEndHandler);
        this.eventListeners.push({ element: this.canvas, event: 'touchend', handler: touchEndHandler });
    },

    /**
     * Gestisce wheel per zoom
     */
    handleWheel(e) {
        e.preventDefault();
        
        const delta = e.deltaY > 0 ? -this.zoomStep : this.zoomStep;
        this.zoom(delta, e.clientX, e.clientY);
    },

    /**
     * Gestisce mouse down per inizio drag
     */
    handleMouseDown(e) {
        this.isDragging = true;
        this.dragStart = { x: e.clientX, y: e.clientY };
        this.panStart = { ...this.panOffset };
        
        this.canvas.style.cursor = 'grabbing';
    },

    /**
     * Gestisce mouse move per pan
     */
    handleMouseMove(e) {
        if (!this.isDragging) return;

        const dx = e.clientX - this.dragStart.x;
        const dy = e.clientY - this.dragStart.y;

        this.panOffset.x = this.panStart.x + dx;
        this.panOffset.y = this.panStart.y + dy;

        this.render();
    },

    /**
     * Gestisce mouse up per fine drag
     */
    handleMouseUp() {
        this.isDragging = false;
        this.canvas.style.cursor = 'default';
    },

    /**
     * Gestisce touch start
     */
    handleTouchStart(e) {
        e.preventDefault();
        
        if (e.touches.length === 1) {
            // Single touch - drag per pan
            this.isDragging = true;
            const touch = e.touches[0];
            this.dragStart = { x: touch.clientX, y: touch.clientY };
            this.panStart = { ...this.panOffset };
        } else if (e.touches.length === 2) {
            // Pinch zoom
            this.isDragging = false;
            this.initialPinchDistance = this.getPinchDistance(e.touches);
            this.initialZoomLevel = this.zoomLevel;
        }
    },

    /**
     * Gestisce touch move
     */
    handleTouchMove(e) {
        e.preventDefault();
        
        if (e.touches.length === 1 && this.isDragging) {
            // Pan con single touch
            const touch = e.touches[0];
            const dx = touch.clientX - this.dragStart.x;
            const dy = touch.clientY - this.dragStart.y;

            this.panOffset.x = this.panStart.x + dx;
            this.panOffset.y = this.panStart.y + dy;

            this.render();
        } else if (e.touches.length === 2) {
            // Pinch zoom
            const currentDistance = this.getPinchDistance(e.touches);
            const scale = currentDistance / this.initialPinchDistance;
            
            this.zoomLevel = this.initialZoomLevel * scale;
            this.zoomLevel = Math.max(this.minZoom, Math.min(this.maxZoom, this.zoomLevel));
            
            this.render();
        }
    },

    /**
     * Gestisce touch end
     */
    handleTouchEnd() {
        this.isDragging = false;
    },

    /**
     * Calcola la distanza pinch
     */
    getPinchDistance(touches) {
        const dx = touches[0].clientX - touches[1].clientX;
        const dy = touches[0].clientY - touches[1].clientY;
        return Math.sqrt(dx * dx + dy * dy);
    },

    /**
     * Imposta l'immagine da visualizzare
     */
    setImage(imgElement) {
        this.image = imgElement;
        this.reset();
    },

    /**
     * Applica lo zoom
     */
    zoom(delta, centerX, centerY) {
        const newZoom = this.zoomLevel + delta;
        this.zoomLevel = Math.max(this.minZoom, Math.min(this.maxZoom, newZoom));
        
        // Se è stato fornito un punto centrale, adatta il pan
        if (centerX !== undefined && centerY !== undefined) {
            this.adjustPanForZoom(delta, centerX, centerY);
        }
        
        this.render();
    },

    /**
     * Adatta il pan per lo zoom
     */
    adjustPanForZoom(delta, centerX, centerY) {
        const rect = this.canvas.getBoundingClientRect();
        const relativeX = centerX - rect.left;
        const relativeY = centerY - rect.top;
        
        // Calcola la posizione zoom relativa
        const zoomRatio = delta / this.zoomLevel;
        
        this.panOffset.x -= relativeX * zoomRatio;
        this.panOffset.y -= relativeY * zoomRatio;
    },

    /**
     * Reset zoom e pan
     */
    reset() {
        this.zoomLevel = 1.0;
        this.panOffset = { x: 0, y: 0 };
        
        if (this.image) {
            this.render();
        }
    },

    /**
     * Fit image to screen
     */
    fitToScreen() {
        if (!this.image) return;

        const rect = this.canvas.getBoundingClientRect();
        const scaleX = rect.width / this.image.width;
        const scaleY = rect.height / this.image.height;
        
        this.zoomLevel = Math.min(scaleX, scaleY) * 0.9;
        this.panOffset = { x: 0, y: 0 };
        
        this.render();
    },

    /**
     * 100% zoom
     */
    setZoom100() {
        this.zoomLevel = 1.0;
        this.panOffset = { x: 0, y: 0 };
        
        if (this.image) {
            this.render();
        }
    },

    /**
     * Renderizza l'immagine con zoom e pan
     */
    render() {
        if (!this.ctx || !this.image) return;

        // Pulisci il canvas
        this.ctx.fillStyle = '#1a1a1a';
        this.ctx.fillRect(0, 0, this.canvas.width, this.canvas.height);

        // Calcola le dimensioni visualizzate
        const displayWidth = this.image.width * this.zoomLevel;
        const displayHeight = this.image.height * this.zoomLevel;

        // Calcola la posizione centrata con pan
        const x = (this.canvas.width - displayWidth) / 2 + this.panOffset.x;
        const y = (this.canvas.height - displayHeight) / 2 + this.panOffset.y;

        // Disegna l'immagine
        this.ctx.drawImage(this.image, x, y, displayWidth, displayHeight);

        // Aggiorna display livello zoom
        this.updateZoomDisplay();
    },

    /**
     * Aggiorna il display del livello zoom
     */
    updateZoomDisplay() {
        const zoomDisplay = document.getElementById('zoom-level-display');
        if (zoomDisplay) {
            const percentage = Math.round(this.zoomLevel * 100);
            zoomDisplay.textContent = percentage + '%';
        }
    },

    /**
     * Rimuovi tutti gli event listeners
     */
    destroy() {
        for (const { element, event, handler } of this.eventListeners) {
            element.removeEventListener(event, handler);
        }
        this.eventListeners = [];
    }
};
