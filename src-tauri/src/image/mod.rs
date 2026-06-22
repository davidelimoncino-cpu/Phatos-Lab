// Modulo Image - Pipeline di elaborazione immagini
// Tutti i commenti in italiano

pub mod operations;

use image::{DynamicImage, GenericImageView, imageops};
use std::path::Path;
use anyhow::{Context, Result};
use rayon::prelude::*;
use operations::*;

/// Rappresenta un'immagine elaborabile
#[derive(Debug, Clone)]
pub struct ProcessableImage {
    pub id: i64,
    pub data: DynamicImage,
    pub original_path: String,
    pub metadata: ImageMetadata,
    pub operations: Vec<ImageOperation>,
    pub is_modified: bool,
}

/// Metadata immagine
#[derive(Debug, Clone)]
pub struct ImageMetadata {
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub color_type: String,
    pub has_alpha: bool,
    pub file_size: u64,
}

/// Parametri di preview
#[derive(Debug, Clone)]
pub struct PreviewParams {
    pub max_width: u32,
    pub max_height: u32,
    pub quality: u8,
}

/// Carica un'immagine da percorso con gestione errori
pub fn load_image(path: &str) -> Result<ProcessableImage> {
    let image_path = Path::new(path);
    
    // Verifica esistenza file
    if !image_path.exists() {
        return Err(anyhow::anyhow!("Il file non esiste: {}", path));
    }

    // Carica immagine
    let img = image::open(image_path)
        .context(format!("Impossibile caricare l'immagine: {}", path))?;

    // Ottieni metadata immagine
    let width = img.width();
    let height = img.height();
    let color = img.color();
    let format = image_path.extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("unknown")
        .to_string();

    let metadata = ImageMetadata {
        width,
        height,
        format,
        color_type: format!("{:?}", color),
        has_alpha: color.has_alpha(),
        file_size: std::fs::metadata(image_path)
            .context("Impossibile ottenere metadata file")?
            .len(),
    };

    Ok(ProcessableImage {
        id: 0, // Sarà assegnato quando salvata nel database
        data: img,
        original_path: path.to_string(),
        metadata,
        operations: Vec::new(),
        is_modified: false,
    })
}

/// Carica immagine da bytes
pub fn load_image_from_bytes(bytes: &[u8], format: &str) -> Result<ProcessableImage> {
    let img = image::load_from_memory(bytes)
        .context("Impossibile caricare immagine da bytes")?;

    let metadata = ImageMetadata {
        width: img.width(),
        height: img.height(),
        format: format.to_string(),
        color_type: format!("{:?}", img.color()),
        has_alpha: img.color().has_alpha(),
        file_size: bytes.len() as u64,
    };

    Ok(ProcessableImage {
        id: 0,
        data: img,
        original_path: String::new(),
        metadata,
        operations: Vec::new(),
        is_modified: false,
    })
}

/// Applica operazioni di elaborazione all'immagine
pub fn apply_operations(image: &mut ProcessableImage, ops: &[ImageOperation]) -> Result<()> {
    if ops.is_empty() {
        return Ok(());
    }

    // Crea una nuova immagine clonando l'originale
    let mut processed_image = image.data.clone();

    // Applica ogni operazione
    for op in ops {
        apply_single_operation(&mut processed_image, op)?;
    }

    // Aggiorna l'immagine con il risultato
    image.data = processed_image;
    image.operations.extend_from_slice(ops);
    image.is_modified = true;

    Ok(())
}

/// Applica una singola operazione
fn apply_single_operation(img: &mut DynamicImage, op: &ImageOperation) -> Result<()> {
    match op {
        ImageOperation::Resize(width, height) => {
            let (new_w, new_h) = calculate_resize_dimensions(img.width(), img.height(), *width, *height);
            *img = img.resize(new_w, new_h, imageops::FilterType::Lanczos3);
        },
        ImageOperation::Crop(x, y, width, height) => {
            let (img_w, img_h) = img.dimensions();
            let max_x = img_w.saturating_sub(*width);
            let x = x.min(&max_x);
            let max_y = img_h.saturating_sub(*height);
            let y = y.min(&max_y);
            *img = img.crop(*x, *y, *width, *height);
        },
        ImageOperation::Rotate90 => {
            *img = img.rotate90();
        },
        ImageOperation::Rotate180 => {
            *img = img.rotate180();
        },
        ImageOperation::Rotate270 => {
            *img = img.rotate270();
        },
        ImageOperation::FlipHorizontal => {
            *img = img.fliph();
        },
        ImageOperation::FlipVertical => {
            *img = img.flipv();
        },
        ImageOperation::Brightness(value) => {
            *img = operations::adjust_brightness(img, *value)?;
        },
        ImageOperation::Contrast(value) => {
            *img = operations::adjust_contrast(img, *value)?;
        },
        ImageOperation::Grayscale => {
            *img = img.grayscale();
        },
        ImageOperation::Invert => {
            *img = operations::invert(img);
        },
        ImageOperation::Blur(sigma) => {
            *img = img.blur(*sigma);
        },
        ImageOperation::Sharpen(sigma) => {
            *img = operations::sharpen(img, *sigma);
        },
    }
    Ok(())
}

