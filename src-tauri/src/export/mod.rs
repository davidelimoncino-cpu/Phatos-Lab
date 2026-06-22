// Modulo Export - Esportazione immagini
// Tutti i commenti in italiano

use image::{DynamicImage, ImageFormat};
use std::path::{Path, PathBuf};
use anyhow::{Context, Result};
use std::io::BufWriter;

/// Parametri di export
#[derive(Debug, Clone)]
pub struct ExportParams {
    pub quality: u8, // 0-100 per JPEG, 0-100 per WebP
    pub format: ExportFormat,
}

/// Formati di export supportati
#[derive(Debug, Clone, Copy)]
pub enum ExportFormat {
    Jpeg,
    WebP,
    Png,
}

/// Esporta un'immagine in formato JPEG
pub fn export_jpeg(img: &DynamicImage, path: &Path, quality: u8) -> Result<()> {
    use jpeg_encoder::{Encoder, ColorType};
    
    // Crea directory parent se non esiste
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .context("Impossibile creare directory di export")?;
    }
    
    // Crea file writer
    let file = std::fs::File::create(path)
        .context("Impossibile creare file di export")?;
    
    let writer = BufWriter::new(file);
    
    // Converti la qualità 1-100 in formato JPEG encoder (1-100)
    let jpeg_quality = quality;
    
    // Scrivi immagine in formato JPEG con qualità personalizzata
    let encoder = Encoder::new(writer, jpeg_quality);
    
    let rgba = img.to_rgba8();
    encoder.encode(&rgba.as_raw(), rgba.width() as u16, rgba.height() as u16, ColorType::Rgba)
        .context("Errore durante encoding JPEG")?;
    
    Ok(())
}

/// Esporta un'immagine in formato WebP
pub fn export_webp(img: &DynamicImage, path: &Path, quality: u8) -> Result<()> {
    // Crea directory parent se non esiste
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .context("Impossibile creare directory di export")?;
    }

    // L'API webp::Encoder::encode vuole quality in 0.0-100.0, non 0.0-1.0
    let webp_quality = quality.min(100) as f32;

    // Scrivi immagine in formato WebP con qualità personalizzata
    let rgba = img.to_rgba8();
    let (width, height) = (rgba.width(), rgba.height());
    let pixels: Vec<u8> = rgba.into_raw();

    let encoder = webp::Encoder::from_rgba(&pixels, width, height);
    let encoded: webp::WebPMemory = encoder.encode(webp_quality);

    std::fs::write(path, &*encoded)
        .context("Errore durante scrittura WebP")?;

    Ok(())
}

/// Esporta un'immagine in formato PNG
pub fn export_png(img: &DynamicImage, path: &Path) -> Result<()> {
    // Crea directory parent se non esiste
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .context("Impossibile creare directory di export")?;
    }
    
    // Crea file writer
    let file = std::fs::File::create(path)
        .context("Impossibile creare file di export")?;
    
    let writer = BufWriter::new(file);
    
    // Scrivi immagine in formato PNG
    img.write_to(writer, ImageFormat::Png)
        .context("Errore durante scrittura PNG")?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::DynamicImage;
    use image::imageops::resize;
    use image::imageops::FilterType;
    use std::path::PathBuf;
    use tempfile::TempDir;
    
    fn create_test_image() -> DynamicImage {
        // Crea un'immagine di test 800x600 con pattern colorato
        let mut img = DynamicImage::new_rgb8(800, 600);
        
        for y in 0..600 {
            for x in 0..800 {
                let r = ((x as f32 / 800.0) * 255.0) as u8;
                let g = ((y as f32 / 600.0) * 255.0) as u8;
                let b = 128u8;
                img.put_pixel(x, y, image::Rgb([r, g, b]));
            }
        }
        
        img
    }
    
    #[test]
    fn test_jpeg_quality_parameter() {
        let temp_dir = TempDir::new().unwrap();
        let img = create_test_image();
        
        let path_low = temp_dir.path().join("test_low.jpg");
        let path_high = temp_dir.path().join("test_high.jpg");
        
        // Export con qualità diverse
        export_jpeg(&img, &path_low, 30).unwrap();
        export_jpeg(&img, &path_high, 95).unwrap();
        
        // Verifica che i file esistano
        assert!(path_low.exists());
        assert!(path_high.exists());
        
        // Verifica che la dimensione sia significativamente diversa
        let size_low = std::fs::metadata(&path_low).unwrap().len();
        let size_high = std::fs::metadata(&path_high).unwrap().len();
        
        println!("JPEG Quality 30: {} bytes", size_low);
        println!("JPEG Quality 95: {} bytes", size_high);
        
        // La qualità alta dovrebbe essere più grande (almeno 2x)
        assert!(size_high > size_low * 2, 
            "Quality 95 should produce significantly larger file than Quality 30. Got: {} vs {}", 
            size_high, size_low);
    }
    
    #[test]
    fn test_webp_quality_parameter() {
        let temp_dir = TempDir::new().unwrap();
        let img = create_test_image();
        
        let path_low = temp_dir.path().join("test_low.webp");
        let path_high = temp_dir.path().join("test_high.webp");
        
        // Export con qualità diverse
        export_webp(&img, &path_low, 30).unwrap();
        export_webp(&img, &path_high, 95).unwrap();
        
        // Verifica che i file esistano
        assert!(path_low.exists());
        assert!(path_high.exists());
        
        // Verifica che la dimensione sia significativamente diversa
        let size_low = std::fs::metadata(&path_low).unwrap().len();
        let size_high = std::fs::metadata(&path_high).unwrap().len();
        
        println!("WebP Quality 30: {} bytes", size_low);
        println!("WebP Quality 95: {} bytes", size_high);
        
        // La qualità alta dovrebbe essere più grande
        assert!(size_high > size_low * 1.5, 
            "Quality 95 should produce larger file than Quality 30. Got: {} vs {}", 
            size_high, size_low);
    }
}

/// Esporta un'immagine con parametri specifici
pub fn export_image(img: &DynamicImage, path: &Path, params: ExportParams) -> Result<()> {
    match params.format {
        ExportFormat::Jpeg => export_jpeg(img, path, params.quality),
        ExportFormat::WebP => export_webp(img, path, params.quality),
        ExportFormat::Png => export_png(img, path),
    }
}

/// Esporta in batch multiple immagini
pub fn export_batch(images: &[(DynamicImage, PathBuf)], params: ExportParams) -> Result<Vec<Result<()>>> {
    let results = images
        .iter()
        .map(|(img, path)| export_image(img, path, params.clone()))
        .collect();
    
    Ok(results)
}
