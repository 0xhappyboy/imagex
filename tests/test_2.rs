#[cfg(test)]
mod tests {
    use imagex::{ImageFormat, Imagex, Rgba};
    use std::path::Path;
    use std::time::Instant;
    #[test]
    fn test_jpeg_webp_roundtrip() {
        let src_png = "C:\\Users\\admin\\Downloads\\a (2).png";
        if !Path::new(src_png).exists() {
            eprintln!("Skipping test: source file not found -> {}", src_png);
            return;
        }
        let img = Imagex::read_from_file_path(src_png).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let out_dir = "C:\\Users\\admin\\Downloads\\output-img";
        std::fs::create_dir_all(out_dir).unwrap();
        // JPEG
        let jpeg_path = format!("{}\\test2.jpg", out_dir);
        let start = Instant::now();
        img.write(&jpeg_path, ImageFormat::Jpeg).unwrap();
        let jpeg_encode = start.elapsed();
        let jpeg_meta = std::fs::metadata(&jpeg_path).unwrap();
        println!("\nJPEG exported: {}", jpeg_path);
        println!("   JPEG size: {} bytes", jpeg_meta.len());
        println!("   JPEG encode: {:.2}ms", jpeg_encode.as_secs_f64() * 1000.0);
        let start = Instant::now();
        let jpeg_rt = Imagex::read_from_file_path(&jpeg_path).unwrap();
        let jpeg_decode = start.elapsed();
        println!("   JPEG decode: {:.2}ms", jpeg_decode.as_secs_f64() * 1000.0);
        assert_eq!(jpeg_rt.width(), img.width());
        assert_eq!(jpeg_rt.height(), img.height());
        assert!(!jpeg_rt.has_alpha(), "JPEG must not report an alpha channel");
        assert_eq!(jpeg_rt.format(), Some(ImageFormat::Jpeg));
        let cx = img.width() / 2;
        let cy = img.height() / 2;
        let orig = img.get_pixel(cx, cy);
        let got = jpeg_rt.get_pixel(cx, cy);
        let tol = 24u8;
        assert!(got.r.abs_diff(orig.r) <= tol && got.g.abs_diff(orig.g) <= tol && got.b.abs_diff(orig.b) <= tol, "JPEG center pixel drifted too far: {:?} vs {:?}", got, orig);
        assert_eq!(got.a, 255, "JPEG pixels must be fully opaque");
        println!("   JPEG round-trip verified (lossy tolerance {})", tol);
        // WebP (lossless write path)
        let webp_path = format!("{}\\test2.webp", out_dir);
        let start = Instant::now();
        img.write(&webp_path, ImageFormat::WebP).unwrap();
        let webp_encode = start.elapsed();
        let webp_meta = std::fs::metadata(&webp_path).unwrap();
        println!("\nWebP exported: {}", webp_path);
        println!("   WebP size: {} bytes", webp_meta.len());
        println!("   WebP encode: {:.2}ms", webp_encode.as_secs_f64() * 1000.0);
        let start = Instant::now();
        let webp_rt = Imagex::read_from_file_path(&webp_path).unwrap();
        let webp_decode = start.elapsed();
        println!("   WebP decode: {:.2}ms", webp_decode.as_secs_f64() * 1000.0);
        assert_eq!(webp_rt.width(), img.width());
        assert_eq!(webp_rt.height(), img.height());
        assert_eq!(webp_rt.format(), Some(ImageFormat::WebP));
        // Lossless WebP: verify exact pixel equality across sampled positions
        for (x, y) in [(0u32, 0u32), (10, 10), (cx, cy), (img.width() - 1, img.height() - 1)] {
            let a = img.get_pixel(x, y);
            let b = webp_rt.get_pixel(x, y);
            assert_eq!(a, b, "WebP lossless mismatch at ({}, {})", x, y);
        }
        println!("   WebP round-trip verified (lossless, exact pixels)");
        println!("\nPerformance Summary:");
        println!("   JPEG encode: {:.2}ms", jpeg_encode.as_secs_f64() * 1000.0);
        println!("   JPEG decode: {:.2}ms", jpeg_decode.as_secs_f64() * 1000.0);
        println!("   WebP encode: {:.2}ms", webp_encode.as_secs_f64() * 1000.0);
        println!("   WebP decode: {:.2}ms", webp_decode.as_secs_f64() * 1000.0);
        println!("\nOutput files:");
        println!("   - {}", jpeg_path);
        println!("   - {}", webp_path);
    }
    #[test]
    fn test_jpeg_alpha_is_dropped() {
        // A fully transparent source should become opaque after JPEG round-trip.
        let mut img = Imagex::new(64, 64);
        img.fill(&Rgba::new(10, 20, 30, 0));
        let out_dir = "C:\\Users\\admin\\Downloads\\output-img";
        std::fs::create_dir_all(out_dir).unwrap();
        let path = format!("{}\\test2_alpha.jpg", out_dir);
        img.write(&path, ImageFormat::Jpeg).unwrap();
        let back = Imagex::read_from_file_path(&path).unwrap();
        assert!(!back.has_alpha());
        let p = back.get_pixel(32, 32);
        assert_eq!(p.a, 255, "JPEG output must be opaque");
        println!("\nJPEG alpha drop verified: input a=0 -> output a={}", p.a);
    }
    #[test]
    fn test_webp_preserves_alpha() {
        // Lossless WebP must preserve alpha through the round-trip.
        let mut img = Imagex::new(64, 64);
        img.fill(&Rgba::new(10, 20, 30, 128));
        let out_dir = "C:\\Users\\admin\\Downloads\\output-img";
        std::fs::create_dir_all(out_dir).unwrap();
        let path = format!("{}\\test2_alpha.webp", out_dir);
        img.write(&path, ImageFormat::WebP).unwrap();
        let back = Imagex::read_from_file_path(&path).unwrap();
        let p = back.get_pixel(32, 32);
        assert_eq!(p, Rgba::new(10, 20, 30, 128));
        println!("\nWebP alpha preservation verified: {:?}", p);
    }
}
