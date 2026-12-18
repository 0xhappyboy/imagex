//! Image decoding modules
pub mod jpeg;
pub mod png;
pub mod ppm;
pub mod webp;
use crate::{ColorSpace, ImageFormat, ImageInfo, Imagex, PixelFormat};
use std::path::Path;
pub(crate) fn from_pixels_rgba(pixels: Vec<u8>, width: u32, height: u32, format: PixelFormat) -> Imagex {
    let rgba = match format {
        PixelFormat::Rgba8 => pixels,
        PixelFormat::Rgb8 => {
            let mut out = Vec::with_capacity((width as usize) * (height as usize) * 4);
            for chunk in pixels.chunks_exact(3) {
                out.push(chunk[0]);
                out.push(chunk[1]);
                out.push(chunk[2]);
                out.push(255);
            }
            out
        }
        PixelFormat::Gray8 => {
            let mut out = Vec::with_capacity((width as usize) * (height as usize) * 4);
            for &l in &pixels {
                out.push(l);
                out.push(l);
                out.push(l);
                out.push(255);
            }
            out
        }
        PixelFormat::GrayAlpha8 => {
            let mut out = Vec::with_capacity((width as usize) * (height as usize) * 4);
            for chunk in pixels.chunks_exact(2) {
                out.push(chunk[0]);
                out.push(chunk[0]);
                out.push(chunk[0]);
                out.push(chunk[1]);
            }
            out
        }
    };
    Imagex::from_raw(rgba, width, height)
}
impl Imagex {
    /// Read an image from file, auto-detecting format
    ///
    /// # Example
    /// ```
    /// use imagex::Imagex;
    ///
    /// let img = Imagex::read("photo.png").unwrap();
    /// println!("Image info: {:?}", img.info());
    /// ```
    pub fn read<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let path = path.as_ref();
        let format = ImageFormat::from_path(path.to_str().unwrap_or(""));
        match format {
            ImageFormat::Png => Self::read_png(path),
            ImageFormat::Ppm => Self::read_ppm(path),
            ImageFormat::Jpeg => Self::read_jpeg(path),
            ImageFormat::WebP => Self::read_webp(path),
            _ => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Unsupported image format: {}", path.display()))),
        }
    }
    /// Get image metadata
    pub fn info(&self) -> Option<&ImageInfo> {
        self.info.as_ref()
    }
    /// Get image format
    pub fn format(&self) -> Option<ImageFormat> {
        self.info.as_ref().map(|info| info.format)
    }
    /// Check if image has alpha channel
    pub fn has_alpha(&self) -> bool {
        self.info.as_ref().map_or(false, |info| info.has_alpha)
    }
}
