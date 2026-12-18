use crate::decode::from_pixels_rgba;
use crate::{ColorSpace, ImageFormat, ImageInfo, Imagex, PixelFormat};
use image_webp::WebPDecoder;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
impl Imagex {
    /// Read a WebP image from file (lossy or lossless)
    pub fn read_webp<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let file = File::open(path)?;
        let mut decoder = WebPDecoder::new(BufReader::new(file)).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("WebP decoder init failed: {:?}", e)))?;
        let (width, height) = decoder.dimensions();
        let has_alpha = decoder.has_alpha();
        let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
        decoder.read_image(&mut rgba).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("WebP decode failed: {:?}", e)))?;
        let color_space = if has_alpha { ColorSpace::Rgba } else { ColorSpace::Rgb };
        let mut out = from_pixels_rgba(rgba, width, height, PixelFormat::Rgba8);
        out.info = Some(ImageInfo { width, height, format: ImageFormat::WebP, color_space, bit_depth: 8, has_alpha, compression: Some("WebP".to_string()) });
        Ok(out)
    }
}
