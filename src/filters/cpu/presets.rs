use super::params::FilterParams;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterPreset {
    Vintage,
    BlackWhite,
    Warm,
    Cool,
    Nostalgic,
    Neon,
    Thermal,
    Sepia,
    Grayscale,
    Invert,
}
impl FilterPreset {
    /// Returns the filter parameters for this preset
    pub fn params(&self) -> FilterParams {
        match self {
            FilterPreset::Vintage => FilterParams::new().sepia(0.7).contrast(0.2).brightness(0.1).saturation(-0.3),
            FilterPreset::BlackWhite => FilterParams::new().saturation(-1.0).contrast(0.3),
            FilterPreset::Warm => FilterParams::new().temperature(0.5).brightness(0.2).saturation(0.3),
            FilterPreset::Cool => FilterParams::new().temperature(-0.5).contrast(0.1).brightness(0.0),
            FilterPreset::Nostalgic => FilterParams::new().sepia(0.4).brightness(-0.1).contrast(-0.1).saturation(-0.2),
            FilterPreset::Neon => FilterParams::new().brightness(0.2).contrast(0.3).saturation(0.5).hue_rotate(180.0),
            FilterPreset::Thermal => FilterParams::new().contrast(0.3).hue_rotate(120.0).saturation(0.8),
            FilterPreset::Sepia => FilterParams::new().sepia(0.8).brightness(0.1).contrast(0.2),
            FilterPreset::Grayscale => FilterParams::new().saturation(-1.0),
            FilterPreset::Invert => FilterParams::new().invert(1.0),
        }
    }
    /// Returns all available presets
    pub fn all() -> &'static [FilterPreset] {
        &[FilterPreset::Vintage, FilterPreset::BlackWhite, FilterPreset::Warm, FilterPreset::Cool, FilterPreset::Nostalgic, FilterPreset::Neon, FilterPreset::Thermal, FilterPreset::Sepia, FilterPreset::Grayscale, FilterPreset::Invert]
    }
    /// Returns the preset name as string
    pub fn name(&self) -> &'static str {
        match self {
            FilterPreset::Vintage => "vintage",
            FilterPreset::BlackWhite => "black_white",
            FilterPreset::Warm => "warm",
            FilterPreset::Cool => "cool",
            FilterPreset::Nostalgic => "nostalgic",
            FilterPreset::Neon => "neon",
            FilterPreset::Thermal => "thermal",
            FilterPreset::Sepia => "sepia",
            FilterPreset::Grayscale => "grayscale",
            FilterPreset::Invert => "invert",
        }
    }
    /// Creates preset from string name
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_lowercase().as_str() {
            "vintage" => Some(FilterPreset::Vintage),
            "black_white" | "blackwhite" | "bw" => Some(FilterPreset::BlackWhite),
            "warm" => Some(FilterPreset::Warm),
            "cool" => Some(FilterPreset::Cool),
            "nostalgic" => Some(FilterPreset::Nostalgic),
            "neon" => Some(FilterPreset::Neon),
            "thermal" => Some(FilterPreset::Thermal),
            "sepia" => Some(FilterPreset::Sepia),
            "grayscale" | "gray" => Some(FilterPreset::Grayscale),
            "invert" => Some(FilterPreset::Invert),
            _ => None,
        }
    }
}
