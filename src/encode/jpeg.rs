use crate::Imagex;
use jpeg_encoder::{ColorType, Encoder};
use std::fs::File;
use std::path::Path;
impl Imagex {
    /// Write image as JPEG file
    pub fn write_jpeg<P: AsRef<Path>>(&self, path: P) -> std::io::Result<()> {
        let file = File::create(path)?;
        let rgb_data = self.to_rgb8();
        let encoder = Encoder::new(file, 90);
        encoder.encode(&rgb_data, self.width as u16, self.height as u16, ColorType::Rgb).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, format!("JPEG encode failed: {:?}", e)))?;
        Ok(())
    }
}
