//! Image encoding modules
use crate::{ImageFormat, Imagex, ImagexError, ImagexResult, crc32};
use image_webp::WebPEncoder;
use jpeg_encoder::Encoder;
use std::fs::File;
use std::io::Write;
use std::path::Path;
impl Imagex {
    /// Write image to file in specified format
    ///
    /// # Example
    /// ```
    /// use imagex::{Imagex, ImageFormat};
    ///
    /// let img = Imagex::new(1920, 1080);
    /// img.write("output.png", ImageFormat::Png).unwrap();
    /// ```
    pub fn write<P: AsRef<Path>>(&self, path: P, format: ImageFormat) -> ImagexResult<()> {
        match format {
            ImageFormat::Png => self.write_png(path),
            ImageFormat::Ppm => self.write_ppm(path),
            ImageFormat::Jpeg => self.write_jpeg(path),
            ImageFormat::WebP => self.write_webp(path),
            _ => Err(ImagexError::unsupported(format!("Export format not yet supported: {:?}", format))),
        }
    }
    /// Write image as JPEG file
    pub fn write_jpeg<P: AsRef<Path>>(&self, path: P) -> ImagexResult<()> {
        let file = File::create(path)?;
        let rgb_data = self.to_rgb8();
        let encoder = Encoder::new(file, 90);
        encoder.encode(&rgb_data, self.width as u16, self.height as u16, jpeg_encoder::ColorType::Rgb).map_err(|e| ImagexError::encode(format!("JPEG encode failed: {:?}", e)))?;
        Ok(())
    }
    /// Write image as PNG file
    pub fn write_png<P: AsRef<Path>>(&self, path: P) -> ImagexResult<()> {
        use miniz_oxide::deflate::compress_to_vec_zlib;
        let mut file = File::create(path)?;
        // PNG signature
        file.write_all(b"\x89PNG\r\n\x1A\n")?;
        // IHDR chunk
        let mut ihdr = [0u8; 13];
        ihdr[0..4].copy_from_slice(&self.width.to_be_bytes());
        ihdr[4..8].copy_from_slice(&self.height.to_be_bytes());
        ihdr[8] = 8; // bit depth
        ihdr[9] = 6; // color type: RGBA
        ihdr[10] = 0; // compression method
        ihdr[11] = 0; // filter method
        ihdr[12] = 0; // interlace method
        // Write IHDR chunk
        let len = (13u32).to_be_bytes();
        file.write_all(&len)?;
        file.write_all(b"IHDR")?;
        file.write_all(&ihdr)?;
        let mut crc_data = Vec::with_capacity(4 + 13);
        crc_data.extend_from_slice(b"IHDR");
        crc_data.extend_from_slice(&ihdr);
        let crc = crc32(&crc_data);
        file.write_all(&crc.to_be_bytes())?;
        // Prepare raw RGBA data - copy only valid pixels, skip stride padding
        let raw_data = self.as_raw();
        let pixel_stride = (self.width as usize) * 4;
        let buffer_stride = self.stride as usize;
        let height = self.height as usize;
        // Build filtered data with filter bytes
        let mut filtered_data = Vec::with_capacity(height * (pixel_stride + 1));
        for y in 0..height {
            // Filter byte: 0 = None (no filtering)
            filtered_data.push(0);
            // Calculate start and end positions in the buffer
            let row_start = y * buffer_stride;
            let row_end = row_start + pixel_stride;
            // Copy only the valid pixel data (skip stride padding)
            filtered_data.extend_from_slice(&raw_data[row_start..row_end]);
        }
        // Compress the filtered data with zlib (use level 6 default)
        let compressed = compress_to_vec_zlib(&filtered_data, 6);
        // Write IDAT chunk
        let len = (compressed.len() as u32).to_be_bytes();
        file.write_all(&len)?;
        file.write_all(b"IDAT")?;
        file.write_all(&compressed)?;
        // Calculate CRC for IDAT chunk (type + data)
        let mut crc_data = Vec::with_capacity(4 + compressed.len());
        crc_data.extend_from_slice(b"IDAT");
        crc_data.extend_from_slice(&compressed);
        let crc = crc32(&crc_data);
        file.write_all(&crc.to_be_bytes())?;
        // IEND chunk
        file.write_all(&0u32.to_be_bytes())?;
        file.write_all(b"IEND")?;
        file.write_all(&0xAE426082u32.to_be_bytes())?;
        Ok(())
    }
    /// Write image as lossless WebP file
    pub fn write_webp<P: AsRef<Path>>(&self, path: P) -> ImagexResult<()> {
        let file = File::create(path)?;
        let rgba_data = self.to_rgba8();
        let encoder = WebPEncoder::new(file);
        encoder.encode(&rgba_data, self.width, self.height, image_webp::ColorType::Rgba8).map_err(|e| ImagexError::encode(format!("WebP encode failed: {:?}", e)))?;
        Ok(())
    }
    /// Write image as PPM file (P6 format)
    pub fn write_ppm<P: AsRef<Path>>(&self, path: P) -> ImagexResult<()> {
        let mut file = File::create(path)?;
        writeln!(file, "P6")?;
        writeln!(file, "{} {}", self.width, self.height)?;
        writeln!(file, "255")?;
        let raw_data = self.as_raw();
        let pixel_stride = (self.width as usize) * 4;
        let buffer_stride = self.stride as usize;
        for y in 0..self.height as usize {
            let row_start = y * buffer_stride;
            let row_end = row_start + pixel_stride;
            for chunk in raw_data[row_start..row_end].chunks_exact(4) {
                file.write_all(&[chunk[0], chunk[1], chunk[2]])?;
            }
        }
        Ok(())
    }
    /// Converts to RGB8 format (drops alpha channel)
    pub fn to_rgb8(&self) -> Vec<u8> {
        let mut rgb = Vec::with_capacity((self.width * self.height * 3) as usize);
        for y in 0..self.height {
            let row_start = (y as usize) * (self.stride as usize);
            let row_end = row_start + (self.width as usize) * 4;
            for i in (row_start..row_end).step_by(4) {
                rgb.push(self.data[i]);
                rgb.push(self.data[i + 1]);
                rgb.push(self.data[i + 2]);
            }
        }
        rgb
    }
    /// Converts to compact RGBA8 buffer, stripping stride padding
    pub fn to_rgba8(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity((self.width * self.height * 4) as usize);
        let pixel_stride = (self.width as usize) * 4;
        let buffer_stride = self.stride as usize;
        let raw = self.as_raw();
        for y in 0..self.height as usize {
            let start = y * buffer_stride;
            out.extend_from_slice(&raw[start..start + pixel_stride]);
        }
        out
    }
    /// Encode image to memory buffer in specified format
    pub fn to_vec(&self, format: ImageFormat) -> ImagexResult<Vec<u8>> {
        let mut buffer = Vec::new();
        match format {
            ImageFormat::Png => self.to_png(&mut buffer)?,
            ImageFormat::Ppm => self.to_ppm(&mut buffer)?,
            ImageFormat::Jpeg => self.to_jpeg(&mut buffer)?,
            ImageFormat::WebP => self.to_webp(&mut buffer)?,
            _ => return Err(ImagexError::unsupported(format!("Export format not yet supported: {:?}", format))),
        }
        Ok(buffer)
    }
    /// Encode image as PNG to writer
    pub fn to_png<W: Write>(&self, writer: &mut W) -> ImagexResult<()> {
        use miniz_oxide::deflate::compress_to_vec_zlib;
        // PNG signature
        writer.write_all(b"\x89PNG\r\n\x1A\n")?;
        // IHDR chunk
        let mut ihdr = [0u8; 13];
        ihdr[0..4].copy_from_slice(&self.width.to_be_bytes());
        ihdr[4..8].copy_from_slice(&self.height.to_be_bytes());
        ihdr[8] = 8;
        ihdr[9] = 6;
        ihdr[10] = 0;
        ihdr[11] = 0;
        ihdr[12] = 0;
        let len = (13u32).to_be_bytes();
        writer.write_all(&len)?;
        writer.write_all(b"IHDR")?;
        writer.write_all(&ihdr)?;
        let mut crc_data = Vec::with_capacity(4 + 13);
        crc_data.extend_from_slice(b"IHDR");
        crc_data.extend_from_slice(&ihdr);
        let crc = crc32(&crc_data);
        writer.write_all(&crc.to_be_bytes())?;
        // Prepare raw RGBA data
        let raw_data = self.as_raw();
        let pixel_stride = (self.width as usize) * 4;
        let buffer_stride = self.stride as usize;
        let height = self.height as usize;
        let mut filtered_data = Vec::with_capacity(height * (pixel_stride + 1));
        for y in 0..height {
            filtered_data.push(0);
            let row_start = y * buffer_stride;
            let row_end = row_start + pixel_stride;
            filtered_data.extend_from_slice(&raw_data[row_start..row_end]);
        }
        let compressed = compress_to_vec_zlib(&filtered_data, 6);
        let len = (compressed.len() as u32).to_be_bytes();
        writer.write_all(&len)?;
        writer.write_all(b"IDAT")?;
        writer.write_all(&compressed)?;
        let mut crc_data = Vec::with_capacity(4 + compressed.len());
        crc_data.extend_from_slice(b"IDAT");
        crc_data.extend_from_slice(&compressed);
        let crc = crc32(&crc_data);
        writer.write_all(&crc.to_be_bytes())?;
        // IEND chunk
        writer.write_all(&0u32.to_be_bytes())?;
        writer.write_all(b"IEND")?;
        writer.write_all(&0xAE426082u32.to_be_bytes())?;
        Ok(())
    }
    /// Encode image as PPM to writer
    pub fn to_ppm<W: Write>(&self, writer: &mut W) -> ImagexResult<()> {
        writeln!(writer, "P6")?;
        writeln!(writer, "{} {}", self.width, self.height)?;
        writeln!(writer, "255")?;
        let raw_data = self.as_raw();
        let pixel_stride = (self.width as usize) * 4;
        let buffer_stride = self.stride as usize;
        for y in 0..self.height as usize {
            let row_start = y * buffer_stride;
            let row_end = row_start + pixel_stride;
            for chunk in raw_data[row_start..row_end].chunks_exact(4) {
                writer.write_all(&[chunk[0], chunk[1], chunk[2]])?;
            }
        }
        Ok(())
    }
    /// Encode image as JPEG to writer
    pub fn to_jpeg<W: Write>(&self, writer: &mut W) -> ImagexResult<()> {
        use jpeg_encoder::{ColorType, Encoder};
        let rgb_data = self.to_rgb8();
        let encoder = Encoder::new(writer, 90);
        encoder.encode(&rgb_data, self.width as u16, self.height as u16, ColorType::Rgb).map_err(|e| ImagexError::encode(format!("JPEG encode failed: {:?}", e)))?;
        Ok(())
    }
    /// Encode image as WebP to writer
    pub fn to_webp<W: Write>(&self, writer: &mut W) -> ImagexResult<()> {
        use image_webp::{ColorType, WebPEncoder};
        let rgba_data = self.to_rgba8();
        let encoder = WebPEncoder::new(writer);
        encoder.encode(&rgba_data, self.width, self.height, ColorType::Rgba8).map_err(|e| ImagexError::encode(format!("WebP encode failed: {:?}", e)))?;
        Ok(())
    }
}
