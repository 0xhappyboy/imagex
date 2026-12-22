//! GPU filter implementation using wgpu.
mod context;
mod shader;
mod types;
use crate::{FilterParams, Imagex, ImagexResult, Rgba};
use context::GpuContext;
use std::sync::OnceLock;
pub use types::*;
static GPU_CONTEXT: OnceLock<Option<GpuContext>> = OnceLock::new();
/// Checks if GPU is available for filter processing.
pub fn is_gpu_available() -> bool {
    let ctx = GPU_CONTEXT.get_or_init(|| GpuContext::new());
    ctx.is_some()
}
/// Applies filter to entire image on GPU.
///
/// # Arguments
/// * `img` - Input image
/// * `params` - Filter parameters
///
/// # Returns
/// New filtered image or error
pub fn apply_filter_gpu(img: &Imagex, params: &FilterParams) -> ImagexResult<Imagex> {
    let ctx = match GPU_CONTEXT.get_or_init(|| GpuContext::new()) {
        Some(ctx) => ctx,
        None => return Err(crate::ImagexError::unsupported("GPU not available")),
    };
    let width = img.width();
    let height = img.height();
    let pixel_count = (width * height) as usize;
    // Convert to GPU pixels (f32 RGBA)
    let mut gpu_pixels: Vec<GpuPixel> = Vec::with_capacity(pixel_count);
    for y in 0..height {
        for x in 0..width {
            let p = img.get_pixel(x, y);
            gpu_pixels.push(GpuPixel { r: p.r as f32 / 255.0, g: p.g as f32 / 255.0, b: p.b as f32 / 255.0, a: p.a as f32 / 255.0 });
        }
    }
    // Build GPU params
    let gpu_params = GpuFilterParams::from_filter_params(params, width, height);
    // Process on GPU
    let output_pixels = ctx.process(&gpu_pixels, &gpu_params)?;
    // Convert back to Imagex
    let mut output = Imagex::new(width, height);
    for (i, px) in output_pixels.iter().enumerate() {
        let x = (i % width as usize) as u32;
        let y = (i / width as usize) as u32;
        output.set_pixel(x, y, Rgba { r: (px.r.clamp(0.0, 1.0) * 255.0) as u8, g: (px.g.clamp(0.0, 1.0) * 255.0) as u8, b: (px.b.clamp(0.0, 1.0) * 255.0) as u8, a: (px.a.clamp(0.0, 1.0) * 255.0) as u8 });
    }
    Ok(output)
}
