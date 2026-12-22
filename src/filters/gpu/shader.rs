pub const FILTER_SHADER: &str = r#"
struct Pixel {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}
struct FilterParams {
    flags: u32,
    brightness: f32,
    contrast: f32,
    saturation: f32,
    temperature: f32,
    tint: f32,
    gamma: f32,
    invert: f32,
    sepia: f32,
    hue_rotate: f32,
    red_gain: f32,
    green_gain: f32,
    blue_gain: f32,
    red_offset: f32,
    green_offset: f32,
    blue_offset: f32,
    threshold: f32,
    posterize: f32,
    vignette_strength: f32,
    vignette_radius: f32,
    width: u32,
    height: u32,
    _padding: vec2<u32>,
}
@group(0) @binding(0) var<storage, read> input_pixels: array<Pixel>;
@group(0) @binding(1) var<storage, read_write> output_pixels: array<Pixel>;
@group(0) @binding(2) var<uniform> params: FilterParams;
fn has_flag(bit: u32) -> bool {
    return (params.flags & bit) != 0u;
}
@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let idx = id.x;
    if (idx >= arrayLength(&input_pixels)) {
        return;
    }
    let pixel = input_pixels[idx];
    var r = pixel.r;
    var g = pixel.g;
    var b = pixel.b;
    let a = pixel.a;
    // Invert
    if (has_flag(1u << 6u)) {
        let inv = clamp(params.invert, 0.0, 1.0);
        r = r + (1.0 - r - r) * inv;
        g = g + (1.0 - g - g) * inv;
        b = b + (1.0 - b - b) * inv;
    }
    // Sepia
    if (has_flag(1u << 7u)) {
        let s = clamp(params.sepia, 0.0, 1.0);
        let sr = r * 0.393 + g * 0.769 + b * 0.189;
        let sg = r * 0.349 + g * 0.686 + b * 0.168;
        let sb = r * 0.272 + g * 0.534 + b * 0.131;
        r = r + (sr - r) * s;
        g = g + (sg - g) * s;
        b = b + (sb - b) * s;
    }
    // Brightness
    if (has_flag(1u << 0u)) {
        let b_adj = clamp(params.brightness, -1.0, 1.0) * 0.5;
        r += b_adj;
        g += b_adj;
        b += b_adj;
    }
    // Contrast
    if (has_flag(1u << 1u)) {
        let c_factor = 1.0 + clamp(params.contrast, -1.0, 1.0) * 0.5;
        r = (r - 0.5) * c_factor + 0.5;
        g = (g - 0.5) * c_factor + 0.5;
        b = (b - 0.5) * c_factor + 0.5;
    }
    // Gamma
    if (has_flag(1u << 5u)) {
        let gamma = params.gamma;
        if (gamma > 0.0 && abs(gamma - 1.0) > 0.0001) {
            let inv_gamma = 1.0 / gamma;
            r = pow(max(r, 0.0), inv_gamma);
            g = pow(max(g, 0.0), inv_gamma);
            b = pow(max(b, 0.0), inv_gamma);
        }
    }
    // Saturation
    if (has_flag(1u << 2u)) {
        let gray = r * 0.299 + g * 0.587 + b * 0.114;
        let s_factor = 1.0 + clamp(params.saturation, -1.0, 1.0);
        r = gray + (r - gray) * s_factor;
        g = gray + (g - gray) * s_factor;
        b = gray + (b - gray) * s_factor;
    }
    // Temperature
    if (has_flag(1u << 3u)) {
        let temp = clamp(params.temperature, -1.0, 1.0);
        r += temp * 0.1;
        b -= temp * 0.1;
    }
    // Tint
    if (has_flag(1u << 4u)) {
        let t = clamp(params.tint, -1.0, 1.0);
        g += t * 0.05;
        r += t * 0.02;
        b += t * 0.02;
    }
    // Hue rotation
    if (has_flag(1u << 8u)) {
        let hue = params.hue_rotate * 0.017453292519943295; // deg to rad
        let cos_h = cos(hue);
        let sin_h = sin(hue);
        let new_r = r * cos_h + g * 0.787 + b * 0.214;
        let new_g = r * 0.349 + g * cos_h + b * 0.168;
        let new_b = r * 0.272 + g * 0.534 + b * cos_h;
        let lum = r * 0.299 + g * 0.587 + b * 0.114;
        r = lum + (new_r - lum) * cos_h - (new_b - new_g) * sin_h * 0.5;
        g = lum + (new_g - lum) * cos_h + (new_r - new_b) * sin_h * 0.3;
        b = lum + (new_b - lum) * cos_h + (new_g - new_r) * sin_h * 0.5;
    }
    // Channel gains
    if (has_flag(1u << 9u)) {
        r *= params.red_gain;
    }
    if (has_flag(1u << 10u)) {
        g *= params.green_gain;
    }
    if (has_flag(1u << 11u)) {
        b *= params.blue_gain;
    }
    // Channel offsets
    if (has_flag(1u << 12u)) {
        r += params.red_offset / 255.0;
    }
    if (has_flag(1u << 13u)) {
        g += params.green_offset / 255.0;
    }
    if (has_flag(1u << 14u)) {
        b += params.blue_offset / 255.0;
    }
    // Threshold
    if (has_flag(1u << 15u)) {
        let t = clamp(params.threshold, 0.0, 1.0);
        let gray = r * 0.299 + g * 0.587 + b * 0.114;
        let val = select(0.0, 1.0, gray > t);
        r = val;
        g = val;
        b = val;
    }
    // Posterize
    if (has_flag(1u << 16u)) {
        let levels = params.posterize;
        if (levels >= 2.0) {
            r = round(r * levels) / levels;
            g = round(g * levels) / levels;
            b = round(b * levels) / levels;
        }
    }
    // Vignette
    if (has_flag(1u << 17u)) {
        let cx = f32(params.width) / 2.0;
        let cy = f32(params.height) / 2.0;
        let px = f32(idx % params.width);
        let py = f32(idx / params.width);
        let dx = (px - cx) / cx;
        let dy = (py - cy) / cy;
        let dist = sqrt(dx * dx + dy * dy);
        let inner = clamp(params.vignette_radius, 0.0, 1.0);
        let outer = 1.0;
        if (dist > inner) {
            var factor: f32;
            if (dist >= outer) {
                factor = 1.0 - clamp(params.vignette_strength, 0.0, 1.0);
            } else {
                let t = (dist - inner) / (outer - inner);
                factor = 1.0 - clamp(params.vignette_strength, 0.0, 1.0) * t;
            }
            r *= factor;
            g *= factor;
            b *= factor;
        }
    }
    output_pixels[idx] = Pixel(
        clamp(r, 0.0, 1.0),
        clamp(g, 0.0, 1.0),
        clamp(b, 0.0, 1.0),
        clamp(a, 0.0, 1.0)
    );
}
"#;
