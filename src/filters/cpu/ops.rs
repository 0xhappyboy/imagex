use super::params::FilterParams;
use crate::Rgba;
/// Applies filter adjustments to a single RGBA pixel.
///
/// # Arguments
/// * `pixel` - Input RGBA pixel
/// * `params` - Filter parameters
/// * `x` - X coordinate (for position-based effects like vignette)
/// * `y` - Y coordinate (for position-based effects like vignette)
/// * `width` - Image width
/// * `height` - Image height
///
/// # Returns
/// Adjusted RGBA pixel
#[inline]
pub fn adjust_pixel(pixel: Rgba, params: &FilterParams, x: u32, y: u32, width: u32, height: u32) -> Rgba {
    let mut r = pixel.r as f64 / 255.0;
    let mut g = pixel.g as f64 / 255.0;
    let mut b = pixel.b as f64 / 255.0;
    let a = pixel.a;
    // Apply invert
    if let Some(invert) = params.invert {
        let inv = invert.clamp(0.0, 1.0);
        r = r + (1.0 - r - r) * inv;
        g = g + (1.0 - g - g) * inv;
        b = b + (1.0 - b - b) * inv;
    }
    // Apply sepia
    if let Some(sepia) = params.sepia {
        let s = sepia.clamp(0.0, 1.0);
        let sepia_r = r * 0.393 + g * 0.769 + b * 0.189;
        let sepia_g = r * 0.349 + g * 0.686 + b * 0.168;
        let sepia_b = r * 0.272 + g * 0.534 + b * 0.131;
        r = r + (sepia_r - r) * s;
        g = g + (sepia_g - g) * s;
        b = b + (sepia_b - b) * s;
    }
    // Apply brightness
    if let Some(brightness) = params.brightness {
        let b_adj = brightness.clamp(-1.0, 1.0) * 0.5;
        r += b_adj;
        g += b_adj;
        b += b_adj;
    }
    // Apply contrast
    if let Some(contrast) = params.contrast {
        let c_factor = 1.0 + contrast.clamp(-1.0, 1.0) * 0.5;
        r = (r - 0.5) * c_factor + 0.5;
        g = (g - 0.5) * c_factor + 0.5;
        b = (b - 0.5) * c_factor + 0.5;
    }
    // Apply gamma
    if let Some(gamma) = params.gamma {
        if gamma > 0.0 && (gamma - 1.0).abs() > f64::EPSILON {
            let inv_gamma = 1.0 / gamma;
            r = r.max(0.0).powf(inv_gamma);
            g = g.max(0.0).powf(inv_gamma);
            b = b.max(0.0).powf(inv_gamma);
        }
    }
    // Apply saturation
    if let Some(saturation) = params.saturation {
        let gray = r * 0.299 + g * 0.587 + b * 0.114;
        let s_factor = 1.0 + saturation.clamp(-1.0, 1.0);
        r = gray + (r - gray) * s_factor;
        g = gray + (g - gray) * s_factor;
        b = gray + (b - gray) * s_factor;
    }
    // Apply temperature
    if let Some(temperature) = params.temperature {
        let temp = temperature.clamp(-1.0, 1.0);
        r += temp * 0.1;
        b -= temp * 0.1;
    }
    // Apply tint
    if let Some(tint) = params.tint {
        let t = tint.clamp(-1.0, 1.0);
        g += t * 0.05;
        r += t * 0.02;
        b += t * 0.02;
    }
    // Apply hue rotation
    if let Some(hue_deg) = params.hue_rotate {
        let hue = hue_deg.to_radians();
        let cos_h = hue.cos();
        let sin_h = hue.sin();
        let new_r = r * cos_h + g * 0.787 + b * 0.214;
        let new_g = r * 0.349 + g * cos_h + b * 0.168;
        let new_b = r * 0.272 + g * 0.534 + b * cos_h;
        // Use luminance-preserving rotation approximation
        let lum = r * 0.299 + g * 0.587 + b * 0.114;
        r = lum + (new_r - lum) * cos_h - (new_b - new_g) * sin_h * 0.5;
        g = lum + (new_g - lum) * cos_h + (new_r - new_b) * sin_h * 0.3;
        b = lum + (new_b - lum) * cos_h + (new_g - new_r) * sin_h * 0.5;
    }
    // Apply channel gains
    if let Some(red_gain) = params.red_gain {
        r *= red_gain;
    }
    if let Some(green_gain) = params.green_gain {
        g *= green_gain;
    }
    if let Some(blue_gain) = params.blue_gain {
        b *= blue_gain;
    }
    // Apply channel offsets
    if let Some(red_offset) = params.red_offset {
        r += red_offset / 255.0;
    }
    if let Some(green_offset) = params.green_offset {
        g += green_offset / 255.0;
    }
    if let Some(blue_offset) = params.blue_offset {
        b += blue_offset / 255.0;
    }
    // Apply threshold
    if let Some(threshold) = params.threshold {
        let t = threshold.clamp(0.0, 1.0);
        let gray = r * 0.299 + g * 0.587 + b * 0.114;
        let val = if gray > t { 1.0 } else { 0.0 };
        r = val;
        g = val;
        b = val;
    }
    // Apply posterize
    if let Some(levels) = params.posterize {
        if levels >= 2 {
            let l = levels as f64;
            r = (r * l).round() / l;
            g = (g * l).round() / l;
            b = (b * l).round() / l;
        }
    }
    // Apply vignette
    if let (Some(strength), Some(radius)) = (params.vignette, params.vignette_radius) {
        let cx = width as f64 / 2.0;
        let cy = height as f64 / 2.0;
        let dx = (x as f64 - cx) / cx;
        let dy = (y as f64 - cy) / cy;
        let dist = (dx * dx + dy * dy).sqrt();
        let inner = radius.clamp(0.0, 1.0);
        let outer = 1.0;
        if dist > inner {
            let factor = if dist >= outer {
                1.0 - strength.clamp(0.0, 1.0)
            } else {
                let t = (dist - inner) / (outer - inner);
                1.0 - strength.clamp(0.0, 1.0) * t
            };
            r *= factor;
            g *= factor;
            b *= factor;
        }
    }
    // Clamp and convert back to u8
    Rgba { r: (r.clamp(0.0, 1.0) * 255.0) as u8, g: (g.clamp(0.0, 1.0) * 255.0) as u8, b: (b.clamp(0.0, 1.0) * 255.0) as u8, a }
}
