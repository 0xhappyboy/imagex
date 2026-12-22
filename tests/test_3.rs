#[cfg(test)]
mod tests {
    use imagex::{ImageFormat, Imagex, Rgba};
    use std::path::Path;
    use std::time::Instant;
    #[test]
    fn test_jpeg_roundtrip_from_source() {
        let src_jpg = "C:\\Users\\admin\\Downloads\\test91\\a.jpg";
        if !Path::new(src_jpg).exists() {
            eprintln!("Skipping test: source file not found -> {}", src_jpg);
            return;
        }
        let start = Instant::now();
        let img = Imagex::read_from_file_path(src_jpg).unwrap();
        let decode_time = start.elapsed();
        println!("\nSource JPEG: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        println!("   Decode: {:.2}ms", decode_time.as_secs_f64() * 1000.0);
        println!("   Format: {:?}", img.format());
        println!("   Has alpha: {}", img.has_alpha());
        let out_dir = "C:\\Users\\admin\\Downloads\\output-img\\test3";
        std::fs::create_dir_all(out_dir).unwrap();
        let out_jpg = format!("{}\\roundtrip.jpg", out_dir);
        let start = Instant::now();
        img.write(&out_jpg, ImageFormat::Jpeg).unwrap();
        let encode_time = start.elapsed();
        let out_meta = std::fs::metadata(&out_jpg).unwrap();
        println!("\nExported JPEG: {}", out_jpg);
        println!("   Size: {} bytes", out_meta.len());
        println!("   Encode: {:.2}ms", encode_time.as_secs_f64() * 1000.0);
        let start = Instant::now();
        let back = Imagex::read_from_file_path(&out_jpg).unwrap();
        let re_decode_time = start.elapsed();
        println!("   Re-decode: {:.2}ms", re_decode_time.as_secs_f64() * 1000.0);
        assert_eq!(back.width(), img.width());
        assert_eq!(back.height(), img.height());
        assert_eq!(back.format(), Some(ImageFormat::Jpeg));
        assert!(!back.has_alpha(), "JPEG must not report an alpha channel");
        let cx = img.width() / 2;
        let cy = img.height() / 2;
        let orig = img.get_pixel(cx, cy);
        let got = back.get_pixel(cx, cy);
        let tol = 32u8;
        assert!(got.r.abs_diff(orig.r) <= tol && got.g.abs_diff(orig.g) <= tol && got.b.abs_diff(orig.b) <= tol, "JPEG center pixel drifted too far: {:?} vs {:?}", got, orig);
        assert_eq!(got.a, 255, "JPEG pixels must be fully opaque");
        let corners = [(0u32, 0u32), (img.width() - 1, 0), (0, img.height() - 1), (img.width() - 1, img.height() - 1)];
        for (x, y) in corners {
            let p = back.get_pixel(x, y);
            assert_eq!(p.a, 255, "corner pixel must be opaque at ({}, {})", x, y);
        }
        println!("   Round-trip verified (lossy tolerance {})", tol);
        println!("\nPerformance Summary:");
        println!("   Source decode: {:.2}ms", decode_time.as_secs_f64() * 1000.0);
        println!("   JPEG encode:   {:.2}ms", encode_time.as_secs_f64() * 1000.0);
        println!("   JPEG re-decode:{:.2}ms", re_decode_time.as_secs_f64() * 1000.0);
    }
    #[test]
    fn test_jpeg_read_from_source_only() {
        let src_jpg = "C:\\Users\\admin\\Downloads\\test91\\a.jpg";
        if !Path::new(src_jpg).exists() {
            eprintln!("Skipping test: source file not found -> {}", src_jpg);
            return;
        }
        let img = Imagex::read_from_file_path(src_jpg).unwrap();
        assert!(img.width() > 0);
        assert!(img.height() > 0);
        assert_eq!(img.format(), Some(ImageFormat::Jpeg));
        assert!(!img.has_alpha());
        let center = img.get_pixel(img.width() / 2, img.height() / 2);
        assert_eq!(center.a, 255, "decoded JPEG pixel must be opaque");
        println!("\nDecoded source JPEG: {}x{} center pixel {:?}", img.width(), img.height(), center);
    }
    #[test]
    fn test_jpeg_write_from_source() {
        let src_jpg = "C:\\Users\\admin\\Downloads\\test91\\a.jpg";
        if !Path::new(src_jpg).exists() {
            eprintln!("Skipping test: source file not found -> {}", src_jpg);
            return;
        }
        let img = Imagex::read_from_file_path(src_jpg).unwrap();
        let out_dir = "C:\\Users\\admin\\Downloads\\output-img\\test3";
        std::fs::create_dir_all(out_dir).unwrap();
        let out_jpg = format!("{}\\written_from_source.jpg", out_dir);
        img.write(&out_jpg, ImageFormat::Jpeg).unwrap();
        let meta = std::fs::metadata(&out_jpg).unwrap();
        assert!(meta.len() > 0, "exported JPEG must not be empty");
        let back = Imagex::read_from_file_path(&out_jpg).unwrap();
        assert_eq!(back.width(), img.width());
        assert_eq!(back.height(), img.height());
        println!("\nWrote source image to JPEG: {} ({} bytes, {}x{})", out_jpg, meta.len(), back.width(), back.height());
    }
    #[test]
    fn test_jpeg_alpha_is_dropped() {
        let mut img = Imagex::new(64, 64);
        img.fill(&Rgba::new(10, 20, 30, 0));
        let out_dir = "C:\\Users\\admin\\Downloads\\output-img\\test3";
        std::fs::create_dir_all(out_dir).unwrap();
        let path = format!("{}\\alpha_drop.jpg", out_dir);
        img.write(&path, ImageFormat::Jpeg).unwrap();
        let back = Imagex::read_from_file_path(&path).unwrap();
        assert!(!back.has_alpha());
        let p = back.get_pixel(32, 32);
        assert_eq!(p.a, 255, "JPEG output must be opaque");
        println!("\nJPEG alpha drop verified: input a=0 -> output a={}", p.a);
    }
}
