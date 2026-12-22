#[cfg(test)]
mod tests {
    use imagex::{FilterParams, FilterPreset, Imagex};
    use std::path::Path;
    use std::time::Instant;
    const TEST_SOURCE_PATH: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a.png";
    const TEST_OUTPUT_DIR: &str = "C:\\Users\\admin\\Downloads\\ronghe2";
    const OUTPUT_VINTAGE: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_output.png";
    const OUTPUT_BLACK_WHITE: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_bw.png";
    const OUTPUT_WARM: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_warm.png";
    const OUTPUT_COOL: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_cool.png";
    const OUTPUT_NEON: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_neon.png";
    const OUTPUT_SEPIA: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_sepia.png";
    const OUTPUT_GRAYSCALE: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_gray.png";
    const OUTPUT_INVERT: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_invert.png";
    const OUTPUT_NOSTALGIC: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_nostalgic.png";
    const OUTPUT_THERMAL: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_thermal.png";
    const OUTPUT_CUSTOM: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_custom.png";
    const OUTPUT_IN_PLACE: &str = "C:\\Users\\admin\\Downloads\\ronghe2\\a_inplace.png";
    #[test]
    fn test_filter_vintage() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let filtered = img.apply_filter(&FilterPreset::Vintage.params());
        let duration = start.elapsed();
        let out = OUTPUT_VINTAGE;
        filtered.write(out, imagex::ImageFormat::Png).unwrap();
        println!("Vintage filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
    #[test]
    fn test_filter_black_white() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let filtered = img.apply_filter(&FilterPreset::BlackWhite.params());
        let duration = start.elapsed();
        let out = OUTPUT_BLACK_WHITE;
        filtered.write(out, imagex::ImageFormat::Png).unwrap();
        println!("Black & White filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
    #[test]
    fn test_filter_warm() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let filtered = img.apply_filter(&FilterPreset::Warm.params());
        let duration = start.elapsed();
        let out = OUTPUT_WARM;
        filtered.write(out, imagex::ImageFormat::Png).unwrap();
        println!("Warm filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
    #[test]
    fn test_filter_cool() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let filtered = img.apply_filter(&FilterPreset::Cool.params());
        let duration = start.elapsed();
        let out = OUTPUT_COOL;
        filtered.write(out, imagex::ImageFormat::Png).unwrap();
        println!("Cool filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
    #[test]
    fn test_filter_neon() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let filtered = img.apply_filter(&FilterPreset::Neon.params());
        let duration = start.elapsed();
        let out = OUTPUT_NEON;
        filtered.write(out, imagex::ImageFormat::Png).unwrap();
        println!("Neon filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
    #[test]
    fn test_filter_sepia() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let filtered = img.apply_filter(&FilterPreset::Sepia.params());
        let duration = start.elapsed();
        let out = OUTPUT_SEPIA;
        filtered.write(out, imagex::ImageFormat::Png).unwrap();
        println!("Sepia filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
    #[test]
    fn test_filter_grayscale() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let filtered = img.apply_filter(&FilterPreset::Grayscale.params());
        let duration = start.elapsed();
        let out = OUTPUT_GRAYSCALE;
        filtered.write(out, imagex::ImageFormat::Png).unwrap();
        println!("Grayscale filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
    #[test]
    fn test_filter_invert() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let filtered = img.apply_filter(&FilterPreset::Invert.params());
        let duration = start.elapsed();
        let out = OUTPUT_INVERT;
        filtered.write(out, imagex::ImageFormat::Png).unwrap();
        println!("Invert filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
    #[test]
    fn test_filter_nostalgic() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let filtered = img.apply_filter(&FilterPreset::Nostalgic.params());
        let duration = start.elapsed();
        let out = OUTPUT_NOSTALGIC;
        filtered.write(out, imagex::ImageFormat::Png).unwrap();
        println!("Nostalgic filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
    #[test]
    fn test_filter_thermal() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        let filtered = img.apply_filter(&FilterPreset::Thermal.params());
        let duration = start.elapsed();
        let out = OUTPUT_THERMAL;
        filtered.write(out, imagex::ImageFormat::Png).unwrap();
        println!("Thermal filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
    #[test]
    fn test_filter_custom_params() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let params = FilterParams::new().contrast(0.5).saturation(0.3).vignette(0.6, 0.7);
        let start = Instant::now();
        let filtered = img.apply_filter(&params);
        let duration = start.elapsed();
        let out = OUTPUT_CUSTOM;
        filtered.write(out, imagex::ImageFormat::Png).unwrap();
        println!("Custom filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
    #[test]
    fn test_filter_all_presets() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        for preset in FilterPreset::all() {
            let start = Instant::now();
            let filtered = img.apply_filter(&preset.params());
            let duration = start.elapsed();
            let out = format!("{}\\a_{}.png", TEST_OUTPUT_DIR, preset.name());
            filtered.write(&out, imagex::ImageFormat::Png).unwrap();
            println!("{:?}: {:.2}ms -> {}", preset, duration.as_secs_f64() * 1000.0, out);
        }
    }
    #[test]
    fn test_filter_in_place() {
        let src = TEST_SOURCE_PATH;
        if !Path::new(src).exists() {
            eprintln!("Skipping test: file not found -> {}", src);
            return;
        }
        let mut img = Imagex::read_from_file_path(src).unwrap();
        println!("\nSource image: {}x{} ({} pixels)", img.width(), img.height(), img.pixel_count());
        let start = Instant::now();
        img.apply_filter_in_place(&FilterPreset::Vintage.params());
        let duration = start.elapsed();
        let out = OUTPUT_IN_PLACE;
        img.write(out, imagex::ImageFormat::Png).unwrap();
        println!("In-place filter applied in {:.2}ms", duration.as_secs_f64() * 1000.0);
        println!("Output: {}", out);
    }
}
