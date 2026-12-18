use crate::Imagex;
use image_webp::{ColorType, WebPEncoder};
use std::fs::File;
use std::path::Path;
impl Imagex {
    /// Write image as lossless WebP file
    pub fn write_webp<P: AsRef<Path>>(&self, path: P) -> std::io::Result<()> {
        let file = File::create(path)?;
        let rgba_data = self.to_rgba8();
        let mut encoder = WebPEncoder::new(file);
        encoder.encode(&rgba_data, self.width, self.height, ColorType::Rgba8).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, format!("WebP encode failed: {:?}", e)))?;
        Ok(())
    }
}
