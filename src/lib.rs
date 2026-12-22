//! imagex - A high-performance image processing library.
//!
//! # Example
//! ```
//! use imagex::Imagex;
//!
//! let mut img = Imagex::new(1920, 1080);
//! img.fill(&imagex::Rgba::new(255, 0, 0, 255));
//! assert_eq!(img.width(), 1920);
//! assert_eq!(img.height(), 1080);
//! ```
pub mod filters;
pub mod io;
pub mod pixel;
pub mod rgb;
pub mod rgba;
pub mod simd;
pub mod two_d;
pub mod types;
pub mod utils;
pub use filters::*;
pub use io::*;
pub use pixel::*;
pub use rgb::*;
pub use rgba::*;
use std::{marker::PhantomData, path::Path};
pub use two_d::*;
pub use types::*;
pub use utils::*;
/// Optimized image buffer for video processing workflows.
///
/// # Memory Layout
/// ```
/// width = 4, height = 3, stride = 16 (aligned)
///
/// [R,G,B,A] [R,G,B,A] [R,G,B,A] [R,G,B,A] = row 0
/// [R,G,B,A] [R,G,B,A] [R,G,B,A] [R,G,B,A] = row 1
/// [R,G,B,A] [R,G,B,A] [R,G,B,A] [R,G,B,A] = row 2
/// ```
#[derive(Debug, Clone)]
pub struct Imagex {
    /// Pixel data in RGBA order (4 bytes per pixel, row-major)
    data: Vec<u8>,
    /// Image width in pixels
    width: u32,
    /// Image height in pixels
    height: u32,
    /// Number of bytes per row (width * 4, may include padding)
    stride: u32,
    /// Image metadata (populated when loaded from file)
    pub info: Option<ImageInfo>,
}
impl Imagex {
    /// Creates a new image buffer with default stride alignment (16 bytes)
    ///
    /// # Arguments
    /// * `width` - Image width in pixels
    /// * `height` - Image height in pixels
    ///
    /// # Returns
    /// * `Imagex` - Allocated image buffer with aligned stride
    ///
    /// # Performance
    /// - Allocates `(height * stride)` bytes
    /// - Stride is aligned to 16 bytes for SIMD optimization
    pub fn new(width: u32, height: u32) -> Self {
        let stride = Self::aligned_stride(width);
        let size = (height as usize) * (stride as usize);
        Self { data: vec![0; size], width, height, stride, info: None }
    }
    /// Creates a new image buffer with custom stride alignment
    ///
    /// # Arguments
    /// * `width` - Image width in pixels
    /// * `height` - Image height in pixels
    /// * `align` - Byte alignment for stride (must be power of 2)
    ///
    /// # Returns
    /// * `Imagex` - Allocated image buffer with aligned stride
    pub fn new_aligned(width: u32, height: u32, align: usize) -> Self {
        let bytes_per_row = (width as usize) * 4;
        let stride = ((bytes_per_row + align - 1) / align) * align;
        let size = (height as usize) * stride;
        Self { data: vec![0; size], width, height, stride: stride as u32, info: None }
    }
    /// Creates an image from a fill color
    ///
    /// # Arguments
    /// * `width` - Image width in pixels
    /// * `height` - Image height in pixels
    /// * `color` - Fill color
    ///
    /// # Returns
    /// * `Imagex` - Image filled with the specified color
    pub fn filled(width: u32, height: u32, color: &Rgba) -> Self {
        let mut img = Self::new(width, height);
        img.fill(color);
        img
    }
    /// Returns the width of the image
    #[inline]
    pub fn width(&self) -> u32 {
        self.width
    }
    /// Returns the height of the image
    #[inline]
    pub fn height(&self) -> u32 {
        self.height
    }
    /// Returns the stride (bytes per row)
    #[inline]
    pub fn stride(&self) -> u32 {
        self.stride
    }
    /// Returns the total number of pixels
    #[inline]
    pub fn pixel_count(&self) -> u32 {
        self.width * self.height
    }
    /// Returns the total size of the buffer in bytes
    #[inline]
    pub fn buffer_size(&self) -> usize {
        self.data.len()
    }
    /// Returns a raw reference to the underlying data
    #[inline]
    pub fn as_raw(&self) -> &[u8] {
        &self.data
    }
    /// Returns a raw mutable reference to the underlying data
    #[inline]
    pub fn as_raw_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }
    /// Gets a pixel at (x, y)
    ///
    /// # Panics
    /// Panics if `x >= width` or `y >= height`
    #[inline]
    pub fn get_pixel(&self, x: u32, y: u32) -> Rgba {
        let idx = (y as usize) * (self.stride as usize) + (x as usize) * 4;
        Rgba { r: self.data[idx], g: self.data[idx + 1], b: self.data[idx + 2], a: self.data[idx + 3] }
    }
    /// Gets a pixel at (x, y) without bounds checking
    ///
    /// # Safety
    /// Caller must ensure `x < width` and `y < height`
    #[inline]
    pub unsafe fn get_pixel_unchecked(&self, x: u32, y: u32) -> Rgba {
        let idx = (y as usize) * (self.stride as usize) + (x as usize) * 4;
        unsafe { Rgba { r: *self.data.get_unchecked(idx), g: *self.data.get_unchecked(idx + 1), b: *self.data.get_unchecked(idx + 2), a: *self.data.get_unchecked(idx + 3) } }
    }
    /// Sets a pixel at (x, y)
    ///
    /// # Panics
    /// Panics if `x >= width` or `y >= height`
    #[inline]
    pub fn set_pixel(&mut self, x: u32, y: u32, pixel: Rgba) {
        let idx = (y as usize) * (self.stride as usize) + (x as usize) * 4;
        self.data[idx] = pixel.r;
        self.data[idx + 1] = pixel.g;
        self.data[idx + 2] = pixel.b;
        self.data[idx + 3] = pixel.a;
    }
    /// Sets a pixel at (x, y) without bounds checking
    ///
    /// # Safety
    /// Caller must ensure `x < width` and `y < height`
    #[inline]
    pub unsafe fn set_pixel_unchecked(&mut self, x: u32, y: u32, pixel: Rgba) {
        let idx = (y as usize) * (self.stride as usize) + (x as usize) * 4;
        unsafe {
            *self.data.get_unchecked_mut(idx) = pixel.r;
            *self.data.get_unchecked_mut(idx + 1) = pixel.g;
            *self.data.get_unchecked_mut(idx + 2) = pixel.b;
            *self.data.get_unchecked_mut(idx + 3) = pixel.a;
        }
    }
    /// Gets a mutable reference to a pixel at (x, y)
    ///
    /// # Panics
    /// Panics if `x >= width` or `y >= height`
    #[inline]
    pub fn get_pixel_mut(&mut self, x: u32, y: u32) -> PixelRefMut<'_> {
        let idx = (y as usize) * (self.stride as usize) + (x as usize) * 4;
        let ptr = self.data.as_mut_ptr();
        unsafe { PixelRefMut { r: &mut *ptr.add(idx), g: &mut *ptr.add(idx + 1), b: &mut *ptr.add(idx + 2), a: &mut *ptr.add(idx + 3) } }
    }
    /// Gets a reference to a row of pixels
    ///
    /// # Panics
    /// Panics if `y >= height`
    #[inline]
    pub fn row(&self, y: u32) -> &[u8] {
        let start = (y as usize) * (self.stride as usize);
        let end = start + (self.width as usize) * 4;
        &self.data[start..end]
    }
    /// Gets a mutable reference to a row of pixels
    ///
    /// # Panics
    /// Panics if `y >= height`
    #[inline]
    pub fn row_mut(&mut self, y: u32) -> &mut [u8] {
        let start = (y as usize) * (self.stride as usize);
        let end = start + (self.width as usize) * 4;
        &mut self.data[start..end]
    }
    /// Fills the entire image with a color
    pub fn fill(&mut self, color: &Rgba) {
        let pixel = [color.r, color.g, color.b, color.a];
        for row in 0..self.height {
            let start = (row as usize) * (self.stride as usize);
            let end = start + (self.width as usize) * 4;
            for chunk in self.data[start..end].chunks_exact_mut(4) {
                chunk.copy_from_slice(&pixel);
            }
        }
    }
    /// Clears the image to black (0,0,0,255)
    pub fn clear(&mut self) {
        self.fill(&Rgba::black_opaque());
    }
    /// Returns an iterator over all pixels
    pub fn pixels(&self) -> PixelIter<'_> {
        PixelIter { data: &self.data, stride: self.stride as usize, width: self.width as usize, height: self.height as usize, x: 0, y: 0, idx: 0 }
    }
    /// Returns a mutable iterator over all pixels
    pub fn pixels_mut(&mut self) -> PixelIterMut<'_> {
        let ptr = self.data.as_mut_ptr();
        PixelIterMut { ptr, stride: self.stride as usize, width: self.width as usize, height: self.height as usize, x: 0, y: 0, idx: 0, _marker: PhantomData }
    }
    /// Calculates the aligned stride (multiple of 16 for SIMD)
    #[inline]
    fn aligned_stride(width: u32) -> u32 {
        let bytes = (width as usize) * 4;
        ((bytes + 15) / 16 * 16) as u32
    }
    /// Checks if the image is empty
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }
    /// Adjusts brightness by adding a delta to each channel
    pub fn adjust_brightness(&mut self, delta: i16) {
        crate::simd::adjust_brightness(&mut self.data, self.width, self.height, self.stride, delta);
    }
    /// Adjusts contrast by scaling around mid-gray
    pub fn adjust_contrast(&mut self, factor: f32) {
        crate::simd::adjust_contrast(&mut self.data, self.width, self.height, self.stride, factor);
    }
    /// Inverts all colors
    pub fn invert(&mut self) {
        crate::simd::invert(&mut self.data, self.width, self.height, self.stride);
    }
    /// Converts to grayscale using luminance weights
    pub fn to_grayscale(&self) -> Self {
        let mut out = Self::new(self.width, self.height);
        crate::simd::to_grayscale(&self.data, &mut out.data, self.width, self.height, self.stride, out.stride);
        out
    }
    /// Alpha blends with another image
    pub fn alpha_blend(&mut self, other: &Imagex) {
        let min_width = self.width.min(other.width);
        let min_height = self.height.min(other.height);
        crate::simd::alpha_blend(&mut self.data, &other.data, min_width, min_height, self.stride, other.stride);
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
impl Default for Imagex {
    fn default() -> Self {
        Self::new(1, 1)
    }
}
