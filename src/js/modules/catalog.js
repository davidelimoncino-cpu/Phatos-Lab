/**
 * catalog.js
 * Gestore del Catalog Tree e Catalog Grid
 */

import { catalogAPI } from '../tauriBridge.js';
import { filmstripManager } from './filmstrip.js';
import { canvasRenderer } from './canvas.js';

export const catalogTreeManager = {
    folders: [],
    expandedFolders: new Set(),
    selectedFolderId: null,

    /**
     * Carica l'albero delle cartelle radice
     */
    async loadRootFolders() {
        try {
            const folders = await catalogAPI.getRootFolders();
            this.folders = folders || [];
            this.render();
        } catch (error) {
            console.error('Errore caricamento cartelle radice:', error);
        }
    },

    /**
     * Carica le sottocartelle
     */
    async loadSubfolders(parentId) {
        try {
            const subfolders = await catalogAPI.getSubfolders(parentId);
            
            // Aggiorna la struttura delle cartelle
            this.updateFolderChildren(parentId, subfolders);
            this.render();
        } catch (error) {
            console.error('Errore caricamento sottocartelle:', error);
        }
    },

    /**
     * Aggiorna i figli di una cartella
     */
    updateFolderChildren(parentId, children) {
        // Trova la cartella padre e aggiorna i figli
        const updateNode = (folders) => {
            for (const folder of folders) {
                if (folder.id === parentId) {
                    folder.children = children || [];
                    return true;
                }
                if (folder.children && updateNode(folder.children)) {
                    return true;
                }
            }
            return false;
        };
        updateNode(this.folders);
    },

    /**
     * Espande o collassa una cartella
     */
    async toggleFolder(folderId) {
        if (this.expandedFolders.has(folderId)) {
            this.expandedFolders.delete(folderId);
        } else {
            this.expandedFolders.add(folderId);
            // Carica le sottocartelle se non sono ancora caricate
            const folder = this.findFolder(folderId);
            if (folder && (!folder.children || folder.children.length === 0)) {
                await this.loadSubfolders(folderId);
            }
        }
        this.render();
    },

    /**
     * Trova una cartella per ID
     */
    findFolder(folderId) {
        const search = (folders) => {
            for (const folder of folders) {
                if (folder.id === folderId) {
                    return folder;
                }
                if (folder.children) {
                    const found = search(folder.children);
                    if (found) return found;
                }
            }
            return null;
        };
        return search(this.folders);
    },

    /**
     * Seleziona una cartella
     */
    selectFolder(folderId) {
        this.selectedFolderId = folderId;
        this.render();
        
        // Carica le immagini della cartella
        catalogGridManager.loadFolderImages(folderId);
    },

    /**
     * Renderizza l'albero delle cartelle
     */
    render() {
        const treeContainer = document.getElementById('catalog-tree');
        if (!treeContainer) return;

        const treeElement = this.buildTreeElement(this.folders);
        treeContainer.textContent = '';
        treeContainer.appendChild(treeElement);
    },

    /**
     * Costruisce l'elemento dell'albero ricorsivamente
     */
    buildTreeElement(folders) {
        const container = document.createElement('ul');
        container.className = 'catalog-tree';

        for (const folder of folders) {
            const li = document.createElement('li');
            li.className = 'tree-item';
            li.setAttribute('data-folder-id', folder.id);

            const hasChildren = folder.children && folder.children.length > 0;
            const isExpanded = this.expandedFolders.has(folder.id);
            const isSelected = this.selectedFolderId === folder.id;

            // Icona di espansione
            const toggleIcon = document.createElement('span');
            toggleIcon.className = 'tree-toggle ' + (isExpanded ? 'expanded' : 'collapsed');
            if (hasChildren || folder.image_count > 0) {
                toggleIcon.addEventListener('click', (e) => {
                    e.stopPropagation();
                    this.toggleFolder(folder.id);
                });
            }
            li.appendChild(toggleIcon);

            // Icona cartella
            const folderIcon = document.createElement('span');
            folderIcon.className = 'tree-icon folder';
            li.appendChild(folderIcon);

            // Nome cartella
            const nameSpan = document.createElement('span');
            nameSpan.className = 'tree-name ' + (isSelected ? 'selected' : '');
            nameSpan.textContent = folder.name;
            nameSpan.addEventListener('click', () => {
                this.selectFolder(folder.id);
            });
            li.appendChild(nameSpan);

            // Contatore immagini
            if (folder.image_count > 0) {
                const countSpan = document.createElement('span');
                countSpan.className = 'tree-count';
                countSpan.textContent = folder.image_count;
                li.appendChild(countSpan);
            }

            // Sottocartelle
            if (hasChildren && isExpanded) {
                const childrenElement = this.buildTreeElement(folder.children);
                li.appendChild(childrenElement);
            }

            container.appendChild(li);
        }

        return container;
    }
};

export const catalogGridManager = {
    images: [],
    selectedImageId: null,

    /**
     * Carica le immagini di una cartella
     */
    async loadFolderImages(folderId) {
        try {
            const images = await catalogAPI.getFolderImages(folderId);
            this.images = images || [];
            this.render();
            
            // Sincronizza con filmstrip
            filmstripManager.loadImages(this.images);
        } catch (error) {
            console.error('Errore caricamento immagini:', error);
        }
    },

    /**
     * Renderizza la griglia delle immagini
     */
    render() {
        const gridContainer = document.getElementById('catalog-grid');
        if (!gridContainer) return;

        gridContainer.textContent = '';

        if (this.images.length === 0) {
            const emptyMessage = document.createElement('div');
            emptyMessage.className = 'empty-message';
            emptyMessage.textContent = 'Nessuna immagine in questa cartella';
            gridContainer.appendChild(emptyMessage);
            return;
        }

        const gridElement = document.createElement('div');
        gridElement.className = 'image-grid';

        for (const image of this.images) {
            const imageItem = this.createImageItem(image);
            gridElement.appendChild(imageItem);
        }

        gridContainer.appendChild(gridElement);
    },

    /**
     * Crea un elemento immagine
     */
    createImageItem(image) {
        const item = document.createElement('div');
        item.className = 'image-item';
        item.setAttribute('data-image-id', image.id);

        // Container preview
        const previewContainer = document.createElement('div');
        previewContainer.className = 'image-preview';

        // Placeholder per preview
        const preview = document.createElement('div');
        preview.className = 'image-placeholder';
        preview.textContent = 'IMG';
        previewContainer.appendChild(preview);

        item.appendChild(previewContainer);

        // Informazioni immagine
        const info = document.createElement('div');
        info.className = 'image-info';

        const name = document.createElement('div');
        name.className = 'image-name';
        name.textContent = image.filename;
        name.title = image.filename;
        info.appendChild(name);

        const rating = document.createElement('div');
        rating.className = 'image-rating';
        rating.textContent = image.rating > 0 ? '★'.repeat(image.rating) : '';
        info.appendChild(rating);

        item.appendChild(info);

        // Event listener per selezione
        item.addEventListener('click', () => {
            this.selectImage(image.id);
        });

        return item;
    },

    /**
     * Seleziona un'immagine
     */
    selectImage(imageId) {
        this.selectedImageId = imageId;
        this.render();
        
        // Trova l'immagine nei dati caricati
        const image = this.images.find(img => img.id === imageId);
        if (image) {
            // Carica l'immagine nel canvas renderer
            canvasRenderer.loadImage(image.path);
            
            // Sincronizza con filmstrip
            filmstripManager.syncSelection(imageId);
        } else {
            console.log('Immagine selezionata (dati non caricati):', imageId);
        }
    }
};
