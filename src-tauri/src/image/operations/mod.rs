// Operazioni di elaborazione immagini
// Tutti i commenti in italiano

use image::DynamicImage;
use serde::{Deserialize, Serialize};
use anyhow::Result;

/// Tipo di operazione di elaborazione
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ImageOperation {
    Resize(u32, u32),
    Crop(u32, u32, u32, u32),
    Rotate90,
    Rotate180,
    Rotate270,
    FlipHorizontal,
    FlipVertical,
    Brightness(i32),
    Contrast(f32),
    Grayscale,
    Invert,
    Blur(f32),
    Sharpen(f32),
}

/// Regola la luminosità dell'immagine
pub fn adjust_brightness(img: &DynamicImage, value: i32) -> Result<DynamicImage> {
    let mut buf = img.to_rgba8();
    
    buf.pixels_mut().for_each(|pixel| {
        pixel[0] = clamp(pixel[0] as i32 + value as i32, 0, 255) as u8;
        pixel[1] = clamp(pixel[1] as i32 + value as i32, 0, 255) as u8;
        pixel[2] = clamp(pixel[2] as i32 + value as i32, 0, 255) as u8;
    });
    
    Ok(DynamicImage::ImageRgba8(buf))
}

/// Regola il contrasto dell'immagine
pub fn adjust_contrast(img: &DynamicImage, value: f32) -> Result<DynamicImage> {
    let mut buf = img.to_rgba8();
    
    let factor = (259.0 * (value + 255.0)) / (255.0 * (259.0 - value));
    
    buf.pixels_mut().for_each(|pixel| {
        pixel[0] = clamp(factor * (pixel[0] as f32 - 128.0) + 128.0, 0.0, 255.0) as u8;
        pixel[1] = clamp(factor * (pixel[1] as f32 - 128.0) + 128.0, 0.0, 255.0) as u8;
        pixel[2] = clamp(factor * (pixel[2] as f32 - 128.0) + 128.0, 0.0, 255.0) as u8;
    });
    
    Ok(DynamicImage::ImageRgba8(buf))
}

/// Inverte i colori dell'immagine
pub fn invert(img: &DynamicImage) -> DynamicImage {
    let mut result = img.clone();
    
    result.invert();
    
    result
}

/// Applica sharpening all'immagine
pub fn sharpen(img: &DynamicImage, sigma: f32) -> DynamicImage {
    let threshold: i32 = 0;
    img.unsharpen(sigma, threshold)
}

/// Funzione di clamping per valori pixel
#[inline]
fn clamp<T>(value: T, min: T, max: T) -> T
where
    T: PartialOrd + Copy,
{
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}
