/**
 * editTools.js
 * Gestione strumenti editing (crop, rotazione, white balance)
 */

import { canvasRenderer } from './canvas.js';
import { adjustmentsManager } from './adjustments.js';
import { imagePipelineAPI } from '../tauriBridge.js';

export const editToolsManager = {
    currentTool: null, // 'crop', 'straighten', 'white-balance'
    cropArea: { x: 0, y: 0, width: 0, height: 0 },
    cropActive: false,
    whiteBalanceActive: false,
    straightenAngle: 0,

    init() {
        // Setup event listeners per gli strumenti
        this.setupCropTool();
        this.setupRotationTools();
        this.setupWhiteBalanceTool();
    },

    setupCropTool() {
        const cropBtn = document.getElementById('crop-btn');
        const applyCropBtn = document.getElementById('apply-crop-btn');
        const cancelCropBtn = document.getElementById('cancel-crop-btn');

        if (cropBtn) {
            cropBtn.addEventListener('click', () => {
                this.toggleCropTool();
            });
        }

        if (applyCropBtn) {
            applyCropBtn.addEventListener('click', () => {
                this.applyCrop();
            });
        }

        if (cancelCropBtn) {
            cancelCropBtn.addEventListener('click', () => {
                this.cancelCrop();
            });
        }

        // Setup drag per crop area
        this.setupCropDrag();
    },

    toggleCropTool() {
        const cropOverlay = document.getElementById('crop-overlay');
        const applyCropBtn = document.getElementById('apply-crop-btn');
        const cancelCropBtn = document.getElementById('cancel-crop-btn');

        if (this.currentTool === 'crop') {
            // Disattiva crop
            this.currentTool = null;
            cropOverlay.style.display = 'none';
            cropOverlay.classList.remove('active');
            applyCropBtn.style.display = 'none';
            cancelCropBtn.style.display = 'none';
            this.cropActive = false;
        } else {
            // Attiva crop
            this.currentTool = 'crop';
            cropOverlay.style.display = 'block';
            cropOverlay.classList.add('active');
            applyCropBtn.style.display = 'block';
            cancelCropBtn.style.display = 'block';
            this.cropActive = true;

            // Inizializza crop area al 80% dell'immagine
            this.initializeDefaultCropArea();
        }

        this.updateToolbarButtons();
    },

    initializeDefaultCropArea() {
        if (!canvasRenderer.currentImage) return;

        const imgRect = canvasRenderer.getImageBounds();

        // Crop area default 80% centrale
        this.cropArea = {
            x: imgRect.x + imgRect.width * 0.1,
            y: imgRect.y + imgRect.height * 0.1,
            width: imgRect.width * 0.8,
            height: imgRect.height * 0.8
        };

        this.updateCropOverlay();
    },

    updateCropOverlay() {
        const cropOverlay = document.getElementById('crop-overlay');
        if (!cropOverlay) return;

        cropOverlay.style.left = this.cropArea.x + 'px';
        cropOverlay.style.top = this.cropArea.y + 'px';
        cropOverlay.style.width = this.cropArea.width + 'px';
        cropOverlay.style.height = this.cropArea.height + 'px';
    },

    setupCropDrag() {
        const cropOverlay = document.getElementById('crop-overlay');
        if (!cropOverlay) return;

        let isDragging = false;
        let isResizing = false;
        let dragStart = { x: 0, y: 0 };
        let currentHandle = null;

        // Mouse down su handles
        const handles = cropOverlay.querySelectorAll('.crop-handle');
        handles.forEach(handle => {
            handle.addEventListener('mousedown', (e) => {
                e.stopPropagation();
                isResizing = true;
                currentHandle = handle.classList[1]; // n, s, e, w, ne, nw, se, sw
                dragStart = { x: e.clientX, y: e.clientY };
            });
        });

        // Mouse down su overlay per spostamento
        cropOverlay.addEventListener('mousedown', (e) => {
            if (isResizing) return;
            if (e.target.classList.contains('crop-handle')) return;

            isDragging = true;
            dragStart = { x: e.clientX, y: e.clientY };
        });

        // Mouse move
        document.addEventListener('mousemove', (e) => {
            if (!isDragging && !isResizing) return;

            const dx = e.clientX - dragStart.x;
            const dy = e.clientY - dragStart.y;

            if (isDragging) {
                this.cropArea.x += dx;
                this.cropArea.y += dy;
                this.updateCropOverlay();
            } else if (isResizing) {
                this.resizeCropArea(currentHandle, dx, dy);
                this.updateCropOverlay();
            }

            dragStart = { x: e.clientX, y: e.clientY };
        });

        // Mouse up
        document.addEventListener('mouseup', () => {
            isDragging = false;
            isResizing = false;
            currentHandle = null;
        });
    },

    resizeCropArea(handle, dx, dy) {
        const minSize = 20;

        switch (handle) {
            case 'n':
                this.cropArea.y += dy;
                this.cropArea.height -= dy;
                break;
            case 's':
                this.cropArea.height += dy;
                break;
            case 'e':
                this.cropArea.width += dx;
                break;
            case 'w':
                this.cropArea.x += dx;
                this.cropArea.width -= dx;
                break;
            case 'ne':
                this.cropArea.y += dy;
                this.cropArea.height -= dy;
                this.cropArea.width += dx;
                break;
            case 'nw':
                this.cropArea.x += dx;
                this.cropArea.y += dy;
                this.cropArea.width -= dx;
                this.cropArea.height -= dy;
                break;
            case 'se':
                this.cropArea.width += dx;
                this.cropArea.height += dy;
                break;
            case 'sw':
                this.cropArea.x += dx;
                this.cropArea.width -= dx;
                this.cropArea.height += dy;
                break;
        }

        // Clamp dimensioni minime
        if (this.cropArea.width < minSize) this.cropArea.width = minSize;
        if (this.cropArea.height < minSize) this.cropArea.height = minSize;
    },

    async applyCrop() {
        if (!canvasRenderer.currentImage || !this.cropActive) return;

        try {
            // Calcola coordinate crop relative all'immagine
            const imgBounds = canvasRenderer.getImageBounds();
            const scaleFactorX = canvasRenderer.currentImage.naturalWidth / imgBounds.width;
            const scaleFactorY = canvasRenderer.currentImage.naturalHeight / imgBounds.height;

            const cropParams = {
                x: (this.cropArea.x - imgBounds.x) * scaleFactorX,
                y: (this.cropArea.y - imgBounds.y) * scaleFactorY,
                width: this.cropArea.width * scaleFactorX,
                height: this.cropArea.height * scaleFactorY
            };

            // Chiama backend per crop
            const result = await imagePipelineAPI.applyCrop(canvasRenderer.currentImage.src, cropParams);
            
            if (result) {
                const img = new Image();
                img.src = result;
                
                await new Promise((resolve, reject) => {
                    img.onload = resolve;
                    img.onerror = reject;
                });
                
                canvasRenderer.currentImage = img;
                canvasRenderer.render();
            }

            this.cancelCrop();
        } catch (error) {
            console.error('Errore durante crop:', error);
            alert('Errore durante crop: ' + error.message);
        }
    },

    cancelCrop() {
        this.cropActive = false;
        this.currentTool = null;

        const cropOverlay = document.getElementById('crop-overlay');
        const applyCropBtn = document.getElementById('apply-crop-btn');
        const cancelCropBtn = document.getElementById('cancel-crop-btn');

        if (cropOverlay) {
            cropOverlay.style.display = 'none';
            cropOverlay.classList.remove('active');
        }
        if (applyCropBtn) {
            applyCropBtn.style.display = 'none';
        }
        if (cancelCropBtn) {
            cancelCropBtn.style.display = 'none';
        }

        this.updateToolbarButtons();
    },

    setupRotationTools() {
        const rotateLeftBtn = document.getElementById('rotate-left-btn');
        const rotateRightBtn = document.getElementById('rotate-right-btn');
        const straightenBtn = document.getElementById('straighten-btn');

        if (rotateLeftBtn) {
            rotateLeftBtn.addEventListener('click', () => this.rotateImage(-90));
        }

        if (rotateRightBtn) {
            rotateRightBtn.addEventListener('click', () => this.rotateImage(90));
        }

        if (straightenBtn) {
            straightenBtn.addEventListener('click', () => this.toggleStraightenTool());
        }
    },

    async rotateImage(degrees) {
        if (!canvasRenderer.currentImage) return;

        try {
            const result = await imagePipelineAPI.applyRotation(canvasRenderer.currentImage.src, degrees);
            
            if (result) {
                const img = new Image();
                img.src = result;
                
                await new Promise((resolve, reject) => {
                    img.onload = resolve;
                    img.onerror = reject;
                });
                
                canvasRenderer.currentImage = img;
                canvasRenderer.render();
            }
        } catch (error) {
            console.error('Errore durante rotazione:', error);
            alert('Errore durante rotazione: ' + error.message);
        }
    },

    toggleStraightenTool() {
        // Toggle raddrizzamento guidato
        console.log('Raddrizzamento guidato da implementare');
    },

    setupWhiteBalanceTool() {
        const whiteBalanceBtn = document.getElementById('white-balance-btn');
        if (whiteBalanceBtn) {
            whiteBalanceBtn.addEventListener('click', () => this.toggleWhiteBalanceTool());
        }
    },

    toggleWhiteBalanceTool() {
        const canvasContainer = document.getElementById('canvas-container');
        if (this.currentTool === 'white-balance') {
            this.currentTool = null;
            this.whiteBalanceActive = false;
            if (canvasContainer) canvasContainer.classList.remove('white-balance-cursor');
        } else {
            this.currentTool = 'white-balance';
            this.whiteBalanceActive = true;
            if (canvasContainer) canvasContainer.classList.add('white-balance-cursor');
            this.setupWhiteBalanceSampling();
        }

        this.updateToolbarButtons();
    },

    setupWhiteBalanceSampling() {
        const canvas = document.getElementById('main-canvas');
        if (!canvas) return;

        const clickHandler = (e) => {
            if (!this.whiteBalanceActive) {
                canvas.removeEventListener('click', clickHandler);
                return;
            }

            const rect = canvas.getBoundingClientRect();
            const x = e.clientX - rect.left;
            const y = e.clientY - rect.top;

            // Campiona colore dal canvas
            const ctx = canvas.getContext('2d');
            const pixelData = ctx.getImageData(x, y, 1, 1).data;

            // Calcola temperatura/tinta dal campione
            this.calculateWhiteBalanceFromSample(pixelData);
            
            canvas.removeEventListener('click', clickHandler);
        };

        canvas.addEventListener('click', clickHandler);
    },

    calculateWhiteBalanceFromSample(pixelData) {
        const [r, g, b] = pixelData;

        // Calcolo approssimato temperatura da RGB
        // Algoritmo semplificato basato su rapporto R/B
        const rbRatio = r / Math.max(b, 1);
        
        if (rbRatio > 1.0) {
            // Più giallo/arancio -> aumenta temperatura
            adjustmentsManager.adjustments.temperature = Math.min(50000, 6500 * rbRatio * 1.2);
        } else {
            // Più blu -> riduci temperatura
            adjustmentsManager.adjustments.temperature = Math.max(2000, 6500 * rbRatio * 0.8);
        }

        // Calcolo tinta da rapporto G vs media RB
        const rbAvg = (r + b) / 2;
        const gRatio = g / Math.max(rbAvg, 1);
        
        if (gRatio > 1.0) {
            // Più verde -> tinta positiva
            adjustmentsManager.adjustments.tint = Math.min(150, (gRatio - 1.0) * 100);
        } else {
            // Più magenta -> tinta negativa
            adjustmentsManager.adjustments.tint = Math.max(-150, (gRatio - 1.0) * 100);
        }

        // Aggiorna UI
        adjustmentsManager.updateUI();
        
        // Applica cambiamenti
        adjustmentsManager.applyAdjustments();

        // Disattiva strumento dopo campionamento
        this.toggleWhiteBalanceTool();
    },

    updateToolbarButtons() {
        const buttons = document.querySelectorAll('.edit-tool-btn');
        buttons.forEach(btn => btn.classList.remove('active'));

        if (this.currentTool === 'crop') {
            document.getElementById('crop-btn')?.classList.add('active');
        } else if (this.currentTool === 'straighten') {
            document.getElementById('straighten-btn')?.classList.add('active');
        } else if (this.currentTool === 'white-balance') {
            document.getElementById('white-balance-btn')?.classList.add('active');
        }
    }
};
