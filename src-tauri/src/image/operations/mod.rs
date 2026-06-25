// Operazioni di elaborazione immagini
// Tutti i commenti in italiano

use image::DynamicImage;
use serde::{Deserialize, Serialize};
use anyhow::Result;

/// Tipo di operazione di elaborazione (legacy - mantenuto per compatibilità)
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

/// Parametri di sviluppo completi (pipeline unica Lightroom-style)
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct DevelopParams {
    // Bilanciamento bianco
    pub temperature: f32, // 2000-50000K, default 6500K
    pub tint: f32,        // -150 to +150, default 0
    
    // Esposizione base
    pub exposure: f32,    // -5.0 to +5.0 EV, default 0
    
    // Regolazioni tonali
    pub contrast: f32,    // -100 to +100, default 0
    pub highlights: f32,  // -100 to +100, default 0
    pub shadows: f32,     // -100 to +100, default 0
    pub whites: f32,      // -100 to +100, default 0
    pub blacks: f32,      // -100 to +100, default 0
    
    // Dettagli e colore
    pub clarity: f32,     // -100 to +100, default 0
    pub vibrance: f32,    // -100 to +100, default 0
    pub saturation: f32,  // -100 to +100, default 0
    
    // Luminosità (post-esposizione)
    pub brightness: f32, // -100 to +100, default 0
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

/// Applica la pipeline completa di sviluppo (Lightroom-style)
/// Ordine applicazione: bilanciamento bianco → esposizione → contrasto/alti/bassi/bianchi/neri → chiarezza → vibrance/saturazione → luminosità
pub fn apply_develop_pipeline(img: &DynamicImage, params: &DevelopParams) -> Result<DynamicImage> {
    let mut buf = img.to_rgba8();
    let (_width, _height) = buf.dimensions();
    
    // Converti RGB gamma-encoded a lineare (gamma 2.2)
    let mut linear_pixels: Vec<(f32, f32, f32)> = buf.pixels()
        .map(|pixel| {
            let r = (pixel[0] as f32 / 255.0).powf(2.2);
            let g = (pixel[1] as f32 / 255.0).powf(2.2);
            let b = (pixel[2] as f32 / 255.0).powf(2.2);
            (r, g, b)
        })
        .collect();
    
    // 1. Bilanciamento bianco (temperatura + tinta)
    apply_white_balance(&mut linear_pixels, params.temperature, params.tint);
    
    // 2. Esposizione (moltiplicativa in spazio lineare)
    apply_exposure(&mut linear_pixels, params.exposure);
    
    // 3. Regolazioni tonali (contrasto, highlights, shadows, whites, blacks)
    apply_tone_controls(&mut linear_pixels, params.contrast, params.highlights, params.shadows, params.whites, params.blacks);
    
    // 4. Chiarezza (mid-tone contrast)
    apply_clarity(&mut linear_pixels, params.clarity);
    
    // 5. Vibrance e saturazione
    apply_saturation_controls(&mut linear_pixels, params.vibrance, params.saturation);
    
    // 6. Luminosità (spostamento tonale post-esposizione)
    apply_brightness_linear(&mut linear_pixels, params.brightness);
    
    // Converti da lineare a gamma-encoded e clampa a 0-255
    buf.pixels_mut().enumerate().for_each(|(i, pixel)| {
        let (r, g, b) = linear_pixels[i];
        pixel[0] = clamp((r.powf(1.0 / 2.2) * 255.0) as i32, 0, 255) as u8;
        pixel[1] = clamp((g.powf(1.0 / 2.2) * 255.0) as i32, 0, 255) as u8;
        pixel[2] = clamp((b.powf(1.0 / 2.2) * 255.0) as i32, 0, 255) as u8;
        // Alpha rimane invariato
    });
    
    Ok(DynamicImage::ImageRgba8(buf))
}

/// Applica bilanciamento bianco basato su temperatura e tinta
fn apply_white_balance(pixels: &mut [(f32, f32, f32)], temperature: f32, tint: f32) {
    if temperature == 6500.0 && tint == 0.0 {
        return; // Nessun cambiamento se ai valori default
    }
    
    // Converti temperatura a fattori RGB
    // Temperature più bassa = più blu, più alta = più giallo
    let temp_factor = temperature / 6500.0;
    let (r_adj, b_adj) = if temp_factor > 1.0 {
        (temp_factor, 1.0 / temp_factor) // Più giallo
    } else {
        (temp_factor, 1.0 / temp_factor) // Più blu
    };
    
    // Tinta aggiunge una componente verde/magenta
    let tint_factor = tint / 150.0; // Normalizza -150/+150
    
    for (r, g, b) in pixels.iter_mut() {
        // Applica temperatura
        *r *= r_adj;
        *b *= b_adj;
        
        // Applica tinta (verde/magenta)
        *g += tint_factor * 0.1;
        *r -= tint_factor * 0.05;
        *b -= tint_factor * 0.05;
    }
}

/// Applica esposizione in spazio lineare (moltiplicativa)
fn apply_exposure(pixels: &mut [(f32, f32, f32)], exposure_ev: f32) {
    if exposure_ev == 0.0 {
        return;
    }
    
    // EV to moltiplicatore: 2^EV
    let exposure_factor = 2.0f32.powf(exposure_ev);
    
    for (r, g, b) in pixels.iter_mut() {
        *r *= exposure_factor;
        *g *= exposure_factor;
        *b *= exposure_factor;
    }
}

/// Applica regolazioni tonali (contrasto, highlights, shadows, whites, blacks)
fn apply_tone_controls(pixels: &mut [(f32, f32, f32)], contrast: f32, highlights: f32, shadows: f32, whites: f32, blacks: f32) {
    for (r, g, b) in pixels.iter_mut() {
        // Luminanza
        let lum = 0.299 * *r + 0.587 * *g + 0.114 * *b;
        
        // Contrast (mid-tone contrast)
        if contrast != 0.0 {
            let contrast_factor = (contrast / 100.0 + 1.0);
            *r = (*r - 0.5) * contrast_factor + 0.5;
            *g = (*g - 0.5) * contrast_factor + 0.5;
            *b = (*b - 0.5) * contrast_factor + 0.5;
        }
        
        // Highlights (regola luci alte)
        if highlights != 0.0 {
            let highlight_threshold = 0.7;
            let highlight_amount = highlights / 200.0;
            if lum > highlight_threshold {
                let factor = (lum - highlight_threshold) / (1.0 - highlight_threshold);
                let highlight_factor = 1.0 + highlight_amount * factor;
                *r *= highlight_factor;
                *g *= highlight_factor;
                *b *= highlight_factor;
            }
        }
        
        // Shadows (regola luci basse)
        if shadows != 0.0 {
            let shadow_threshold = 0.3;
            let shadow_amount = shadows / 200.0;
            if lum < shadow_threshold {
                let factor = 1.0 - (lum / shadow_threshold);
                let shadow_factor = 1.0 + shadow_amount * factor;
                *r *= shadow_factor;
                *g *= shadow_factor;
                *b *= shadow_factor;
            }
        }
        
        // Whites (clipping point)
        if whites != 0.0 {
            let white_point = 0.9 + (whites / 1000.0);
            *r = r.min(white_point);
            *g = g.min(white_point);
            *b = b.min(white_point);
        }
        
        // Blacks (black level)
        if blacks != 0.0 {
            let black_point = (blacks / 1000.0);
            *r = r.max(black_point);
            *g = g.max(black_point);
            *b = b.max(black_point);
        }
    }
}

/// Applica chiarezza (mid-tone contrast con maschera unsharp)
fn apply_clarity(pixels: &mut [(f32, f32, f32)], clarity: f32) {
    if clarity == 0.0 {
        return;
    }
    
    let clarity_amount = clarity / 200.0;
    
    // Chiarezza aumenta il contrasto dei mid-toni localmente
    for (r, g, b) in pixels.iter_mut() {
        let lum = 0.299 * *r + 0.587 * *g + 0.114 * *b;
        
        // Applica principalmente ai mid-toni (0.2-0.8)
        if lum > 0.2 && lum < 0.8 {
            let mid_tone_factor = (lum - 0.2) / 0.6; // 0-1 nel range mid-tone
            let clarity_factor = 1.0 + clarity_amount * mid_tone_factor;
            
            *r = (*r - 0.5) * clarity_factor + 0.5;
            *g = (*g - 0.5) * clarity_factor + 0.5;
            *b = (*b - 0.5) * clarity_factor + 0.5;
        }
    }
}

/// Applica vibrance e saturazione
fn apply_saturation_controls(pixels: &mut [(f32, f32, f32)], vibrance: f32, saturation: f32) {
    for (r, g, b) in pixels.iter_mut() {
        // Luminanza per calcolo saturazione
        let lum = 0.299 * *r + 0.587 * *g + 0.114 * *b;
        
        // Vibrance (aumenta saturazione dei colori meno saturi)
        if vibrance != 0.0 {
            let current_sat = (*r - lum).abs().max((*g - lum).abs()).max((*b - lum).abs());
            let vibrance_factor = 1.0 + (vibrance / 100.0) * (1.0 - current_sat);
            
            *r = lum + (*r - lum) * vibrance_factor;
            *g = lum + (*g - lum) * vibrance_factor;
            *b = lum + (*b - lum) * vibrance_factor;
        }
        
        // Saturazione uniforme
        if saturation != 0.0 {
            let saturation_factor = 1.0 + saturation / 100.0;
            *r = lum + (*r - lum) * saturation_factor;
            *g = lum + (*g - lum) * saturation_factor;
            *b = lum + (*b - lum) * saturation_factor;
        }
    }
}

/// Applica luminosità in spazio lineare (spostamento tonale)
fn apply_brightness_linear(pixels: &mut [(f32, f32, f32)], brightness: f32) {
    if brightness == 0.0 {
        return;
    }
    
    let brightness_offset = brightness / 200.0; // Convert -100/+100 a -0.5/+0.5
    
    for (r, g, b) in pixels.iter_mut() {
        *r += brightness_offset;
        *g += brightness_offset;
        *b += brightness_offset;
    }
}
