//! Utility functions for the imagex library.
use crate::{Rgb, Rgba};
/// Parse a hex color string into `Rgba`.
///
/// Supported formats:
/// - `#rgb`        (3-digit shorthand, e.g. `#f0a` -> `#ff00aa`)
/// - `#rrggbb`     (6-digit, e.g. `#ff00aa`)
/// - `#rrggbbaa`   (8-digit with alpha, e.g. `#ff00aaff`)
///
/// The leading `#` is optional. Invalid or missing components default to `255`.
///
/// # Example
/// ```
/// use imagex::utils::parse_color_rgba;
///
/// let c = parse_color_rgba("#ff0000");
/// assert_eq!(c, imagex::Rgba::new(255, 0, 0, 255));
///
/// let c = parse_color_rgba("#f00");
/// assert_eq!(c, imagex::Rgba::new(255, 0, 0, 255));
/// ```
pub fn parse_color_rgba(hex: &str) -> Rgba {
    let hex = hex.trim_start_matches('#');
    // Expand 3-digit shorthand (#rgb -> #rrggbb)
    let expanded: String;
    let hex = if hex.len() == 3 {
        expanded = hex.chars().flat_map(|c| [c, c]).collect::<String>();
        expanded.as_str()
    } else {
        hex
    };
    let r = u8::from_str_radix(hex.get(0..2).unwrap_or("ff"), 16).unwrap_or(255);
    let g = u8::from_str_radix(hex.get(2..4).unwrap_or("ff"), 16).unwrap_or(255);
    let b = u8::from_str_radix(hex.get(4..6).unwrap_or("ff"), 16).unwrap_or(255);
    let a = if hex.len() >= 8 { u8::from_str_radix(hex.get(6..8).unwrap_or("ff"), 16).unwrap_or(255) } else { 255 };
    Rgba { r, g, b, a }
}
/// Parse a hex color string into `Rgb` (alpha channel is discarded).
///
/// Supported formats: `#rgb`, `#rrggbb`, `#rrggbbaa` (alpha ignored).
/// The leading `#` is optional. Invalid or missing components default to `255`.
///
/// # Example
/// ```
/// use imagex::utils::parse_color_rgb;
///
/// let c = parse_color_rgb("#ff0000");
/// assert_eq!(c, imagex::Rgb::new(255, 0, 0));
///
/// let c = parse_color_rgb("#f0a");
/// assert_eq!(c, imagex::Rgb::new(255, 0, 170));
/// ```
pub fn parse_color_rgb(hex: &str) -> Rgb {
    let rgba = parse_color_rgba(hex);
    Rgb { r: rgba.r, g: rgba.g, b: rgba.b }
}
/// CRC32 calculation (for PNG chunk validation)
pub(crate) fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFFFFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB88320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^ 0xFFFFFFFF
}
/// Paeth predictor function for PNG filter type 4
pub(crate) fn paeth_predictor(left: u8, up: u8, upper_left: u8) -> u8 {
    let p = left as i16 + up as i16 - upper_left as i16;
    let pa = (p - left as i16).abs();
    let pb = (p - up as i16).abs();
    let pc = (p - upper_left as i16).abs();
    if pa <= pb && pa <= pc {
        left
    } else if pb <= pc {
        up
    } else {
        upper_left
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_full_hex() {
        let c = parse_color_rgba("#ff8800");
        assert_eq!(c, Rgba::new(255, 136, 0, 255));
    }
    #[test]
    fn parse_hex_with_alpha() {
        let c = parse_color_rgba("#ff880080");
        assert_eq!(c, Rgba::new(255, 136, 0, 128));
    }
    #[test]
    fn parse_short_hex() {
        let c = parse_color_rgba("#f0a");
        assert_eq!(c, Rgba::new(255, 0, 170, 255));
    }
    #[test]
    fn parse_without_hash() {
        let c = parse_color_rgba("00ff00");
        assert_eq!(c, Rgba::new(0, 255, 0, 255));
    }
    #[test]
    fn parse_rgb_discards_alpha() {
        let c = parse_color_rgb("#ff880080");
        assert_eq!(c, Rgb::new(255, 136, 0));
    }
    #[test]
    fn invalid_hex_falls_back_to_white() {
        let c = parse_color_rgba("#zz");
        assert_eq!(c, Rgba::new(255, 255, 255, 255));
    }
}
