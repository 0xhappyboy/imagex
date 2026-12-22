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
