//! Image decoding modules
use crate::{ColorSpace, ImageFormat, ImageInfo, Imagex, ImagexError, ImagexResult, PixelFormat, paeth_predictor};
use image_webp::WebPDecoder;
use std::fs::File;
use std::io::BufRead;
use std::io::{BufReader, Cursor, Read};
use std::path::Path;
use zune_core::colorspace::ColorSpace as ZuneColorSpace;
use zune_jpeg::JpegDecoder;
impl Imagex {
    /// Read an image from file, auto-detecting format
    ///
    /// # Example
    /// ```
    /// use imagex::Imagex;
    ///
    /// let img = Imagex::read_from_file_path("photo.png").unwrap();
    /// println!("Image info: {:?}", img.info());
    /// ```
    pub fn read_from_file_path<P: AsRef<Path>>(path: P) -> ImagexResult<Self> {
        let path = path.as_ref();
        let format = ImageFormat::from_path(path.to_str().unwrap_or(""));
        match format {
            ImageFormat::Png => Self::read_png_from_file_path(path),
            ImageFormat::Ppm => Self::read_ppm_from_file_path(path),
            ImageFormat::Jpeg => Self::read_jpeg_from_file_path(path),
            ImageFormat::WebP => Self::read_webp_from_file_path(path),
            _ => Err(ImagexError::unsupported(format!("Unsupported image format: {}", path.display()))),
        }
    }
    /// Creates a new image from a slice of RGB data
    ///
    /// # Panics
    /// Panics if `rgb_data` is shorter than `width * height * 3` bytes
    pub fn read_from_rgb8(rgb_data: &[u8], width: u32, height: u32) -> Self {
        let mut img = Self::new(width, height);
        let mut idx = 0;
        for y in 0..height {
            let row_start = (y as usize) * (img.stride as usize);
            for x in 0..width {
                let pixel_idx = row_start + (x as usize) * 4;
                img.data[pixel_idx] = rgb_data[idx];
                img.data[pixel_idx + 1] = rgb_data[idx + 1];
                img.data[pixel_idx + 2] = rgb_data[idx + 2];
                img.data[pixel_idx + 3] = 255;
                idx += 3;
            }
        }
        img
    }
    /// Creates an image buffer from raw RGBA data
    ///
    /// # Arguments
    /// * `data` - RGBA pixel data (must be at least `width * height * 4` bytes)
    /// * `width` - Image width in pixels
    /// * `height` - Image height in pixels
    ///
    /// # Panics
    /// Panics if `data` is shorter than `width * height * 4` bytes
    ///
    /// # Returns
    /// * `Imagex` - Image buffer
    pub fn read_from_raw(data: Vec<u8>, width: u32, height: u32) -> Self {
        let stride = Self::aligned_stride(width);
        let mut img = Self::new(width, height);
        // Copy data row by row (handles stride padding)
        for y in 0..height {
            let src_start = (y as usize) * (width as usize) * 4;
            let dst_start = (y as usize) * (stride as usize);
            let src_end = src_start + (width as usize) * 4;
            img.data[dst_start..dst_start + (width as usize) * 4].copy_from_slice(&data[src_start..src_end]);
        }
        img
    }
    /// read image from memory buffer, auto-detecting format
    pub fn read_from_memory(data: &[u8]) -> ImagexResult<Self> {
        if data.len() < 8 {
            return Err(ImagexError::invalid_data("Image data too small"));
        }
        // Check PNG signature
        if data.starts_with(b"\x89PNG\r\n\x1A\n") {
            return Self::read_png_from_memory(data);
        }
        // Check JPEG signature (FF D8)
        if data.starts_with(&[0xFF, 0xD8]) {
            return Self::read_jpeg_from_memory(data);
        }
        // Check WebP signature (RIFF....WEBP)
        if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
            return Self::read_webp_from_memory(data);
        }
        Err(ImagexError::unsupported("Unsupported image format in memory"))
    }
    /// Convert pixel data from various formats to RGBA8.
    ///
    /// # Arguments
    /// * `pixels` - Input pixel data
    /// * `width` - Image width in pixels
    /// * `height` - Image height in pixels
    /// * `format` - Input pixel format
    ///
    /// # Returns
    /// * `Imagex` - Image with RGBA8 pixel data
    pub(crate) fn read_from_pixels_rgba(pixels: Vec<u8>, width: u32, height: u32, format: PixelFormat) -> Imagex {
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
        Imagex::read_from_raw(rgba, width, height)
    }
    /// Read PNG from memory
    pub fn read_png_from_memory(data: &[u8]) -> ImagexResult<Self> {
        use miniz_oxide::inflate::decompress_to_vec_zlib;
        let mut pos = 8; // Skip PNG signature
        let mut width = 0u32;
        let mut height = 0u32;
        let mut bit_depth = 0u8;
        let mut color_type = 0u8;
        let mut has_alpha = false;
        let mut compressed_data = Vec::new();
        while pos + 8 <= data.len() {
            let chunk_len = u32::from_be_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
            let chunk_type = &data[pos + 4..pos + 8];
            pos += 8;
            if pos + chunk_len > data.len() {
                break;
            }
            match chunk_type {
                b"IHDR" => {
                    if chunk_len >= 13 {
                        width = u32::from_be_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
                        height = u32::from_be_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]);
                        bit_depth = data[pos + 8];
                        color_type = data[pos + 9];
                        has_alpha = color_type == 4 || color_type == 6;
                    }
                }
                b"IDAT" => {
                    compressed_data.extend_from_slice(&data[pos..pos + chunk_len]);
                }
                b"IEND" => {
                    break;
                }
                _ => {}
            }
            pos += chunk_len + 4; // Skip CRC
        }
        if compressed_data.is_empty() {
            return Err(ImagexError::invalid_data("PNG has no IDAT chunks"));
        }
        let decompressed = decompress_to_vec_zlib(&compressed_data).map_err(|e| ImagexError::invalid_data(format!("zlib decompression failed: {:?}", e)))?;
        let bytes_per_pixel = if has_alpha { 4 } else { 3 };
        let stride = (width as usize) * bytes_per_pixel;
        let expected_size = (height as usize) * (stride + 1);
        if decompressed.len() < expected_size {
            return Err(ImagexError::invalid_data(format!("Decompressed data too small: got {}, expected {}", decompressed.len(), expected_size)));
        }
        let mut raw_data = Vec::with_capacity((height as usize) * stride);
        let mut prev_row = vec![0u8; stride];
        for row in 0..height as usize {
            let filter_byte = decompressed[row * (stride + 1)];
            let start = row * (stride + 1) + 1;
            let current_row = &decompressed[start..start + stride];
            let mut decoded_row = vec![0u8; stride];
            match filter_byte {
                0 => {
                    decoded_row.copy_from_slice(current_row);
                }
                1 => {
                    for i in 0..stride {
                        let left = if i >= bytes_per_pixel { decoded_row[i - bytes_per_pixel] } else { 0 };
                        decoded_row[i] = current_row[i].wrapping_add(left);
                    }
                }
                2 => {
                    for i in 0..stride {
                        decoded_row[i] = current_row[i].wrapping_add(prev_row[i]);
                    }
                }
                3 => {
                    for i in 0..stride {
                        let left = if i >= bytes_per_pixel { decoded_row[i - bytes_per_pixel] } else { 0 };
                        let up = prev_row[i];
                        decoded_row[i] = current_row[i].wrapping_add(((left as u16 + up as u16) / 2) as u8);
                    }
                }
                4 => {
                    for i in 0..stride {
                        let left = if i >= bytes_per_pixel { decoded_row[i - bytes_per_pixel] } else { 0 };
                        let up = prev_row[i];
                        let upper_left = if i >= bytes_per_pixel { prev_row[i - bytes_per_pixel] } else { 0 };
                        let paeth = paeth_predictor(left, up, upper_left);
                        decoded_row[i] = current_row[i].wrapping_add(paeth);
                    }
                }
                _ => {
                    return Err(ImagexError::unsupported(format!("PNG filter type {} not supported", filter_byte)));
                }
            }
            raw_data.extend_from_slice(&decoded_row);
            prev_row.copy_from_slice(&decoded_row);
        }
        let pixel_data = if has_alpha {
            raw_data
        } else {
            let mut rgba = Vec::with_capacity(raw_data.len() / 3 * 4);
            for chunk in raw_data.chunks_exact(3) {
                rgba.push(chunk[0]);
                rgba.push(chunk[1]);
                rgba.push(chunk[2]);
                rgba.push(255);
            }
            rgba
        };
        let color_space = if has_alpha { ColorSpace::Rgba } else { ColorSpace::Rgb };
        let info = ImageInfo { width, height, format: ImageFormat::Png, color_space, bit_depth, has_alpha, compression: Some("DEFLATE".to_string()) };
        let mut img = Self::read_from_raw(pixel_data, width, height);
        img.info = Some(info);
        Ok(img)
    }
    /// Read JPEG from memory
    pub fn read_jpeg_from_memory(data: &[u8]) -> ImagexResult<Self> {
        use zune_jpeg::JpegDecoder;
        let cursor = Cursor::new(data);
        let mut decoder = JpegDecoder::new(cursor);
        let pixels = decoder.decode().map_err(|e| ImagexError::decode(format!("JPEG decode failed: {:?}", e)))?;
        let (width, height) = decoder.dimensions().ok_or_else(|| ImagexError::invalid_data("JPEG decoder did not provide dimensions"))?;
        let width = width as u32;
        let height = height as u32;
        let output_colorspace = decoder.output_colorspace().ok_or_else(|| ImagexError::invalid_data("JPEG decoder did not provide output colorspace"))?;
        let (normalized, pixel_format) = match output_colorspace {
            zune_core::colorspace::ColorSpace::RGB => (pixels, PixelFormat::Rgb8),
            zune_core::colorspace::ColorSpace::Luma => (pixels, PixelFormat::Gray8),
            zune_core::colorspace::ColorSpace::RGBA => {
                let mut rgb = Vec::with_capacity((width as usize) * (height as usize) * 3);
                for chunk in pixels.chunks_exact(4) {
                    rgb.push(chunk[0]);
                    rgb.push(chunk[1]);
                    rgb.push(chunk[2]);
                }
                (rgb, PixelFormat::Rgb8)
            }
            zune_core::colorspace::ColorSpace::CMYK => {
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
        let mut out = Self::read_from_pixels_rgba(normalized, width, height, pixel_format);
        out.info = Some(ImageInfo { width, height, format: ImageFormat::Jpeg, color_space, bit_depth: 8, has_alpha, compression: Some("JPEG".to_string()) });
        Ok(out)
    }
    /// Read WebP from memory
    pub fn read_webp_from_memory(data: &[u8]) -> ImagexResult<Self> {
        use image_webp::WebPDecoder;
        let cursor = Cursor::new(data);
        let mut decoder = WebPDecoder::new(cursor).map_err(|e| ImagexError::decode(format!("WebP decoder init failed: {:?}", e)))?;
        let (width, height) = decoder.dimensions();
        let has_alpha = decoder.has_alpha();
        let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
        decoder.read_image(&mut rgba).map_err(|e| ImagexError::decode(format!("WebP decode failed: {:?}", e)))?;
        let color_space = if has_alpha { ColorSpace::Rgba } else { ColorSpace::Rgb };
        let mut out = Self::read_from_pixels_rgba(rgba, width, height, PixelFormat::Rgba8);
        out.info = Some(ImageInfo { width, height, format: ImageFormat::WebP, color_space, bit_depth: 8, has_alpha, compression: Some("WebP".to_string()) });
        Ok(out)
    }
    /// Read a JPEG image from file
    pub fn read_jpeg_from_file_path<P: AsRef<Path>>(path: P) -> ImagexResult<Self> {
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
        let mut out = Self::read_from_pixels_rgba(normalized, width, height, pixel_format);
        out.info = Some(ImageInfo { width, height, format: ImageFormat::Jpeg, color_space, bit_depth: 8, has_alpha, compression: Some("JPEG".to_string()) });
        Ok(out)
    }
    /// Read a PNG image from file
    pub fn read_png_from_file_path<P: AsRef<Path>>(path: P) -> ImagexResult<Self> {
        use miniz_oxide::inflate::decompress_to_vec_zlib;
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        // PNG signature: 89 50 4E 47 0D 0A 1A 0A
        let mut signature = [0u8; 8];
        reader.read_exact(&mut signature)?;
        if &signature != b"\x89PNG\r\n\x1A\n" {
            return Err(ImagexError::invalid_data("Invalid PNG signature"));
        }
        let mut width = 0u32;
        let mut height = 0u32;
        let mut bit_depth = 0u8;
        let mut color_type = 0u8;
        let mut has_alpha = false;
        let mut compressed_data = Vec::new();
        // Read chunks
        loop {
            let mut len_buf = [0u8; 4];
            if reader.read_exact(&mut len_buf).is_err() {
                break;
            }
            let chunk_len = u32::from_be_bytes(len_buf);
            let mut chunk_type = [0u8; 4];
            reader.read_exact(&mut chunk_type)?;
            let chunk_type_str = std::str::from_utf8(&chunk_type).unwrap_or("????");
            match chunk_type_str {
                "IHDR" => {
                    let mut ihdr = [0u8; 13];
                    reader.read_exact(&mut ihdr)?;
                    width = u32::from_be_bytes([ihdr[0], ihdr[1], ihdr[2], ihdr[3]]);
                    height = u32::from_be_bytes([ihdr[4], ihdr[5], ihdr[6], ihdr[7]]);
                    bit_depth = ihdr[8];
                    color_type = ihdr[9];
                    has_alpha = color_type == 4 || color_type == 6;
                }
                "IDAT" => {
                    let mut data = vec![0u8; chunk_len as usize];
                    reader.read_exact(&mut data)?;
                    compressed_data.extend(data);
                }
                "IEND" => {
                    break;
                }
                _ => {
                    let mut skip = vec![0u8; chunk_len as usize];
                    reader.read_exact(&mut skip)?;
                }
            }
            let mut crc = [0u8; 4];
            reader.read_exact(&mut crc)?;
        }
        if compressed_data.is_empty() {
            return Err(ImagexError::invalid_data("PNG has no IDAT chunks"));
        }
        // Decompress zlib data using miniz_oxide
        let decompressed = decompress_to_vec_zlib(&compressed_data).map_err(|e| ImagexError::invalid_data(format!("zlib decompression failed: {:?}", e)))?;
        // PNG filter decoding
        let bytes_per_pixel = if has_alpha { 4 } else { 3 };
        let stride = (width as usize) * bytes_per_pixel;
        let expected_size = (height as usize) * (stride + 1); // +1 for filter byte per row
        if decompressed.len() < expected_size {
            return Err(ImagexError::invalid_data(format!("Decompressed data too small: got {}, expected {}", decompressed.len(), expected_size)));
        }
        // Apply PNG filters
        let mut raw_data = Vec::with_capacity((height as usize) * stride);
        let mut prev_row = vec![0u8; stride];
        for row in 0..height as usize {
            let filter_byte = decompressed[row * (stride + 1)];
            let start = row * (stride + 1) + 1;
            let current_row = &decompressed[start..start + stride];
            let mut decoded_row = vec![0u8; stride];
            match filter_byte {
                0 => {
                    decoded_row.copy_from_slice(current_row);
                }
                1 => {
                    for i in 0..stride {
                        let left = if i >= bytes_per_pixel { decoded_row[i - bytes_per_pixel] } else { 0 };
                        decoded_row[i] = current_row[i].wrapping_add(left);
                    }
                }
                2 => {
                    for i in 0..stride {
                        decoded_row[i] = current_row[i].wrapping_add(prev_row[i]);
                    }
                }
                3 => {
                    for i in 0..stride {
                        let left = if i >= bytes_per_pixel { decoded_row[i - bytes_per_pixel] } else { 0 };
                        let up = prev_row[i];
                        decoded_row[i] = current_row[i].wrapping_add(((left as u16 + up as u16) / 2) as u8);
                    }
                }
                4 => {
                    for i in 0..stride {
                        let left = if i >= bytes_per_pixel { decoded_row[i - bytes_per_pixel] } else { 0 };
                        let up = prev_row[i];
                        let upper_left = if i >= bytes_per_pixel { prev_row[i - bytes_per_pixel] } else { 0 };
                        let paeth = paeth_predictor(left, up, upper_left);
                        decoded_row[i] = current_row[i].wrapping_add(paeth);
                    }
                }
                _ => {
                    return Err(ImagexError::unsupported(format!("PNG filter type {} not supported", filter_byte)));
                }
            }
            raw_data.extend_from_slice(&decoded_row);
            prev_row.copy_from_slice(&decoded_row);
        }
        // Convert to RGBA if needed
        let pixel_data = if has_alpha {
            raw_data
        } else {
            let mut rgba = Vec::with_capacity(raw_data.len() / 3 * 4);
            for chunk in raw_data.chunks_exact(3) {
                rgba.push(chunk[0]);
                rgba.push(chunk[1]);
                rgba.push(chunk[2]);
                rgba.push(255);
            }
            rgba
        };
        let color_space = if has_alpha { ColorSpace::Rgba } else { ColorSpace::Rgb };
        let info = ImageInfo { width, height, format: ImageFormat::Png, color_space, bit_depth, has_alpha, compression: Some("DEFLATE".to_string()) };
        let mut img = Self::read_from_raw(pixel_data, width, height);
        img.info = Some(info);
        Ok(img)
    }
    /// Read a PPM image from file (P6 binary format)
    pub fn read_ppm_from_file_path<P: AsRef<Path>>(path: P) -> ImagexResult<Self> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        // Read magic number
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let magic = line.trim();
        if magic != "P6" {
            return Err(ImagexError::invalid_data(format!("Only P6 format is supported, got: {}", magic)));
        }
        // Skip comments
        let mut line = String::new();
        loop {
            line.clear();
            reader.read_line(&mut line)?;
            if !line.starts_with('#') {
                break;
            }
        }
        // Read dimensions
        let dims: Vec<&str> = line.trim().split_whitespace().collect();
        if dims.len() < 2 {
            return Err(ImagexError::invalid_data("Invalid PPM header: missing width/height"));
        }
        let width: u32 = dims[0].parse().map_err(|_| ImagexError::invalid_data("Invalid width"))?;
        let height: u32 = dims[1].parse().map_err(|_| ImagexError::invalid_data("Invalid height"))?;
        // Read max value
        let mut max_val = String::new();
        reader.read_line(&mut max_val)?;
        let _max: u32 = max_val.trim().parse().map_err(|_| ImagexError::invalid_data("Invalid max color value"))?;
        // Read pixel data
        let pixel_count = (width * height) as usize;
        let mut rgb_data = vec![0u8; pixel_count * 3];
        reader.read_exact(&mut rgb_data)?;
        let info = ImageInfo { width, height, format: ImageFormat::Ppm, color_space: ColorSpace::Rgb, bit_depth: 8, has_alpha: false, compression: None };
        let mut img = Self::read_from_rgb8(&rgb_data, width, height);
        img.info = Some(info);
        Ok(img)
    }
    /// Read a WebP image from file (lossy or lossless)
    pub fn read_webp_from_file_path<P: AsRef<Path>>(path: P) -> ImagexResult<Self> {
        let file = File::open(path)?;
        let mut decoder = WebPDecoder::new(BufReader::new(file)).map_err(|e| ImagexError::decode(format!("WebP decoder init failed: {:?}", e)))?;
        let (width, height) = decoder.dimensions();
        let has_alpha = decoder.has_alpha();
        let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
        decoder.read_image(&mut rgba).map_err(|e| ImagexError::decode(format!("WebP decode failed: {:?}", e)))?;
        let color_space = if has_alpha { ColorSpace::Rgba } else { ColorSpace::Rgb };
        let mut out = Self::read_from_pixels_rgba(rgba, width, height, PixelFormat::Rgba8);
        out.info = Some(ImageInfo { width, height, format: ImageFormat::WebP, color_space, bit_depth: 8, has_alpha, compression: Some("WebP".to_string()) });
        Ok(out)
    }
}
