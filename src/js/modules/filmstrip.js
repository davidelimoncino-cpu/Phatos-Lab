/**
 * filmstrip.js
 * Gestore del Filmstrip con Virtual Scroll
 */

import { catalogGridManager } from './catalog.js';

export const filmstripManager = {
    container: null,
    images: [],
    visibleImages: [],
    selectedImageId: null,
    
    // Virtual scroll parameters
    itemWidth: 100,
    itemGap: 8,
    scrollPosition: 0,
    bufferSize: 5,
    
    // Cache thumbnails
    thumbnailCache: new Map(),
    
    // Event listeners
    eventListeners: [],

    /**
     * Inizializza il filmstrip
     */
    init() {
        this.container = document.getElementById('filmstrip');
        if (!this.container) return;

        this.setupEventListeners();
        this.renderEmpty();
    },

    /**
     * Configura gli event listeners
     */
    setupEventListeners() {
        // Scroll event per virtual scroll
        const scrollHandler = () => this.handleScroll();
        this.container.addEventListener('scroll', scrollHandler);
        this.eventListeners.push({ element: this.container, event: 'scroll', handler: scrollHandler });
    },

    /**
     * Gestisce scroll per virtual scroll
     */
    handleScroll() {
        this.scrollPosition = this.container.scrollLeft;
        this.renderVisibleItems();
    },

    /**
     * Carica le immagini nel filmstrip
     */
    loadImages(images) {
        this.images = images || [];
        this.selectedImageId = null;
        
        if (this.images.length === 0) {
            this.renderEmpty();
            return;
        }

        this.scrollPosition = 0;
        this.container.scrollLeft = 0;
        this.renderVisibleItems();
    },

    /**
     * Calcola gli indici delle immagini visibili
     */
    getVisibleRange() {
        const containerWidth = this.container.clientWidth;
        const itemTotalWidth = this.itemWidth + this.itemGap;
        
        const startIndex = Math.floor(this.scrollPosition / itemTotalWidth);
        const endIndex = Math.ceil((this.scrollPosition + containerWidth) / itemTotalWidth);
        
        // Aggiungi buffer extra
        const bufferStart = Math.max(0, startIndex - this.bufferSize);
        const bufferEnd = Math.min(this.images.length, endIndex + this.bufferSize);
        
        return { start: bufferStart, end: bufferEnd };
    },

    /**
     * Renderizza le immagini visibili
     */
    renderVisibleItems() {
        if (!this.container) return;

        const range = this.getVisibleRange();
        const itemsToRender = [];

        for (let i = range.start; i < range.end; i++) {
            if (this.images[i]) {
                itemsToRender.push({
                    index: i,
                    image: this.images[i]
                });
            }
        }

        this.render(itemsToRender);
    },

    /**
     * Renderizza gli items nel filmstrip
     */
    render(items) {
        this.container.textContent = '';

        if (!items || items.length === 0) {
            this.renderEmpty();
            return;
        }

        const container = document.createElement('div');
        container.className = 'filmstrip-content';

        // Imposta larghezza totale
        const itemTotalWidth = this.itemWidth + this.itemGap;
        container.style.width = (this.images.length * itemTotalWidth) + 'px';
        container.style.display = 'flex';
        container.style.gap = this.itemGap + 'px';
        container.style.padding = this.itemGap + 'px';

        for (const item of items) {
            const thumbnail = this.createThumbnail(item);
            container.appendChild(thumbnail);
        }

        this.container.appendChild(container);
    },

    /**
     * Crea un elemento thumbnail
     */
    createThumbnail(item) {
        const wrapper = document.createElement('div');
        wrapper.className = 'filmstrip-item';
        wrapper.setAttribute('data-image-id', item.image.id);
        wrapper.style.width = this.itemWidth + 'px';
        wrapper.style.flexShrink = '0';

        // Contenitore thumbnail
        const thumbnailContainer = document.createElement('div');
        thumbnailContainer.className = 'filmstrip-thumbnail';
        thumbnailContainer.style.aspectRatio = '1';

        // Placeholder o thumbnail cached
        const cachedThumbnail = this.thumbnailCache.get(item.image.id);
        if (cachedThumbnail) {
            thumbnailContainer.style.backgroundImage = `url(${cachedThumbnail})`;
            thumbnailContainer.style.backgroundSize = 'cover';
            thumbnailContainer.style.backgroundPosition = 'center';
        } else {
            // Placeholder
            const placeholder = document.createElement('div');
            placeholder.className = 'thumbnail-placeholder';
            placeholder.textContent = 'IMG';
            thumbnailContainer.appendChild(placeholder);
            
            // Lazy load thumbnail in background
            this.loadThumbnail(item.image.id, item.image.path, thumbnailContainer);
        }

        wrapper.appendChild(thumbnailContainer);

        // Seleziona se selezionato
        if (this.selectedImageId === item.image.id) {
            wrapper.classList.add('selected');
        }

        // Event click per selezione
        wrapper.addEventListener('click', () => {
            this.selectImage(item.image.id);
        });

        return wrapper;
    },

    /**
     * Carica la thumbnail in background
     */
    async loadThumbnail(imageId, imagePath, container) {
        try {
            // In futuro: usare generateImagePreview per thumbnail ottimizzata
            // Per ora: usa l'immagine diretta
            const img = new Image();
            img.src = imagePath;
            
            await new Promise((resolve, reject) => {
                img.onload = resolve;
                img.onerror = reject;
            });

            // Crea canvas per generare thumbnail
            const canvas = document.createElement('canvas');
            canvas.width = 100;
            canvas.height = 100;
            const ctx = canvas.getContext('2d');

            // Disegna immagine ridimensionata
            const scale = Math.min(100 / img.width, 100 / img.height);
            const width = img.width * scale;
            const height = img.height * scale;
            const x = (100 - width) / 2;
            const y = (100 - height) / 2;

            ctx.drawImage(img, x, y, width, height);

            // Converti in data URL e salva in cache
            const dataUrl = canvas.toDataURL('image/jpeg', 0.7);
            this.thumbnailCache.set(imageId, dataUrl);

            // Applica come background
            const placeholder = container.querySelector('.thumbnail-placeholder');
            if (placeholder) {
                placeholder.remove();
            }
            container.style.backgroundImage = `url(${dataUrl})`;
            container.style.backgroundSize = 'cover';
            container.style.backgroundPosition = 'center';

        } catch (error) {
            console.error('Errore caricamento thumbnail:', error);
        }
    },

    /**
     * Seleziona un'immagine
     */
    selectImage(imageId) {
        this.selectedImageId = imageId;
        
        // Aggiorna selezione UI
        const items = this.container.querySelectorAll('.filmstrip-item');
        items.forEach(item => {
            const itemId = item.getAttribute('data-image-id');
            if (itemId == imageId) {
                item.classList.add('selected');
                // Scroll to item
                item.scrollIntoView({ behavior: 'smooth', block: 'nearest', inline: 'center' });
            } else {
                item.classList.remove('selected');
            }
        });

        // Sincronizza con catalog grid
        catalogGridManager.selectImage(imageId);
    },

    /**
     * Sincronizza selezione dal catalog
     */
    syncSelection(imageId) {
        this.selectedImageId = imageId;
        
        // Aggiorna UI
        const items = this.container.querySelectorAll('.filmstrip-item');
        items.forEach(item => {
            const itemId = item.getAttribute('data-image-id');
            if (itemId == imageId) {
                item.classList.add('selected');
                // Scroll to item
                item.scrollIntoView({ behavior: 'smooth', block: 'nearest', inline: 'center' });
            } else {
                item.classList.remove('selected');
            }
        });
    },

    /**
     * Renderizza filmstrip vuoto
     */
    renderEmpty() {
        this.container.textContent = '';
        
        const emptyMessage = document.createElement('div');
        emptyMessage.className = 'filmstrip-empty';
        emptyMessage.textContent = 'Nessuna immagine disponibile';
        this.container.appendChild(emptyMessage);
    },

    /**
     * Pulisci filmstrip
     */
    clear() {
        this.images = [];
        this.selectedImageId = null;
        this.thumbnailCache.clear();
        this.renderEmpty();
    },

    /**
     * Rimuovi event listeners
     */
    destroy() {
        for (const { element, event, handler } of this.eventListeners) {
            element.removeEventListener(event, handler);
        }
        this.eventListeners = [];
    }
};
