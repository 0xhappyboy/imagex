//! Filter module for imagex library.
mod ops;
mod params;
mod presets;
use crate::Imagex;
pub use ops::*;
pub use params::*;
pub use presets::*;
impl Imagex {
    /// Applies filter to entire image.
    ///
    /// # Arguments
    /// * `params` - Filter parameters
    ///
    /// # Returns
    /// New filtered image
    pub fn apply_filter(&self, params: &FilterParams) -> Imagex {
        if params.is_empty() {
            return self.clone();
        }
        // Fast path: simple params can use SIMD
        if params.is_simple() {
            return self.apply_simple_filter(params);
        }
        // General path: full pixel adjustment
        let mut output = Imagex::new(self.width(), self.height());
        let width = self.width();
        let height = self.height();
        for y in 0..height {
            for x in 0..width {
                let pixel = self.get_pixel(x, y);
                let adjusted = adjust_pixel(pixel, params, x, y, width, height);
                output.set_pixel(x, y, adjusted);
            }
        }
        output
    }
    /// Applies filter to image in-place.
    ///
    /// # Arguments
    /// * `params` - Filter parameters
    pub fn apply_filter_in_place(&mut self, params: &FilterParams) {
        if params.is_empty() {
            return;
        }
        // Fast path: simple params can use SIMD
        if params.is_simple() {
            self.apply_simple_filter_in_place(params);
            return;
        }
        // General path: full pixel adjustment
        let width = self.width();
        let height = self.height();
        for y in 0..height {
            for x in 0..width {
                let pixel = self.get_pixel(x, y);
                let adjusted = adjust_pixel(pixel, params, x, y, width, height);
                self.set_pixel(x, y, adjusted);
            }
        }
    }
    /// Applies simple filters using SIMD when possible
    fn apply_simple_filter(&self, params: &FilterParams) -> Imagex {
        let mut result = self.clone();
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
    fn apply_simple_filter_in_place(&mut self, params: &FilterParams) {
        if let Some(brightness) = params.brightness {
            let delta = (brightness.clamp(-1.0, 1.0) * 127.0) as i16;
            self.adjust_brightness(delta);
        }
        if let Some(contrast) = params.contrast {
            let factor = 1.0 + contrast.clamp(-1.0, 1.0) * 0.5;
            self.adjust_contrast(factor as f32);
        }
        if let Some(invert) = params.invert {
            if invert > 0.5 {
                self.invert();
            }
        }
        if let Some(saturation) = params.saturation {
            if saturation <= -0.99 {
                let gray = self.to_grayscale();
                *self = gray;
            }
        }
    }
}
