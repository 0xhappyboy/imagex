use crate::decode::from_pixels_rgba;
use crate::{ColorSpace, ImageFormat, ImageInfo, Imagex, PixelFormat};
use jpeg_decoder::{Decoder, PixelFormat as JpegPixelFormat};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
impl Imagex {
    /// Read a JPEG image from file
    pub fn read_jpeg<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let file = File::open(path)?;
        let mut decoder = Decoder::new(BufReader::new(file));
        let pixels = decoder.decode().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("JPEG decode failed: {:?}", e)))?;
        let info = decoder.info().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "JPEG decoder did not provide image info"))?;
        let width = info.width as u32;
        let height = info.height as u32;
        let (normalized, pixel_format) = match info.pixel_format {
            JpegPixelFormat::RGB24 => (pixels, PixelFormat::Rgb8),
            JpegPixelFormat::L8 => (pixels, PixelFormat::Gray8),
            JpegPixelFormat::L16 => {
                let gray8: Vec<u8> = pixels.chunks_exact(2).map(|c| c[0]).collect();
                (gray8, PixelFormat::Gray8)
            }
            JpegPixelFormat::CMYK32 => {
                let mut rgb = Vec::with_capacity((width as usize) * (height as usize) * 3);
                for c in pixels.chunks_exact(4) {
                    let k = c[3] as f32 / 255.0;
                    rgb.push(((1.0 - c[0] as f32 / 255.0) * (1.0 - k) * 255.0) as u8);
                    rgb.push(((1.0 - c[1] as f32 / 255.0) * (1.0 - k) * 255.0) as u8);
                    rgb.push(((1.0 - c[2] as f32 / 255.0) * (1.0 - k) * 255.0) as u8);
                }
                (rgb, PixelFormat::Rgb8)
            }
        };
        let has_alpha = false;
        let color_space = ColorSpace::Rgb;
        let mut out = from_pixels_rgba(normalized, width, height, pixel_format);
        out.info = Some(ImageInfo { width, height, format: ImageFormat::Jpeg, color_space, bit_depth: 8, has_alpha, compression: Some("JPEG".to_string()) });
        Ok(out)
    }
}
