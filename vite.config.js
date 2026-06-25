import { defineConfig } from 'vite';
import { resolve } from 'path';

export default defineConfig({
  // Root directory - dove cercare index.html
  root: 'src/html',
  // Directory per asset statici
  publicDir: '../public',
  resolve: {
    alias: {
      '/js': resolve('src/js'),
    },
  },
  // Build configuration
  build: {
    // Output directory (relativo alla root del progetto)
    outDir: '../dist',
    // Empty outDir before build
    emptyOutDir: true,
    // Generate source maps
    sourcemap: true,
    // Asset inlining configuration
    assetsInlineLimit: 4096,
  },
  // Dev server configuration
  server: {
    port: 5173,
    strictPort: true,
    fs: {
      allow: ['..'],
    },
  },
  // Base path (per Tauri)
  base: './',
});
