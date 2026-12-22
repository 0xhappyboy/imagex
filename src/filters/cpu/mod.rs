mod ops;
mod params;
mod presets;
use crate::Imagex;
pub use ops::*;
pub use params::*;
pub use presets::*;
/// Applies filter to entire image.
///
/// # Arguments
/// * `img` - Input image
/// * `params` - Filter parameters
///
/// # Returns
/// New filtered image
pub fn apply_filter_cpu(img: &Imagex, params: &FilterParams) -> Imagex {
    if params.is_empty() {
        return img.clone();
    }
    // Fast path: simple params can use SIMD
    if params.is_simple() {
        return apply_simple_filter(img, params);
    }
    // General path: full pixel adjustment with iterator
    let mut output = Imagex::new(img.width(), img.height());
    let width = img.width();
    let height = img.height();
    for (i, pixel) in img.pixels().enumerate() {
        let x = (i % width as usize) as u32;
        let y = (i / width as usize) as u32;
        let adjusted = adjust_pixel(pixel, params, x, y, width, height);
        output.set_pixel(x, y, adjusted);
    }
    output
}
/// Applies filter to image in-place.
///
/// # Arguments
/// * `img` - Image to modify
/// * `params` - Filter parameters
pub fn apply_filter_in_place_cpu(img: &mut Imagex, params: &FilterParams) {
    if params.is_empty() {
        return;
    }
    // Fast path: simple params can use SIMD
    if params.is_simple() {
        apply_simple_filter_in_place(img, params);
        return;
    }
    // General path: full pixel adjustment with iterator
    let width = img.width();
    let height = img.height();
    let mut adjusted = Vec::with_capacity((width * height) as usize);
    for (i, pixel) in img.pixels().enumerate() {
        let x = (i % width as usize) as u32;
        let y = (i / width as usize) as u32;
        adjusted.push(adjust_pixel(pixel, params, x, y, width, height));
    }
    for (i, pixel) in adjusted.into_iter().enumerate() {
        let x = (i % width as usize) as u32;
        let y = (i / width as usize) as u32;
        img.set_pixel(x, y, pixel);
    }
}
/// Applies simple filters using SIMD when possible
fn apply_simple_filter(img: &Imagex, params: &FilterParams) -> Imagex {
    let mut result = img.clone();
    if let Some(brightness) = params.brightness {
        let delta = (brightness.clamp(-1.0, 1.0) * 127.0) as i16;
        result.adjust_brightness(delta);
    }
    if let Some(contrast) = params.contrast {
        let factor = 1.0 + contrast.clamp(-1.0, 1.0) * 0.5;
        result.adjust_contrast(factor as f32);
    }
    if let Some(invert) = params.invert {
        if invert > 0.5 {
            result.invert();
        }
    }
    if let Some(saturation) = params.saturation {
        if saturation <= -0.99 {
            return result.to_grayscale();
        }
    }
    result
}
/// Applies simple filters in-place using SIMD when possible
fn apply_simple_filter_in_place(img: &mut Imagex, params: &FilterParams) {
    if let Some(brightness) = params.brightness {
        let delta = (brightness.clamp(-1.0, 1.0) * 127.0) as i16;
        img.adjust_brightness(delta);
    }
    if let Some(contrast) = params.contrast {
        let factor = 1.0 + contrast.clamp(-1.0, 1.0) * 0.5;
        img.adjust_contrast(factor as f32);
    }
    if let Some(invert) = params.invert {
        if invert > 0.5 {
            img.invert();
        }
    }
    if let Some(saturation) = params.saturation {
        if saturation <= -0.99 {
            let gray = img.to_grayscale();
            *img = gray;
        }
    }
}
