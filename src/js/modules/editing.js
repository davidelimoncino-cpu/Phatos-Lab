/**
 * editing.js
 * Gestore dell'editing non distruttivo (History, Snapshots, Virtual Copies)
 */

import { editingAPI } from '../tauriBridge.js';
import { adjustmentsManager } from './adjustments.js';

export const historyManager = {
    currentImageId: null,
    history: [],
    currentIndex: -1,
    maxHistoryEntries: 50,

    init() {
        console.log('History manager inizializzato');
    },

    async loadHistory(imageId) {
        try {
            this.currentImageId = imageId;
            this.history = await editingAPI.getImageHistory(imageId);
            this.currentIndex = this.history.length - 1;
            console.log('History caricata:', this.history.length, 'entries');
        } catch (error) {
            console.error('Errore caricamento history:', error);
            this.history = [];
            this.currentIndex = -1;
        }
    },

    async addEntry(developParams, description = null) {
        if (!this.currentImageId) return;

        try {
            await editingAPI.addHistoryEntry(this.currentImageId, JSON.stringify(developParams), description);
            await this.loadHistory(this.currentImageId);
            this.updateUI();
        } catch (error) {
            console.error('Errore aggiunta entry history:', error);
        }
    },

    getCurrentState() {
        if (this.currentIndex >= 0 && this.currentIndex < this.history.length) {
            return JSON.parse(this.history[this.currentIndex].develop_params);
        }
        return null;
    },

    async undo() {
        if (this.currentIndex > 0) {
            this.currentIndex--;
            await this.restoreState(this.history[this.currentIndex].develop_params);
        }
    },

    async redo() {
        if (this.currentIndex < this.history.length - 1) {
            this.currentIndex++;
            await this.restoreState(this.history[this.currentIndex].develop_params);
        }
    },

    async restoreState(developParamsJson) {
        try {
            const params = JSON.parse(developParamsJson);
            
            // Aggiorna slider UI
            Object.keys(params).forEach(key => {
                if (adjustmentsManager.adjustments.hasOwnProperty(key)) {
                    adjustmentsManager.adjustments[key] = params[key];
                }
            });
            
            adjustmentsManager.updateUI();
            
            // Applica le regolazioni
            await adjustmentsManager.applyAdjustments();
            
            this.updateUI();
        } catch (error) {
            console.error('Errore ripristino stato:', error);
        }
    },

    canUndo() {
        return this.currentIndex > 0;
    },

    canRedo() {
        return this.currentIndex < this.history.length - 1;
    },

    updateUI() {
        // Aggiorna UI history (es. tasti undo/redo)
        const undoBtn = document.getElementById('undo-btn');
        const redoBtn = document.getElementById('redo-btn');
        
        if (undoBtn) {
            undoBtn.disabled = !this.canUndo();
            undoBtn.style.opacity = this.canUndo() ? '1' : '0.5';
        }
        
        if (redoBtn) {
            redoBtn.disabled = !this.canRedo();
            redoBtn.style.opacity = this.canRedo() ? '1' : '0.5';
        }
    }
};

export const snapshotManager = {
    currentImageId: null,
    snapshots: [],

    init() {
        console.log('Snapshot manager inizializzato');
    },

    async loadSnapshots(imageId) {
        try {
            this.currentImageId = imageId;
            this.snapshots = await editingAPI.getImageSnapshots(imageId);
            console.log('Snapshots caricati:', this.snapshots.length);
            this.updateUI();
        } catch (error) {
            console.error('Errore caricamento snapshots:', error);
            this.snapshots = [];
        }
    },

    async createSnapshot(name) {
        if (!this.currentImageId) return;

        try {
            const developParams = adjustmentsManager.adjustments;
            await editingAPI.createSnapshot(this.currentImageId, name, JSON.stringify(developParams));
            await this.loadSnapshots(this.currentImageId);
        } catch (error) {
            console.error('Errore creazione snapshot:', error);
            alert('Errore durante creazione snapshot: ' + error.message);
        }
    },

    async restoreSnapshot(snapshotId) {
        try {
            await editingAPI.restoreSnapshot(snapshotId);
            
            // Ricarica develop_params dal database
            const paramsJson = await editingAPI.getImageHistory(this.currentImageId);
            if (paramsJson && paramsJson.length > 0) {
                const latest = paramsJson[paramsJson.length - 1];
                await historyManager.restoreState(latest.develop_params);
            }
            
            await this.loadSnapshots(this.currentImageId);
        } catch (error) {
            console.error('Errore ripristino snapshot:', error);
            alert('Errore durante ripristino snapshot: ' + error.message);
        }
    },

    async deleteSnapshot(snapshotId) {
        try {
            await editingAPI.deleteSnapshot(snapshotId);
            await this.loadSnapshots(this.currentImageId);
        } catch (error) {
            console.error('Errore eliminazione snapshot:', error);
            alert('Errore durante eliminazione snapshot: ' + error.message);
        }
    },

    updateUI() {
        const snapshotsList = document.getElementById('snapshots-list');
        if (!snapshotsList) return;

        snapshotsList.innerHTML = '';
        
        this.snapshots.forEach(snapshot => {
            const item = document.createElement('div');
            item.className = 'snapshot-item';
            item.innerHTML = `
                <div class="snapshot-name">${snapshot.name}</div>
                <div class="snapshot-actions">
                    <button class="snapshot-restore-btn" data-id="${snapshot.id}">Ripristina</button>
                    <button class="snapshot-delete-btn" data-id="${snapshot.id}">Elimina</button>
                </div>
                <div class="snapshot-date">${new Date(snapshot.created_at).toLocaleString()}</div>
            `;
            
            item.querySelector('.snapshot-restore-btn').addEventListener('click', () => {
                this.restoreSnapshot(snapshot.id);
            });
            
            item.querySelector('.snapshot-delete-btn').addEventListener('click', () => {
                if (confirm('Eliminare snapshot "' + snapshot.name + '"?')) {
                    this.deleteSnapshot(snapshot.id);
                }
            });
            
            snapshotsList.appendChild(item);
        });
    }
};

