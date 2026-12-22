<h1 align="center">
    Imagex
</h1>
<h4 align="center">
基于 Rust 的图像处理库, 提供统一的图像编解码接口与像素级操作能力, 采用 SIMD 优化的内存布局, 支持多格式扩展.
</h4>
<p align="center">
  <a href="https://github.com/0xhappyboy/imagex/LICENSE"><img src="https://img.shields.io/badge/Apache2.0-d1d1f6.svg?style=flat&labelColor=1C2C2E&color=BEC5C9&logo=googledocs&label=license&logoColor=BEC5C9" alt="License"></a>
</p>
<p align="center">
<a href="./README_zh-CN.md">简体中文</a> | <a href="./README.md">English</a>
</p>

## 快速开始

```toml
[dependencies]
imagex = "0.1"
```

## 基础用法

```rust
use imagex::{Imagex, Rgba, ImageFormat};
// 创建并填充
let mut img = Imagex::new(1920, 1080);
img.fill(&Rgba::new(255, 0, 0, 255));
// 从文件读取 (自动识别格式)
let img = Imagex::from_file_path("photo.png")?;
// 像素访问
let pixel = img.get_pixel(100, 100);
img.set_pixel(0, 0, Rgba::white_opaque());
// 写入文件
img.write("output.jpg", ImageFormat::Jpeg)?;
```

## 性能特性

```rust
// SIMD 操作 (自动向量化)
img.adjust_brightness(20);
img.adjust_contrast(1.2);
img.invert();
let gray = img.to_grayscale();
// GPU 加速 (自动回退 CPU)
let filtered = img.apply_filter(&FilterPreset::Neon.params());
```