/// Calcola le dimensioni per il resize mantenendo aspect ratio
fn calculate_resize_dimensions(orig_w: u32, orig_h: u32, max_w: u32, max_h: u32) -> (u32, u32) {
    let ratio_w = max_w as f64 / orig_w as f64;
    let ratio_h = max_h as f64 / orig_h as f64;
    let ratio = ratio_w.min(ratio_h);
    
    if ratio >= 1.0 {
        (orig_w, orig_h)
    } else {
        ((orig_w as f64 * ratio) as u32, (orig_h as f64 * ratio) as u32)
    }
}

/// Genera una preview dell'immagine
pub fn generate_preview(image: &ProcessableImage, params: &PreviewParams) -> Result<DynamicImage> {
    let (new_w, new_h) = calculate_resize_dimensions(
        image.metadata.width,
        image.metadata.height,
        params.max_width,
        params.max_height
    );

    let preview = image.data.resize(new_w, new_h, imageops::FilterType::Lanczos3);
    Ok(preview)
}

/// Reset dell'immagine allo stato originale
pub fn reset_operations(image: &mut ProcessableImage) -> Result<()> {
    if image.is_modified {
        let original_img = load_image(&image.original_path)?;
        image.data = original_img.data;
        image.operations.clear();
        image.is_modified = false;
    }
    Ok(())
}

/// Converte immagine in formati supportati per export
pub fn convert_format(image: &DynamicImage, format: &str) -> Result<Vec<u8>> {
    let mut buffer = Vec::new();
    
    match format.to_lowercase().as_str() {
        "jpeg" | "jpg" => {
            image.write_to(&mut std::io::Cursor::new(&mut buffer), image::ImageFormat::Jpeg)
                .context("Errore conversione JPEG")?;
        },
        "png" => {
            image.write_to(&mut std::io::Cursor::new(&mut buffer), image::ImageFormat::Png)
                .context("Errore conversione PNG")?;
        },
        "webp" => {
            image.write_to(&mut std::io::Cursor::new(&mut buffer), image::ImageFormat::WebP)
                .context("Errore conversione WebP")?;
        },
        _ => {
            return Err(anyhow::anyhow!("Formato non supportato: {}", format));
        }
    }
    
    Ok(buffer)
}

/// Elaborazione batch di immagini in parallelo
pub fn process_batch(paths: &[String], operation: ImageOperation) -> Result<Vec<ProcessableImage>> {
    let results: Result<Vec<ProcessableImage>, anyhow::Error> = paths.par_iter()
        .map(|path| {
            let mut image = load_image(path)?;
            apply_operations(&mut image, &[operation.clone()])?;
            Ok(image)
        })
        .collect();
    
    results
}

/// Ottiene statistiche sull'immagine
pub fn get_image_statistics(image: &ProcessableImage) -> ImageStatistics {
    let pixel_data = image.data.as_bytes();
    let mut r_sum: u64 = 0;
    let mut g_sum: u64 = 0;
    let mut b_sum: u64 = 0;
    let mut a_sum: u64 = 0;
    
    let pixel_count = (pixel_data.len() / 4) as u64;
    
    for chunk in pixel_data.chunks(4) {
        r_sum += chunk[0] as u64;
        g_sum += chunk[1] as u64;
        b_sum += chunk[2] as u64;
        a_sum += chunk[3] as u64;
    }
    
    ImageStatistics {
        avg_r: r_sum / pixel_count,
        avg_g: g_sum / pixel_count,
        avg_b: b_sum / pixel_count,
        avg_a: a_sum / pixel_count,
        pixel_count,
    }
}

/// Statistiche immagine
#[derive(Debug, Clone)]
pub struct ImageStatistics {
    pub avg_r: u64,
    pub avg_g: u64,
    pub avg_b: u64,
    pub avg_a: u64,
    pub pixel_count: u64,
}
