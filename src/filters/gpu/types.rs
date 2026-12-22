use crate::FilterParams;
/// GPU pixel with RGBA components (f32).
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuPixel {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}
/// GPU filter params passed as uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuFilterParams {
    pub flags: u32,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub temperature: f32,
    pub tint: f32,
    pub gamma: f32,
    pub invert: f32,
    pub sepia: f32,
    pub hue_rotate: f32,
    pub red_gain: f32,
    pub green_gain: f32,
    pub blue_gain: f32,
    pub red_offset: f32,
    pub green_offset: f32,
    pub blue_offset: f32,
    pub threshold: f32,
    pub posterize: f32,
    pub vignette_strength: f32,
    pub vignette_radius: f32,
    pub width: u32,
    pub height: u32,
    pub _padding: [u32; 2],
}
impl GpuFilterParams {
    pub fn from_filter_params(params: &FilterParams, width: u32, height: u32) -> Self {
        let mut flags: u32 = 0;
        if params.brightness.is_some() {
            flags |= 1 << 0;
        }
        if params.contrast.is_some() {
            flags |= 1 << 1;
        }
        if params.saturation.is_some() {
            flags |= 1 << 2;
        }
        if params.temperature.is_some() {
            flags |= 1 << 3;
        }
        if params.tint.is_some() {
            flags |= 1 << 4;
        }
        if params.gamma.is_some() {
            flags |= 1 << 5;
        }
        if params.invert.is_some() {
            flags |= 1 << 6;
        }
        if params.sepia.is_some() {
            flags |= 1 << 7;
        }
        if params.hue_rotate.is_some() {
            flags |= 1 << 8;
        }
        if params.red_gain.is_some() {
            flags |= 1 << 9;
        }
        if params.green_gain.is_some() {
            flags |= 1 << 10;
        }
        if params.blue_gain.is_some() {
            flags |= 1 << 11;
        }
        if params.red_offset.is_some() {
            flags |= 1 << 12;
        }
        if params.green_offset.is_some() {
            flags |= 1 << 13;
        }
        if params.blue_offset.is_some() {
            flags |= 1 << 14;
        }
        if params.threshold.is_some() {
            flags |= 1 << 15;
        }
        if params.posterize.is_some() {
            flags |= 1 << 16;
        }
        if params.vignette.is_some() && params.vignette_radius.is_some() {
            flags |= 1 << 17;
        }
        Self { flags, brightness: params.brightness.unwrap_or(0.0) as f32, contrast: params.contrast.unwrap_or(0.0) as f32, saturation: params.saturation.unwrap_or(0.0) as f32, temperature: params.temperature.unwrap_or(0.0) as f32, tint: params.tint.unwrap_or(0.0) as f32, gamma: params.gamma.unwrap_or(1.0) as f32, invert: params.invert.unwrap_or(0.0) as f32, sepia: params.sepia.unwrap_or(0.0) as f32, hue_rotate: params.hue_rotate.unwrap_or(0.0) as f32, red_gain: params.red_gain.unwrap_or(1.0) as f32, green_gain: params.green_gain.unwrap_or(1.0) as f32, blue_gain: params.blue_gain.unwrap_or(1.0) as f32, red_offset: params.red_offset.unwrap_or(0.0) as f32, green_offset: params.green_offset.unwrap_or(0.0) as f32, blue_offset: params.blue_offset.unwrap_or(0.0) as f32, threshold: params.threshold.unwrap_or(0.5) as f32, posterize: params.posterize.unwrap_or(0) as f32, vignette_strength: params.vignette.unwrap_or(0.0) as f32, vignette_radius: params.vignette_radius.unwrap_or(0.0) as f32, width, height, _padding: [0; 2] }
    }
}
