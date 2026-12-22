use crate::{Imagex, Rgba};
/// 2D operations for image manipulation.
impl Imagex {
    /// Calculates the bounding box of a pixel coordinate set.
    ///
    /// # Arguments
    /// * `pixels` - Slice of (x, y) coordinates
    ///
    /// # Returns
    /// * `Option<((u32, u32), (u32, u32))>` - ((min_x, min_y), (max_x, max_y)) or None if empty
    pub fn calculate_bounds(pixels: &[(u32, u32)]) -> Option<((u32, u32), (u32, u32))> {
        if pixels.is_empty() {
            return None;
        }
        let mut min_x = u32::MAX;
        let mut min_y = u32::MAX;
        let mut max_x = u32::MIN;
        let mut max_y = u32::MIN;
        for &(x, y) in pixels {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
        Some(((min_x, min_y), (max_x, max_y)))
    }
    /// Replaces all pixels in the given coordinate set with the specified color.
    ///
    /// # Arguments
    /// * `pixels` - Slice of (x, y) coordinates to replace
    /// * `color` - New color for the pixels
    pub fn replace_pixels(&mut self, pixels: &[(u32, u32)], color: Rgba) {
        for &(x, y) in pixels {
            if x < self.width && y < self.height {
                self.set_pixel(x, y, color);
            }
        }
    }
    /// Fills a rectangular region with the specified color.
    ///
    /// # Arguments
    /// * `x` - Left coordinate
    /// * `y` - Top coordinate
    /// * `width` - Rectangle width
    /// * `height` - Rectangle height
    /// * `color` - Fill color
    pub fn fill_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: Rgba) {
        let end_x = (x + width).min(self.width);
        let end_y = (y + height).min(self.height);
        for py in y..end_y {
            for px in x..end_x {
                self.set_pixel(px, py, color);
            }
        }
    }
    /// Draws a line between two points using Bresenham's algorithm.
    ///
    /// # Arguments
    /// * `x0` - Start x
    /// * `y0` - Start y
    /// * `x1` - End x
    /// * `y1` - End y
    /// * `color` - Line color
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
    ///
    /// # Arguments
    /// * `cx` - Center x
    /// * `cy` - Center y
    /// * `radius` - Circle radius
    /// * `color` - Circle color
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
        let points = [(cx + x, cy + y), (cx - x, cy + y), (cx + x, cy - y), (cx - x, cy - y), (cx + y, cy + x), (cx - y, cy + x), (cx + y, cy - x), (cx - y, cy - x)];
        for (px, py) in points {
            if px >= 0 && py >= 0 && (px as u32) < self.width && (py as u32) < self.height {
                self.set_pixel(px as u32, py as u32, color);
            }
        }
    }
    /// Crops the image to the specified rectangle.
    ///
    /// # Arguments
    /// * `x` - Left coordinate
    /// * `y` - Top coordinate
    /// * `width` - Crop width
    /// * `height` - Crop height
    ///
    /// # Returns
    /// New cropped image
    pub fn crop(&self, x: u32, y: u32, width: u32, height: u32) -> Imagex {
        let mut result = Imagex::new(width, height);
        let src_width = self.width;
        let src_height = self.height;
        for (i, pixel) in self.pixels().enumerate() {
            let px = (i % src_width as usize) as u32;
            let py = (i / src_width as usize) as u32;
            if px >= x && px < x + width && py >= y && py < y + height {
                result.set_pixel(px - x, py - y, pixel);
            }
        }
        result
    }
    /// Flips the image horizontally.
    ///
    /// # Returns
    /// New flipped image
    pub fn flip_horizontal(&self) -> Imagex {
        let mut result = Imagex::new(self.width, self.height);
        let width = self.width;
        for (i, pixel) in self.pixels().enumerate() {
            let x = (i % width as usize) as u32;
            let y = (i / width as usize) as u32;
            result.set_pixel(width - 1 - x, y, pixel);
        }
        result
    }
    /// Flips the image vertically.
    ///
    /// # Returns
    /// New flipped image
    pub fn flip_vertical(&self) -> Imagex {
        let mut result = Imagex::new(self.width, self.height);
        let width = self.width;
        let height = self.height;
        for (i, pixel) in self.pixels().enumerate() {
            let x = (i % width as usize) as u32;
            let y = (i / width as usize) as u32;
            result.set_pixel(x, height - 1 - y, pixel);
        }
        result
    }
    /// Rotates the image 90 degrees clockwise.
    ///
    /// # Returns
    /// New rotated image
    pub fn rotate_90(&self) -> Imagex {
        let mut result = Imagex::new(self.height, self.width);
        let width = self.width;
        let height = self.height;
        for (i, pixel) in self.pixels().enumerate() {
            let x = (i % width as usize) as u32;
            let y = (i / width as usize) as u32;
            result.set_pixel(height - 1 - y, x, pixel);
        }
        result
    }
    /// Rotates the image 90 degrees counter-clockwise.
    ///
    /// # Returns
    /// New rotated image
    pub fn rotate_270(&self) -> Imagex {
        let mut result = Imagex::new(self.height, self.width);
        let width = self.width;
        for (i, pixel) in self.pixels().enumerate() {
            let x = (i % width as usize) as u32;
            let y = (i / width as usize) as u32;
            result.set_pixel(y, width - 1 - x, pixel);
        }
        result
    }
    /// Rotates the image 180 degrees.
    ///
    /// # Returns
    /// New rotated image
    pub fn rotate_180(&self) -> Imagex {
        let mut result = Imagex::new(self.width, self.height);
        let width = self.width;
        let height = self.height;
        for (i, pixel) in self.pixels().enumerate() {
            let x = (i % width as usize) as u32;
            let y = (i / width as usize) as u32;
            result.set_pixel(width - 1 - x, height - 1 - y, pixel);
        }
        result
    }
}
