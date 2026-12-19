use crate::decode::from_pixels_rgba;
use crate::{ColorSpace, ImageFormat, ImageInfo, Imagex, ImagexError, ImagexResult, PixelFormat};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use zune_core::colorspace::ColorSpace as ZuneColorSpace;
use zune_jpeg::JpegDecoder;
impl Imagex {
    /// Read a JPEG image from file
    pub fn read_jpeg<P: AsRef<Path>>(path: P) -> ImagexResult<Self> {
        let file = File::open(path)?;
        let mut decoder = JpegDecoder::new(BufReader::new(file));
        let pixels = decoder.decode().map_err(|e| ImagexError::decode(format!("JPEG decode failed: {:?}", e)))?;
        let (width, height) = decoder.dimensions().ok_or_else(|| ImagexError::invalid_data("JPEG decoder did not provide dimensions"))?;
        let width = width as u32;
        let height = height as u32;
        let output_colorspace = decoder.output_colorspace().ok_or_else(|| ImagexError::invalid_data("JPEG decoder did not provide output colorspace"))?;
        let (normalized, pixel_format) = match output_colorspace {
            ZuneColorSpace::RGB => (pixels, PixelFormat::Rgb8),
            ZuneColorSpace::Luma => (pixels, PixelFormat::Gray8),
            ZuneColorSpace::RGBA => {
                let mut rgb = Vec::with_capacity((width as usize) * (height as usize) * 3);
                for chunk in pixels.chunks_exact(4) {
                    rgb.push(chunk[0]);
                    rgb.push(chunk[1]);
                    rgb.push(chunk[2]);
                }
                (rgb, PixelFormat::Rgb8)
            }
            ZuneColorSpace::CMYK => {
                let mut rgb = Vec::with_capacity((width as usize) * (height as usize) * 3);
                for c in pixels.chunks_exact(4) {
                    let k = c[3] as f32 / 255.0;
                    rgb.push(((1.0 - c[0] as f32 / 255.0) * (1.0 - k) * 255.0) as u8);
                    rgb.push(((1.0 - c[1] as f32 / 255.0) * (1.0 - k) * 255.0) as u8);
                    rgb.push(((1.0 - c[2] as f32 / 255.0) * (1.0 - k) * 255.0) as u8);
                }
                (rgb, PixelFormat::Rgb8)
            }
            other => {
                return Err(ImagexError::invalid_data(format!("Unsupported JPEG output colorspace: {:?}", other)));
            }
        };
        let has_alpha = false;
        let color_space = ColorSpace::Rgb;
        let mut out = from_pixels_rgba(normalized, width, height, pixel_format);
        out.info = Some(ImageInfo { width, height, format: ImageFormat::Jpeg, color_space, bit_depth: 8, has_alpha, compression: Some("JPEG".to_string()) });
        Ok(out)
    }
}
