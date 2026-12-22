/// Parameters for pixel-level filter adjustments.
#[derive(Debug, Clone, Copy, Default)]
pub struct FilterParams {
    /// Brightness adjustment (-1.0 to 1.0, 0.0 = no change)
    pub brightness: Option<f64>,
    /// Contrast adjustment (-1.0 to 1.0, 0.0 = no change)
    pub contrast: Option<f64>,
    /// Saturation adjustment (-1.0 to 1.0, 0.0 = no change, -1.0 = grayscale)
    pub saturation: Option<f64>,
    /// Color temperature adjustment (-1.0 = cool, 1.0 = warm)
    pub temperature: Option<f64>,
    /// Tint adjustment (-1.0 = green, 1.0 = magenta)
    pub tint: Option<f64>,
    /// Gamma correction (> 0.0, 1.0 = no change)
    pub gamma: Option<f64>,
    /// Invert colors (0.0 = no invert, 1.0 = full invert)
    pub invert: Option<f64>,
    /// Sepia tone (0.0 = no sepia, 1.0 = full sepia)
    pub sepia: Option<f64>,
    /// Hue rotation in degrees (0-360)
    pub hue_rotate: Option<f64>,
    /// Red channel multiplier (1.0 = no change)
    pub red_gain: Option<f64>,
    /// Green channel multiplier (1.0 = no change)
    pub green_gain: Option<f64>,
    /// Blue channel multiplier (1.0 = no change)
    pub blue_gain: Option<f64>,
    /// Red channel offset (-255 to 255, 0 = no change)
    pub red_offset: Option<f64>,
    /// Green channel offset (-255 to 255, 0 = no change)
    pub green_offset: Option<f64>,
    /// Blue channel offset (-255 to 255, 0 = no change)
    pub blue_offset: Option<f64>,
    /// Threshold effect (0.0-1.0, applies binary threshold)
    pub threshold: Option<f64>,
    /// Posterize levels (2-255, reduces color levels)
    pub posterize: Option<u8>,
    /// Vignette strength (0.0 = no vignette, 1.0 = strong vignette)
    pub vignette: Option<f64>,
    /// Vignette radius (0.0-1.0, distance from center)
    pub vignette_radius: Option<f64>,
}
impl FilterParams {
    /// Creates empty params (no adjustments)
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets brightness adjustment
    pub fn brightness(mut self, value: f64) -> Self {
        self.brightness = Some(value);
        self
    }
    /// Sets contrast adjustment
    pub fn contrast(mut self, value: f64) -> Self {
        self.contrast = Some(value);
        self
    }
    /// Sets saturation adjustment
    pub fn saturation(mut self, value: f64) -> Self {
        self.saturation = Some(value);
        self
    }
    /// Sets temperature adjustment
    pub fn temperature(mut self, value: f64) -> Self {
        self.temperature = Some(value);
        self
    }
    /// Sets tint adjustment
    pub fn tint(mut self, value: f64) -> Self {
        self.tint = Some(value);
        self
    }
    /// Sets gamma correction
    pub fn gamma(mut self, value: f64) -> Self {
        self.gamma = Some(value);
        self
    }
    /// Sets invert amount
    pub fn invert(mut self, value: f64) -> Self {
        self.invert = Some(value);
        self
    }
    /// Sets sepia amount
    pub fn sepia(mut self, value: f64) -> Self {
        self.sepia = Some(value);
        self
    }
    /// Sets hue rotation in degrees
    pub fn hue_rotate(mut self, value: f64) -> Self {
        self.hue_rotate = Some(value);
        self
    }
    /// Sets red channel gain
    pub fn red_gain(mut self, value: f64) -> Self {
        self.red_gain = Some(value);
        self
    }
    /// Sets green channel gain
    pub fn green_gain(mut self, value: f64) -> Self {
        self.green_gain = Some(value);
        self
    }
    /// Sets blue channel gain
    pub fn blue_gain(mut self, value: f64) -> Self {
        self.blue_gain = Some(value);
        self
    }
    /// Sets red channel offset
    pub fn red_offset(mut self, value: f64) -> Self {
        self.red_offset = Some(value);
        self
    }
    /// Sets green channel offset
    pub fn green_offset(mut self, value: f64) -> Self {
        self.green_offset = Some(value);
        self
    }
    /// Sets blue channel offset
    pub fn blue_offset(mut self, value: f64) -> Self {
        self.blue_offset = Some(value);
        self
    }
    /// Sets threshold effect
    pub fn threshold(mut self, value: f64) -> Self {
        self.threshold = Some(value);
        self
    }
    /// Sets posterize levels
    pub fn posterize(mut self, value: u8) -> Self {
        self.posterize = Some(value);
        self
    }
    /// Sets vignette effect
    pub fn vignette(mut self, strength: f64, radius: f64) -> Self {
        self.vignette = Some(strength);
        self.vignette_radius = Some(radius);
        self
    }
    /// Checks if any parameter is set
    pub fn is_empty(&self) -> bool {
        self.brightness.is_none() && self.contrast.is_none() && self.saturation.is_none() && self.temperature.is_none() && self.tint.is_none() && self.gamma.is_none() && self.invert.is_none() && self.sepia.is_none() && self.hue_rotate.is_none() && self.red_gain.is_none() && self.green_gain.is_none() && self.blue_gain.is_none() && self.red_offset.is_none() && self.green_offset.is_none() && self.blue_offset.is_none() && self.threshold.is_none() && self.posterize.is_none() && self.vignette.is_none()
    }
    /// Checks if only simple SIMD-compatible params are set
    pub fn is_simple(&self) -> bool {
        self.temperature.is_none() && self.tint.is_none() && self.gamma.is_none() && self.sepia.is_none() && self.hue_rotate.is_none() && self.red_gain.is_none() && self.green_gain.is_none() && self.blue_gain.is_none() && self.red_offset.is_none() && self.green_offset.is_none() && self.blue_offset.is_none() && self.threshold.is_none() && self.posterize.is_none() && self.vignette.is_none()
    }
}
