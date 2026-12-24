use crate::{Imagex, Rgba};
/// 2D operations for image manipulation.
impl Imagex {
    /// Overlays another image onto this image at the specified position with alpha blending.
    pub fn overlay(&mut self, other: &Imagex, x: i64, y: i64) {
        let self_width = self.width;
        let self_height = self.height;
        other.pixels().enumerate().for_each(|(i, src_pixel)| {
            let px = (i % other.width as usize) as i64 + x;
            let py = (i / other.width as usize) as i64 + y;
            if px >= 0 && py >= 0 && (px as u32) < self_width && (py as u32) < self_height {
                let dst_x = px as u32;
                let dst_y = py as u32;
                let dst_pixel = self.get_pixel(dst_x, dst_y);
                let blended = src_pixel.composite(&dst_pixel);
                self.set_pixel(dst_x, dst_y, blended);
            }
        });
    }
    /// Resizes the image (nearest neighbor)
    pub fn resize(&self, new_width: u32, new_height: u32) -> Self {
        let mut new_img = Self::new(new_width, new_height);
        let scale_x = self.width as f64 / new_width as f64;
        let scale_y = self.height as f64 / new_height as f64;
        for y in 0..new_height {
            let src_y = (y as f64 * scale_y) as u32;
            for x in 0..new_width {
                let src_x = (x as f64 * scale_x) as u32;
                let pixel = self.get_pixel(src_x, src_y);
                new_img.set_pixel(x, y, pixel);
            }
        }
        new_img
    }
    /// Calculates the bounding box of a pixel coordinate set.
    pub fn calculate_bounds(pixels: &[(u32, u32)]) -> Option<((u32, u32), (u32, u32))> {
        if pixels.is_empty() {
            return None;
        }
        let (min_x, min_y, max_x, max_y) = pixels.iter().fold((u32::MAX, u32::MAX, u32::MIN, u32::MIN), |(min_x, min_y, max_x, max_y), &(x, y)| (min_x.min(x), min_y.min(y), max_x.max(x), max_y.max(y)));
        Some(((min_x, min_y), (max_x, max_y)))
    }
    /// Replaces all pixels in the given coordinate set with the specified color.
    pub fn replace_pixels(&mut self, pixels: &[(u32, u32)], color: Rgba) {
        pixels.iter().for_each(|&(x, y)| {
            if x < self.width && y < self.height {
                self.set_pixel(x, y, color);
            }
        });
    }
    /// Fills a rectangular region with the specified color.
    pub fn fill_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: Rgba) {
        let end_x = (x + width).min(self.width);
        let end_y = (y + height).min(self.height);
        let self_width = self.width;
        self.pixels_mut()
            .enumerate()
            .filter(|(i, _)| {
                let px = (*i % self_width as usize) as u32;
                let py = (*i / self_width as usize) as u32;
                px >= x && px < end_x && py >= y && py < end_y
            })
            .for_each(|(_, mut pixel)| pixel.set(color));
    }
    /// Draws a line between two points using Bresenham's algorithm.
    pub fn draw_line(&mut self, x0: u32, y0: u32, x1: u32, y1: u32, color: Rgba) {
        let mut x0 = x0 as i32;
        let mut y0 = y0 as i32;
        let x1 = x1 as i32;
        let y1 = y1 as i32;
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            if x0 >= 0 && y0 >= 0 && (x0 as u32) < self.width && (y0 as u32) < self.height {
                self.set_pixel(x0 as u32, y0 as u32, color);
            }
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }
    /// Draws a circle using midpoint circle algorithm.
    pub fn draw_circle(&mut self, cx: u32, cy: u32, radius: u32, color: Rgba) {
        let mut x = radius as i32;
        let mut y = 0i32;
        let mut err = 0i32;
        while x >= y {
            self.plot_circle_points(cx as i32, cy as i32, x, y, color);
            y += 1;
            if err <= 0 {
                err += 2 * y + 1;
            }
            if err > 0 {
                x -= 1;
                err -= 2 * x + 1;
            }
        }
    }
    /// Helper for draw_circle.
    fn plot_circle_points(&mut self, cx: i32, cy: i32, x: i32, y: i32, color: Rgba) {
        [(cx + x, cy + y), (cx - x, cy + y), (cx + x, cy - y), (cx - x, cy - y), (cx + y, cy + x), (cx - y, cy + x), (cx + y, cy - x), (cx - y, cy - x)].iter().for_each(|&(px, py)| {
            if px >= 0 && py >= 0 && (px as u32) < self.width && (py as u32) < self.height {
                self.set_pixel(px as u32, py as u32, color);
            }
        });
    }
    /// Crops the image to the specified rectangle.
    pub fn crop(&self, x: u32, y: u32, width: u32, height: u32) -> Imagex {
        let mut result = Imagex::new(width, height);
        let src_width = self.width;
        self.pixels()
            .enumerate()
            .filter(|(i, _)| {
                let px = (*i % src_width as usize) as u32;
                let py = (*i / src_width as usize) as u32;
                px >= x && px < x + width && py >= y && py < y + height
            })
            .for_each(|(i, pixel)| {
                let px = (i % src_width as usize) as u32 - x;
                let py = (i / src_width as usize) as u32 - y;
                result.set_pixel(px, py, pixel);
            });
        result
    }
    /// Flips the image horizontally.
    pub fn flip_horizontal(&self) -> Imagex {
        let mut result = Imagex::new(self.width, self.height);
        let width = self.width;
        self.pixels().enumerate().for_each(|(i, pixel)| {
            let x = (i % width as usize) as u32;
            let y = (i / width as usize) as u32;
            result.set_pixel(width - 1 - x, y, pixel);
        });
        result
    }
    /// Flips the image vertically.
    pub fn flip_vertical(&self) -> Imagex {
        let mut result = Imagex::new(self.width, self.height);
        let width = self.width;
        let height = self.height;
        self.pixels().enumerate().for_each(|(i, pixel)| {
            let x = (i % width as usize) as u32;
            let y = (i / width as usize) as u32;
            result.set_pixel(x, height - 1 - y, pixel);
        });
        result
    }
    /// Rotates the image 90 degrees clockwise.
    pub fn rotate_90(&self) -> Imagex {
        let mut result = Imagex::new(self.height, self.width);
        let width = self.width;
        let height = self.height;
        self.pixels().enumerate().for_each(|(i, pixel)| {
            let x = (i % width as usize) as u32;
            let y = (i / width as usize) as u32;
            result.set_pixel(height - 1 - y, x, pixel);
        });
        result
    }
    /// Rotates the image 90 degrees counter-clockwise.
    pub fn rotate_270(&self) -> Imagex {
        let mut result = Imagex::new(self.height, self.width);
        let width = self.width;
        self.pixels().enumerate().for_each(|(i, pixel)| {
            let x = (i % width as usize) as u32;
            let y = (i / width as usize) as u32;
            result.set_pixel(y, width - 1 - x, pixel);
        });
        result
    }
    /// Rotates the image 180 degrees.
    pub fn rotate_180(&self) -> Imagex {
        let mut result = Imagex::new(self.width, self.height);
        let width = self.width;
        let height = self.height;
        self.pixels().enumerate().for_each(|(i, pixel)| {
            let x = (i % width as usize) as u32;
            let y = (i / width as usize) as u32;
            result.set_pixel(width - 1 - x, height - 1 - y, pixel);
        });
        result
    }
    /// Applies opacity to the entire image.
    pub fn apply_opacity(&mut self, opacity: f64) {
        self.pixels_mut().for_each(|mut pixel| {
            *pixel.a = (*pixel.a as f64 * opacity) as u8;
        });
    }
    /// Creates a checkerboard pattern image.
    pub fn checkerboard(width: u32, height: u32, check_size: u32, color1: Rgba, color2: Rgba) -> Imagex {
        let mut result = Imagex::new(width, height);
        result.pixels_mut().enumerate().for_each(|(i, mut pixel)| {
            let x = (i % width as usize) as u32;
            let y = (i / width as usize) as u32;
            let is_even = ((x / check_size) + (y / check_size)) % 2 == 0;
            pixel.set(if is_even { color1 } else { color2 });
        });
        result
    }
    /// Rotates the image by arbitrary degrees around its center.
    pub fn rotate_arbitrary(&self, degrees: f64) -> Imagex {
        let radians = degrees.to_radians();
        let (w, h) = (self.width, self.height);
        let cx = w as f64 / 2.0;
        let cy = h as f64 / 2.0;
        let cos_a = radians.cos();
        let sin_a = radians.sin();
        let corners = [(0.0, 0.0), (w as f64, 0.0), (0.0, h as f64), (w as f64, h as f64)];
        let (min_x, min_y, max_x, max_y) = corners.iter().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |(min_x, min_y, max_x, max_y), &(px, py)| {
            let dx = px - cx;
            let dy = py - cy;
            let rx = cx + dx * cos_a - dy * sin_a;
            let ry = cy + dx * sin_a + dy * cos_a;
            (min_x.min(rx), min_y.min(ry), max_x.max(rx), max_y.max(ry))
        });
        let new_w = (max_x - min_x).ceil() as u32;
        let new_h = (max_y - min_y).ceil() as u32;
        if new_w == 0 || new_h == 0 {
            return self.clone();
        }
        let mut result = Imagex::new(new_w, new_h);
        let new_cx = new_w as f64 / 2.0;
        let new_cy = new_h as f64 / 2.0;
        result.pixels_mut().enumerate().for_each(|(i, mut pixel)| {
            let x = (i % new_w as usize) as f64 - new_cx;
            let y = (i / new_w as usize) as f64 - new_cy;
            let sx = cx + x * cos_a + y * sin_a;
            let sy = cy - x * sin_a + y * cos_a;
            if sx >= 0.0 && sx < w as f64 && sy >= 0.0 && sy < h as f64 {
                pixel.set(self.get_pixel(sx as u32, sy as u32));
            }
        });
        result
    }
    /// Draws a filled ellipse.
    pub fn draw_filled_ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: Rgba) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        let self_width = self.width;
        self.pixels_mut().enumerate().for_each(|(i, mut pixel)| {
            let x = (i % self_width as usize) as i32;
            let y = (i / self_width as usize) as i32;
            let dx = (x - cx) as f64 / rx as f64;
            let dy = (y - cy) as f64 / ry as f64;
            if dx * dx + dy * dy <= 1.0 {
                pixel.set(color);
            }
        });
    }
    /// Draws a hollow ellipse.
    pub fn draw_hollow_ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: Rgba) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        let inner_rx = rx - 1;
        let inner_ry = ry - 1;
        let self_width = self.width;
        self.pixels_mut().enumerate().for_each(|(i, mut pixel)| {
            let x = (i % self_width as usize) as i32;
            let y = (i / self_width as usize) as i32;
            let dx = (x - cx) as f64 / rx as f64;
            let dy = (y - cy) as f64 / ry as f64;
            let dist = dx * dx + dy * dy;
            if dist <= 1.0 {
                let idx = (x - cx) as f64 / inner_rx as f64;
                let idy = (y - cy) as f64 / inner_ry as f64;
                if idx * idx + idy * idy > 1.0 || inner_rx <= 0 || inner_ry <= 0 {
                    pixel.set(color);
                }
            }
        });
    }
    /// Draws a filled circle.
    pub fn draw_filled_circle(&mut self, cx: i32, cy: i32, radius: i32, color: Rgba) {
        if radius <= 0 {
            return;
        }
        let self_width = self.width;
        self.pixels_mut().enumerate().for_each(|(i, mut pixel)| {
            let x = (i % self_width as usize) as i32;
            let y = (i / self_width as usize) as i32;
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy <= radius * radius {
                pixel.set(color);
            }
        });
    }
    /// Draws a hollow circle.
    pub fn draw_hollow_circle(&mut self, cx: i32, cy: i32, radius: i32, color: Rgba) {
        if radius <= 0 {
            return;
        }
        let inner_radius = radius - 1;
        let self_width = self.width;
        self.pixels_mut().enumerate().for_each(|(i, mut pixel)| {
            let x = (i % self_width as usize) as i32;
            let y = (i / self_width as usize) as i32;
            let dx = x - cx;
            let dy = y - cy;
            let dist = dx * dx + dy * dy;
            if dist <= radius * radius && (dist > inner_radius * inner_radius || inner_radius <= 0) {
                pixel.set(color);
            }
        });
    }
    /// Draws a filled rectangle with optional corner radius.
    pub fn draw_filled_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: Rgba, corner_radius: f64) {
        let end_x = (x + width).min(self.width);
        let end_y = (y + height).min(self.height);
        if corner_radius > 0.0 {
            let radius = corner_radius as i32;
            let self_width = self.width;
            self.pixels_mut().enumerate().for_each(|(i, mut pixel)| {
                let px = (i % self_width as usize) as i32;
                let py = (i / self_width as usize) as i32;
                if px >= x as i32 && px < end_x as i32 && py >= y as i32 && py < end_y as i32 {
                    let in_corner = (px < x as i32 + radius && py < y as i32 + radius && ((px - x as i32 - radius).pow(2) + (py - y as i32 - radius).pow(2)) > radius.pow(2)) || (px >= end_x as i32 - radius && py < y as i32 + radius && ((px - end_x as i32 + radius).pow(2) + (py - y as i32 - radius).pow(2)) > radius.pow(2)) || (px < x as i32 + radius && py >= end_y as i32 - radius && ((px - x as i32 - radius).pow(2) + (py - end_y as i32 + radius).pow(2)) > radius.pow(2)) || (px >= end_x as i32 - radius && py >= end_y as i32 - radius && ((px - end_x as i32 + radius).pow(2) + (py - end_y as i32 + radius).pow(2)) > radius.pow(2));
                    if !in_corner {
                        pixel.set(color);
                    }
                }
            });
        } else {
            self.fill_rect(x, y, width, height, color);
        }
    }
    /// Draws a rectangle stroke.
    pub fn draw_rect_stroke(&mut self, x: u32, y: u32, width: u32, height: u32, color: Rgba, stroke_width: u32) {
        let end_x = (x + width).min(self.width);
        let end_y = (y + height).min(self.height);
        let self_width = self.width;
        self.pixels_mut().enumerate().for_each(|(i, mut pixel)| {
            let px = (i % self_width as usize) as u32;
            let py = (i / self_width as usize) as u32;
            if px >= x && px < end_x && py >= y && py < end_y {
                let dist_x = if px < x + stroke_width {
                    px - x
                } else if px >= end_x - stroke_width {
                    end_x - 1 - px
                } else {
                    u32::MAX
                };
                let dist_y = if py < y + stroke_width {
                    py - y
                } else if py >= end_y - stroke_width {
                    end_y - 1 - py
                } else {
                    u32::MAX
                };
                if dist_x != u32::MAX || dist_y != u32::MAX {
                    if dist_x.min(dist_y) < stroke_width {
                        pixel.set(color);
                    }
                }
            }
        });
    }
    /// Applies Gaussian blur to the image.
    pub fn blur(&self, sigma: f32) -> Imagex {
        let radius = (sigma * 3.0).ceil() as i32;
        let kernel_size = radius * 2 + 1;
        let mut kernel = vec![0.0f32; kernel_size as usize];
        let mut sum = 0.0f32;
        for i in 0..kernel_size {
            let x = i - radius;
            let val = (-(x * x) as f32 / (2.0 * sigma * sigma)).exp();
            kernel[i as usize] = val;
            sum += val;
        }
        kernel.iter_mut().for_each(|v| *v /= sum);
        let mut result = Imagex::new(self.width, self.height);
        let w = self.width as i32;
        let h = self.height as i32;
        let self_width = self.width;
        result.pixels_mut().enumerate().for_each(|(i, mut pixel)| {
            let x = (i % self_width as usize) as i32;
            let y = (i / self_width as usize) as i32;
            let mut r = 0.0f32;
            let mut g = 0.0f32;
            let mut b = 0.0f32;
            let mut a = 0.0f32;
            for ky in -radius..=radius {
                let sy = (y + ky).clamp(0, h - 1) as u32;
                for kx in -radius..=radius {
                    let sx = (x + kx).clamp(0, w - 1) as u32;
                    let p = self.get_pixel(sx, sy);
                    let weight = kernel[(ky + radius) as usize] * kernel[(kx + radius) as usize];
                    r += p.r as f32 * weight;
                    g += p.g as f32 * weight;
                    b += p.b as f32 * weight;
                    a += p.a as f32 * weight;
                }
            }
            pixel.set(Rgba::new(r as u8, g as u8, b as u8, a as u8));
        });
        result
    }
    /// Creates a gradient image.
    pub fn gradient(width: u32, height: u32, start: Rgba, end: Rgba, direction: &str) -> Imagex {
        let mut result = Imagex::new(width, height);
        result.pixels_mut().enumerate().for_each(|(i, mut pixel)| {
            let x = (i % width as usize) as f32;
            let y = (i / width as usize) as f32;
            let t = match direction {
                "vertical" => y / height as f32,
                "diagonal" => (x / width as f32 + y / height as f32) / 2.0,
                _ => x / width as f32,
            };
            let r = (start.r as f32 + (end.r as f32 - start.r as f32) * t) as u8;
            let g = (start.g as f32 + (end.g as f32 - start.g as f32) * t) as u8;
            let b = (start.b as f32 + (end.b as f32 - start.b as f32) * t) as u8;
            let a = (start.a as f32 + (end.a as f32 - start.a as f32) * t) as u8;
            pixel.set(Rgba::new(r, g, b, a));
        });
        result
    }
}
