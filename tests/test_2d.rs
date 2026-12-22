#[cfg(test)]
mod tests {
    use imagex::{Imagex, Rgba};
    use std::path::Path;
    use std::time::Instant;
    const TEST_SOURCE_PATH: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a.png";
    const TEST_OUTPUT_DIR: &str = "C:\\Users\\admin\\Downloads\\ronghe2";
    #[test]
    fn test_calculate_bounds() {
        let pixels = vec![(10, 20), (30, 40), (5, 15), (25, 35)];
        let bounds = Imagex::calculate_bounds(&pixels).unwrap();
        assert_eq!(bounds, ((5, 15), (30, 40)));
        println!("Calculate bounds: {:?}", bounds);
        let single = vec![(100, 200)];
        let bounds = Imagex::calculate_bounds(&single).unwrap();
        assert_eq!(bounds, ((100, 200), (100, 200)));
        println!("Single point bounds: {:?}", bounds);
        let empty: Vec<(u32, u32)> = vec![];
        assert!(Imagex::calculate_bounds(&empty).is_none());
        println!("Empty bounds: None");
    }
    #[test]
    fn test_replace_pixels() {
        let mut img = Imagex::new(100, 100);
        let pixels = vec![(10, 10), (20, 20), (30, 30), (40, 40)];
        let color = Rgba::new(255, 0, 0, 255);
        img.replace_pixels(&pixels, color);
        for &(x, y) in &pixels {
            let p = img.get_pixel(x, y);
            assert_eq!(p, color);
        }
        let other = img.get_pixel(50, 50);
        assert_eq!(other, Rgba::new(0, 0, 0, 0));
        let out = format!("{}\\2d_replace_pixels.png", TEST_OUTPUT_DIR);
        img.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Replace pixels -> {}", out);
    }
    #[test]
    fn test_fill_rect() {
        let mut img = Imagex::new(100, 100);
        let color = Rgba::new(0, 255, 0, 255);
        img.fill_rect(10, 10, 20, 20, color);
        for y in 10..30 {
            for x in 10..30 {
                assert_eq!(img.get_pixel(x, y), color);
            }
        }
        assert_eq!(img.get_pixel(9, 9), Rgba::new(0, 0, 0, 0));
        assert_eq!(img.get_pixel(30, 30), Rgba::new(0, 0, 0, 0));
        let out = format!("{}\\2d_fill_rect.png", TEST_OUTPUT_DIR);
        img.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Fill rect -> {}", out);
    }
    #[test]
    fn test_draw_line() {
        let mut img = Imagex::new(100, 100);
        let color = Rgba::new(255, 255, 0, 255);
        img.draw_line(0, 0, 99, 99, color);
        for i in 0..100 {
            let p = img.get_pixel(i, i);
            assert_eq!(p, color);
        }
        let out = format!("{}\\2d_draw_line.png", TEST_OUTPUT_DIR);
        img.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Draw line -> {}", out);
    }
    #[test]
    fn test_draw_circle() {
        let mut img = Imagex::new(200, 200);
        let color = Rgba::new(0, 0, 255, 255);
        img.draw_circle(100, 100, 50, color);
        // Verify circle is drawn by checking some pixels are set
        let mut count = 0;
        for y in 0..200 {
            for x in 0..200 {
                if img.get_pixel(x, y) == color {
                    count += 1;
                }
            }
        }
        assert!(count > 100, "Circle should draw more than 100 pixels, got {}", count);
        println!("Circle drew {} pixels", count);
        let out = format!("{}\\2d_draw_circle.png", TEST_OUTPUT_DIR);
        img.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Draw circle -> {}", out);
    }
    #[test]
    fn test_crop() {
        let mut img = Imagex::new(100, 100);
        img.fill(&Rgba::new(100, 100, 100, 255));
        img.set_pixel(10, 10, Rgba::new(255, 0, 0, 255));
        let cropped = img.crop(5, 5, 20, 20);
        assert_eq!(cropped.width(), 20);
        assert_eq!(cropped.height(), 20);
        assert_eq!(cropped.get_pixel(5, 5), Rgba::new(255, 0, 0, 255));
        let out = format!("{}\\2d_crop.png", TEST_OUTPUT_DIR);
        cropped.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Crop -> {}", out);
    }
    #[test]
    fn test_flip_horizontal() {
        let mut img = Imagex::new(10, 10);
        img.set_pixel(0, 0, Rgba::new(255, 0, 0, 255));
        img.set_pixel(9, 0, Rgba::new(0, 255, 0, 255));
        let flipped = img.flip_horizontal();
        assert_eq!(flipped.get_pixel(9, 0), Rgba::new(255, 0, 0, 255));
        assert_eq!(flipped.get_pixel(0, 0), Rgba::new(0, 255, 0, 255));
        let out = format!("{}\\2d_flip_horizontal.png", TEST_OUTPUT_DIR);
        flipped.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Flip horizontal -> {}", out);
    }
    #[test]
    fn test_flip_vertical() {
        let mut img = Imagex::new(10, 10);
        img.set_pixel(0, 0, Rgba::new(255, 0, 0, 255));
        img.set_pixel(0, 9, Rgba::new(0, 255, 0, 255));
        let flipped = img.flip_vertical();
        assert_eq!(flipped.get_pixel(0, 9), Rgba::new(255, 0, 0, 255));
        assert_eq!(flipped.get_pixel(0, 0), Rgba::new(0, 255, 0, 255));
        let out = format!("{}\\2d_flip_vertical.png", TEST_OUTPUT_DIR);
        flipped.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Flip vertical -> {}", out);
    }
    #[test]
    fn test_rotate_90() {
        let mut img = Imagex::new(10, 20);
        img.set_pixel(0, 0, Rgba::new(255, 0, 0, 255));
        let rotated = img.rotate_90();
        assert_eq!(rotated.width(), 20);
        assert_eq!(rotated.height(), 10);
        assert_eq!(rotated.get_pixel(19, 0), Rgba::new(255, 0, 0, 255));
        let out = format!("{}\\2d_rotate_90.png", TEST_OUTPUT_DIR);
        rotated.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Rotate 90 -> {}", out);
    }
    #[test]
    fn test_rotate_180() {
        let mut img = Imagex::new(10, 10);
        img.set_pixel(0, 0, Rgba::new(255, 0, 0, 255));
        let rotated = img.rotate_180();
        assert_eq!(rotated.get_pixel(9, 9), Rgba::new(255, 0, 0, 255));
        let out = format!("{}\\2d_rotate_180.png", TEST_OUTPUT_DIR);
        rotated.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Rotate 180 -> {}", out);
    }
    #[test]
    fn test_rotate_270() {
        let mut img = Imagex::new(10, 20);
        img.set_pixel(0, 0, Rgba::new(255, 0, 0, 255));
        let rotated = img.rotate_270();
        assert_eq!(rotated.width(), 20);
        assert_eq!(rotated.height(), 10);
        assert_eq!(rotated.get_pixel(0, 9), Rgba::new(255, 0, 0, 255));
        let out = format!("{}\\2d_rotate_270.png", TEST_OUTPUT_DIR);
        rotated.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Rotate 270 -> {}", out);
    }
    #[test]
    fn test_2d_operations_on_real_image() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let flipped = img.flip_horizontal();
        let duration = start.elapsed();
        let out = format!("{}\\2d_real_flip_h.png", TEST_OUTPUT_DIR);
        flipped.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Real flip horizontal: {:.2}ms -> {}", duration.as_secs_f64() * 1000.0, out);
        let start = Instant::now();
        let rotated = img.rotate_90();
        let duration = start.elapsed();
        let out = format!("{}\\2d_real_rotate_90.png", TEST_OUTPUT_DIR);
        rotated.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Real rotate 90: {:.2}ms -> {}", duration.as_secs_f64() * 1000.0, out);
        let start = Instant::now();
        let cropped = img.crop(100, 100, 500, 500);
        let duration = start.elapsed();
        let out = format!("{}\\2d_real_crop.png", TEST_OUTPUT_DIR);
        cropped.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Real crop: {:.2}ms -> {}", duration.as_secs_f64() * 1000.0, out);
        let mut img_line = img.clone();
        let start = Instant::now();
        img_line.draw_line(0, 0, img_line.width() - 1, img_line.height() - 1, Rgba::new(255, 0, 0, 255));
        let duration = start.elapsed();
        let out = format!("{}\\2d_real_line.png", TEST_OUTPUT_DIR);
        img_line.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Real draw line: {:.2}ms -> {}", duration.as_secs_f64() * 1000.0, out);
        let mut img_circle = img.clone();
        let start = Instant::now();
        img_circle.draw_circle(img_circle.width() / 2, img_circle.height() / 2, 200, Rgba::new(0, 255, 0, 255));
        let duration = start.elapsed();
        let out = format!("{}\\2d_real_circle.png", TEST_OUTPUT_DIR);
        img_circle.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Real draw circle: {:.2}ms -> {}", duration.as_secs_f64() * 1000.0, out);
        let mut img_rect = img.clone();
        let start = Instant::now();
        img_rect.fill_rect(100, 100, 300, 200, Rgba::new(255, 255, 0, 128));
        let duration = start.elapsed();
        let out = format!("{}\\2d_real_fill_rect.png", TEST_OUTPUT_DIR);
        img_rect.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Real fill rect: {:.2}ms -> {}", duration.as_secs_f64() * 1000.0, out);
        let mut img_replace = img.clone();
        let start = Instant::now();
        let pixels = vec![(100, 100), (200, 200), (300, 300), (400, 400)];
        img_replace.replace_pixels(&pixels, Rgba::new(255, 0, 255, 255));
        let duration = start.elapsed();
        let out = format!("{}\\2d_real_replace.png", TEST_OUTPUT_DIR);
        img_replace.write(&out, imagex::ImageFormat::Png).unwrap();
        println!("Real replace pixels: {:.2}ms -> {}", duration.as_secs_f64() * 1000.0, out);
    }
}