export const virtualCopyManager = {
    currentImageId: null,
    virtualCopies: [],

    init() {
        console.log('Virtual copy manager inizializzato');
    },

    async loadVirtualCopies(imageId) {
        try {
            this.currentImageId = imageId;
            this.virtualCopies = await editingAPI.getVirtualCopies(imageId);
            console.log('Virtual copies caricate:', this.virtualCopies.length);
            this.updateUI();
        } catch (error) {
            console.error('Errore caricamento virtual copies:', error);
            this.virtualCopies = [];
        }
    },

    async createVirtualCopy(copyName) {
        if (!this.currentImageId) return;

        try {
            const developParams = adjustmentsManager.adjustments;
            await editingAPI.createVirtualCopy(this.currentImageId, copyName, JSON.stringify(developParams));
            await this.loadVirtualCopies(this.currentImageId);
        } catch (error) {
            console.error('Errore creazione virtual copy:', error);
            alert('Errore durante creazione virtual copy: ' + error.message);
        }
    },

    async selectVirtualCopy(copyId) {
        try {
            const copy = this.virtualCopies.find(c => c.id === copyId);
            if (!copy) return;

            const params = JSON.parse(copy.develop_params);
            
            // Aggiorna UI
            Object.keys(params).forEach(key => {
                if (adjustmentsManager.adjustments.hasOwnProperty(key)) {
                    adjustmentsManager.adjustments[key] = params[key];
                }
            });
            
            adjustmentsManager.updateUI();
            await adjustmentsManager.applyAdjustments();
        } catch (error) {
            console.error('Errore selezione virtual copy:', error);
            alert('Errore durante selezione virtual copy: ' + error.message);
        }
    },

    async updateVirtualCopyParams(copyId) {
        try {
            const developParams = adjustmentsManager.adjustments;
            await editingAPI.updateVirtualCopyParams(copyId, JSON.stringify(developParams));
            await this.loadVirtualCopies(this.currentImageId);
        } catch (error) {
            console.error('Errore aggiornamento virtual copy:', error);
        }
    },

    async deleteVirtualCopy(copyId) {
        try {
            await editingAPI.deleteVirtualCopy(copyId);
            await this.loadVirtualCopies(this.currentImageId);
        } catch (error) {
            console.error('Errore eliminazione virtual copy:', error);
            alert('Errore durante eliminazione virtual copy: ' + error.message);
        }
    },

    async renameVirtualCopy(copyId, newName) {
        try {
            await editingAPI.renameVirtualCopy(copyId, newName);
            await this.loadVirtualCopies(this.currentImageId);
        } catch (error) {
            console.error('Errore rinomina virtual copy:', error);
            alert('Errore durante rinomina virtual copy: ' + error.message);
        }
    },

    updateUI() {
        const virtualCopiesList = document.getElementById('virtual-copies-list');
        if (!virtualCopiesList) return;

        virtualCopiesList.innerHTML = '';
        
        this.virtualCopies.forEach(copy => {
            const item = document.createElement('div');
            item.className = 'virtual-copy-item';
            item.innerHTML = `
                <div class="virtual-copy-name">${copy.copy_name}</div>
                <div class="virtual-copy-actions">
                    <button class="virtual-copy-select-btn" data-id="${copy.id}">Seleziona</button>
                    <button class="virtual-copy-rename-btn" data-id="${copy.id}">Rinomina</button>
                    <button class="virtual-copy-delete-btn" data-id="${copy.id}">Elimina</button>
                </div>
                <div class="virtual-copy-date">Modificato: ${new Date(copy.modified_at).toLocaleString()}</div>
            `;
            
            item.querySelector('.virtual-copy-select-btn').addEventListener('click', () => {
                this.selectVirtualCopy(copy.id);
            });
            
            item.querySelector('.virtual-copy-rename-btn').addEventListener('click', () => {
                const newName = prompt('Nuovo nome per la copia virtuale:', copy.copy_name);
                if (newName && newName.trim()) {
                    this.renameVirtualCopy(copy.id, newName.trim());
                }
            });
            
            item.querySelector('.virtual-copy-delete-btn').addEventListener('click', () => {
                if (confirm('Eliminare copia virtuale "' + copy.copy_name + '"?')) {
                    this.deleteVirtualCopy(copy.id);
                }
            });
            
            virtualCopiesList.appendChild(item);
        });
    }
};
