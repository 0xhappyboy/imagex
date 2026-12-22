#[cfg(test)]
mod tests {
    use imagex::{ImageFormat, Imagex, Rgba};
    use std::path::Path;
    use std::time::Instant;
    #[test]
    fn test_read_local_image() {
        let path = "C:\\Users\\admin\\Downloads\\f9d5452a-9273-40ef-a43e-08b1f0d418b5.png";
        if !Path::new(path).exists() {
            eprintln!("Skipping test: file not found -> {}", path);
            return;
        }
        let img = Imagex::read_from_file_path(path).unwrap();
        println!("\nImage info: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let mut count = 0;
        for pixel in img.pixels() {
            let _ = pixel.r;
            count += 1;
        }
        let duration = start.elapsed();
        let total_pixels = img.pixel_count() as usize;
        assert_eq!(count, total_pixels);
        let ms = duration.as_secs_f64() * 1000.0;
        let fps = total_pixels as f64 / duration.as_secs_f64();
        let mb_per_sec = (total_pixels as f64 * 4.0) / (duration.as_secs_f64() * 1024.0 * 1024.0);
        println!("Read-only iteration: {:.2}ms ({:.0} px/s, {:.2} MB/s)", ms, fps, mb_per_sec);
        let mut img_mut = img.clone();
        let start = Instant::now();
        for mut pixel in img_mut.pixels_mut() {
            *pixel.r = 0; // Modify red channel
        }
        let duration = start.elapsed();
        let ms = duration.as_secs_f64() * 1000.0;
        let fps = total_pixels as f64 / duration.as_secs_f64();
        let mb_per_sec = (total_pixels as f64 * 4.0) / (duration.as_secs_f64() * 1024.0 * 1024.0);
        println!("Read-write iteration: {:.2}ms ({:.0} px/s, {:.2} MB/s)", ms, fps, mb_per_sec);
        let start = Instant::now();
        let mut sum: u64 = 0;
        for y in 0..img.height() {
            let row = img.row(y);
            for chunk in row.chunks_exact(4) {
                sum += chunk[0] as u64; // Sum red channel
            }
        }
        let duration = start.elapsed();
        let ms = duration.as_secs_f64() * 1000.0;
        let fps = total_pixels as f64 / duration.as_secs_f64();
        let mb_per_sec = (total_pixels as f64 * 4.0) / (duration.as_secs_f64() * 1024.0 * 1024.0);
        println!("Row-based iteration: {:.2}ms ({:.0} px/s, {:.2} MB/s)", ms, fps, mb_per_sec);
        println!("   (Red channel sum: {})", sum);
        let start = Instant::now();
        let mut img_fill = Imagex::new(img.width(), img.height());
        img_fill.fill(&Rgba::new(255, 0, 0, 255));
        let duration = start.elapsed();
        let ms = duration.as_secs_f64() * 1000.0;
        let mb_per_sec = (total_pixels as f64 * 4.0) / (duration.as_secs_f64() * 1024.0 * 1024.0);
        println!("Fill operation: {:.2}ms ({:.2} MB/s)", ms, mb_per_sec);
    }
    #[test]
    fn test_write_local_image() {
        use std::time::Instant;
        let src_path = "C:\\Users\\admin\\Downloads\\a (2).png";
        if !Path::new(src_path).exists() {
            eprintln!("Skipping test: source file not found -> {}", src_path);
            return;
        }
        let start_decode = Instant::now();
        let mut img = Imagex::read_from_file_path(src_path).unwrap();
        let decode_duration = start_decode.elapsed();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        println!("Decode time: {:.2}ms", decode_duration.as_secs_f64() * 1000.0);
        let start_modify = Instant::now();
        let cx = img.width() / 2;
        let cy = img.height() / 2;
        // Get original center pixel for debugging
        let orig_center = img.get_pixel(cx, cy);
        println!("Original center pixel: ({}, {}, {}, {})", orig_center.r, orig_center.g, orig_center.b, orig_center.a);
        img.set_pixel(cx, cy, Rgba::new(255, 0, 0, 255));
        let modify_duration = start_modify.elapsed();
        println!("Modify pixels time: {:.2}ms", modify_duration.as_secs_f64() * 1000.0);
        let out_dir = "C:\\Users\\admin\\Downloads\\output-img";
        std::fs::create_dir_all(out_dir).unwrap();
        let start_encode = Instant::now();
        let png_path = format!("{}\\test1.png", out_dir);
        img.write(&png_path, ImageFormat::Png).unwrap();
        let encode_duration = start_encode.elapsed();
        println!("Encode time: {:.2}ms", encode_duration.as_secs_f64() * 1000.0);
        let png_meta = std::fs::metadata(&png_path).unwrap();
        println!("PNG exported: {}", png_path);
        println!("   PNG size: {} bytes", png_meta.len());
        let start_roundtrip = Instant::now();
        let img_roundtrip = Imagex::read_from_file_path(&png_path).unwrap();
        let roundtrip_duration = start_roundtrip.elapsed();
        println!("Round-trip decode time: {:.2}ms", roundtrip_duration.as_secs_f64() * 1000.0);
        assert_eq!(img.width(), img_roundtrip.width());
        assert_eq!(img.height(), img_roundtrip.height());
        println!("Round-trip verification passed: dimensions match");
        let pixel_center = img_roundtrip.get_pixel(cx, cy);
        assert_eq!(pixel_center, Rgba::new(255, 0, 0, 255));
        println!("Center pixel verified: RED");
        let pixel_tl = img_roundtrip.get_pixel(0, 0);
        let orig_tl = img.get_pixel(0, 0);
        assert_eq!(pixel_tl, orig_tl);
        println!("Top-left corner unchanged: ({}, {}, {}, {})", pixel_tl.r, pixel_tl.g, pixel_tl.b, pixel_tl.a);
        let pixel_10 = img_roundtrip.get_pixel(10, 10);
        let orig_10 = img.get_pixel(10, 10);
        assert_eq!(pixel_10, orig_10);
        println!("Pixel (10,10) unchanged: ({}, {}, {}, {})", pixel_10.r, pixel_10.g, pixel_10.b, pixel_10.a);
        let total_time = decode_duration + modify_duration + encode_duration + roundtrip_duration;
        println!("\nPerformance Summary:");
        println!("   Decode:        {:.2}ms", decode_duration.as_secs_f64() * 1000.0);
        println!("   Modify pixels: {:.2}ms", modify_duration.as_secs_f64() * 1000.0);
        println!("   Encode:        {:.2}ms", encode_duration.as_secs_f64() * 1000.0);
        println!("   Round-trip:    {:.2}ms", roundtrip_duration.as_secs_f64() * 1000.0);
        println!("   Total:         {:.2}ms", total_time.as_secs_f64() * 1000.0);
        println!("\nOutput file:");
        println!("   - {}", png_path);
    }
}
