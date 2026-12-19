use std::fmt;
/// Result type for imagex library operations.
pub type ImagexResult<T> = std::result::Result<T, ImagexError>;
/// Error type for imagex library operations.
#[derive(Debug)]
pub enum ImagexError {
    /// I/O error.
    Io(std::io::Error),
    /// Unsupported or unknown image format.
    UnsupportedFormat,
    /// Invalid or corrupted image data.
    InvalidData(String),
    /// Decoding failure.
    Decode(String),
    /// Encoding failure.
    Encode(String),
    /// Feature or format not yet supported.
    Unsupported(String),
}
impl ImagexError {
    /// Create an invalid data error.
    pub fn invalid_data(msg: impl Into<String>) -> Self {
        Self::InvalidData(msg.into())
    }
    /// Create a decode error.
    pub fn decode(msg: impl Into<String>) -> Self {
        Self::Decode(msg.into())
    }
    /// Create an encode error.
    pub fn encode(msg: impl Into<String>) -> Self {
        Self::Encode(msg.into())
    }
    /// Create an unsupported error.
    pub fn unsupported(msg: impl Into<String>) -> Self {
        Self::Unsupported(msg.into())
    }
}
impl fmt::Display for ImagexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {}", e),
            Self::UnsupportedFormat => write!(f, "Unsupported or unknown image format"),
            Self::InvalidData(msg) => write!(f, "Invalid image data: {}", msg),
            Self::Decode(msg) => write!(f, "Image decode failed: {}", msg),
            Self::Encode(msg) => write!(f, "Image encode failed: {}", msg),
            Self::Unsupported(msg) => write!(f, "Unsupported: {}", msg),
        }
    }
}
impl std::error::Error for ImagexError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}
impl From<std::io::Error> for ImagexError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<ImagexError> for std::io::Error {
    fn from(e: ImagexError) -> Self {
        match e {
            ImagexError::Io(io) => io,
            ImagexError::UnsupportedFormat => std::io::Error::new(std::io::ErrorKind::InvalidData, "Unsupported or unknown image format"),
            ImagexError::InvalidData(msg) => std::io::Error::new(std::io::ErrorKind::InvalidData, msg),
            ImagexError::Decode(msg) => std::io::Error::new(std::io::ErrorKind::InvalidData, msg),
            ImagexError::Encode(msg) => std::io::Error::new(std::io::ErrorKind::Other, msg),
            ImagexError::Unsupported(msg) => std::io::Error::new(std::io::ErrorKind::Unsupported, msg),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[rustfmt::skip]
pub enum ImageFormat {
    Unknown, Png, Jpeg, WebP, Bmp, Gif, Tiff, Ico, Avif, Ppm,
}
impl ImageFormat {
    pub fn from_path(path: &str) -> Self {
        let path = std::path::Path::new(path);
        match path.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase()) {
            Some(ext) if ext == "png" => Self::Png,
            Some(ext) if ext == "jpg" || ext == "jpeg" => Self::Jpeg,
            Some(ext) if ext == "webp" => Self::WebP,
            Some(ext) if ext == "bmp" => Self::Bmp,
            Some(ext) if ext == "gif" => Self::Gif,
            Some(ext) if ext == "tiff" || ext == "tif" => Self::Tiff,
            Some(ext) if ext == "ico" => Self::Ico,
            Some(ext) if ext == "avif" => Self::Avif,
            Some(ext) if ext == "ppm" => Self::Ppm,
            _ => Self::Unknown,
        }
    }
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::WebP => "webp",
            Self::Bmp => "bmp",
            Self::Gif => "gif",
            Self::Tiff => "tiff",
            Self::Ico => "ico",
            Self::Avif => "avif",
            Self::Ppm => "ppm",
            Self::Unknown => "",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
pub enum ColorSpace {
    Rgb, Rgba, Grayscale, GrayscaleAlpha, Cmyk, Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
pub enum PixelFormat {
    Rgb8, Rgba8, Gray8, GrayAlpha8,
}
#[derive(Debug, Clone)]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    pub format: ImageFormat,
    pub color_space: ColorSpace,
    pub bit_depth: u8,
    pub has_alpha: bool,
    pub compression: Option<String>,
}
impl ImageInfo {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, format: ImageFormat::Unknown, color_space: ColorSpace::Rgba, bit_depth: 8, has_alpha: true, compression: None }
    }
}
