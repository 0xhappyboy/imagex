<h1 align="center">
    Imagex
</h1>
<h4 align="center">
A image processing library in Rust, providing unified image codec interfaces and pixel-level operations, with SIMD-optimized memory layout and multi-format extension support.
</h4>
<p align="center">
  <a href="https://github.com/0xhappyboy/imagex/LICENSE"><img src="https://img.shields.io/badge/Apache2.0-d1d1f6.svg?style=flat&labelColor=1C2C2E&color=BEC5C9&logo=googledocs&label=license&logoColor=BEC5C9" alt="License"></a>
</p>
<p align="center">
<a href="./README_zh-CN.md">简体中文</a> | <a href="./README.md">English</a>
</p>

## Quick Start

```toml
[dependencies]
imagex = "0.1"
```

## Basic Usage

```rust
use imagex::{Imagex, Rgba, ImageFormat};
// Create and fill
let mut img = Imagex::new(1920, 1080);
img.fill(&Rgba::new(255, 0, 0, 255));
// Read from file (auto-detect format)
let img = Imagex::from_file_path("photo.png")?;
// Pixel access
let pixel = img.get_pixel(100, 100);
img.set_pixel(0, 0, Rgba::white_opaque());
// Write to file
img.write("output.jpg", ImageFormat::Jpeg)?;
```

### IO

```rust
// From file (auto-detect format)
let img = Imagex::read_from_file_path("photo.png")?;
// From file by format
let img = Imagex::read_png_from_file_path("photo.png")?;
let img = Imagex::read_jpeg_from_file_path("photo.jpg")?;
let img = Imagex::read_webp_from_file_path("photo.webp")?;
let img = Imagex::read_ppm_from_file_path("photo.ppm")?;
// From memory (auto-detect format)
let img = Imagex::read_from_memory(&bytes)?;
// From memory by format
let img = Imagex::read_png_from_memory(&bytes)?;
let img = Imagex::read_jpeg_from_memory(&bytes)?;
let img = Imagex::read_webp_from_memory(&bytes)?;
// From raw pixel data
let img = Imagex::read_from_rgb8(&rgb_data, 1920, 1080);
let img = Imagex::read_from_raw(rgba_data, 1920, 1080);
// To file by format
img.write("output.png", ImageFormat::Png)?;
img.write("output.jpg", ImageFormat::Jpeg)?;
img.write("output.webp", ImageFormat::WebP)?;
img.write("output.ppm", ImageFormat::Ppm)?;
// To file by format (convenience)
img.write_png("output.png")?;
img.write_jpeg("output.jpg")?;
img.write_webp("output.webp")?;
img.write_ppm("output.ppm")?;
// Encode to Vec
let png_bytes = img.to_vec(ImageFormat::Png)?;
let jpg_bytes = img.to_vec(ImageFormat::Jpeg)?;
let webp_bytes = img.to_vec(ImageFormat::WebP)?;
let ppm_bytes = img.to_vec(ImageFormat::Ppm)?;
// Encode to any writer
let mut buffer = Vec::new();
img.to_png(&mut buffer)?;
img.to_jpeg(&mut buffer)?;
img.to_webp(&mut buffer)?;
img.to_ppm(&mut buffer)?;
// Export raw pixel data
let rgb = img.to_rgb8();
let rgba = img.to_rgba8();
```

## Performance Features

```rust
// SIMD operations (auto-vectorized)
img.adjust_brightness(20);
img.adjust_contrast(1.2);
img.invert();
let gray = img.to_grayscale();
// GPU acceleration (automatic fallback to CPU)
let filtered = img.apply_filter(&FilterPreset::Neon.params());
```
