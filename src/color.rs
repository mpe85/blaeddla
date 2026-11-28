use convert_case::{Case, Casing};
use palette::{IntoColor, Oklab, Srgb};
use std::str::FromStr;
use std::sync::LazyLock;
use thiserror::Error;

/// Error returned when parsing a color name fails.
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum ColorParseError {
    /// The given input does not match any supported color.
    #[error("Unknown color '{input}'")]
    UnknownColor {
        /// The raw input string that could not be matched.
        input: String,
    },
}

/// Represents a brick color along with its RGB values, LDraw code, and perceptual `Oklab` representation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    /// Human-readable color name.
    pub name: &'static str,
    /// sRGB color channels (`[red, green, blue]`).
    pub rgb: [u8; 3],
    /// Corresponding LDraw color ID.
    pub ldraw_code: u16,
    /// Color converted into the perceptual `Oklab` color space for distance comparisons.
    pub oklab: Oklab,
}

impl Color {
    /// Creates a new [`Color`] from a name, sRGB byte values, and an LDraw color code,
    /// automatically precomputing its `Oklab` representation.
    pub fn new(name: &'static str, rgb: [u8; 3], ldraw_code: u16) -> Self {
        Self {
            name,
            rgb,
            ldraw_code,
            oklab: Srgb::from(rgb).into_format::<f32>().into_color(),
        }
    }

    fn normalized_name(&self) -> String {
        self.name.to_case(Case::Kebab)
    }
}

/// Available brick colors in which the 1x1 plate (LDraw Part 3024) is produced.
pub static COLORS: LazyLock<Vec<Color>> = LazyLock::new(|| {
    vec![
        Color::new("White", [255, 255, 255], 15),
        Color::new("Light Yellow", [255, 255, 128], 33),
        Color::new("Bright Light Yellow", [255, 240, 58], 226),
        Color::new("Yellowish Green", [223, 238, 165], 326),
        Color::new("Very Light Bluish Gray", [217, 228, 241], 493),
        Color::new("Very Light Gray", [230, 227, 218], 503),
        Color::new("Light Nougat", [246, 215, 179], 78),
        Color::new("Lavender", [225, 213, 237], 31),
        Color::new("Vibrant Yellow", [235, 216, 0], 368),
        Color::new("Lime", [187, 233, 11], 27),
        Color::new("Tan", [228, 205, 158], 19),
        Color::new("Yellow", [242, 205, 55], 14),
        Color::new("Rose Pink", [247, 187, 201], 478),
        Color::new("Warm Pink", [255, 176, 205], 295),
        Color::new("Light Orange", [255, 180, 100], 125),
        Color::new("Bright Light Orange", [248, 187, 61], 191),
        Color::new("Light Aqua", [173, 195, 192], 323),
        Color::new("Bright Light Blue", [159, 195, 233], 212),
        Color::new("Bright Pink", [228, 173, 200], 29),
        Color::new("Medium Tan", [204, 185, 141], 350),
        Color::new("Sand Green", [160, 188, 172], 378),
        Color::new("Pink", [252, 151, 172], 13),
        Color::new("Light Bluish Gray", [160, 165, 169], 71),
        Color::new("Orange", [254, 138, 24], 25),
        Color::new("Nougat", [208, 145, 104], 92),
        Color::new("Light Gray", [155, 157, 156], 7),
        Color::new("Medium Orange", [255, 126, 20], 477),
        Color::new("Coral", [255, 109, 119], 353),
        Color::new("Olive Green", [155, 154, 90], 330),
        Color::new("Sand Red", [214, 117, 114], 335),
        Color::new("Medium Azure", [54, 174, 191], 322),
        Color::new("Bright Green", [75, 159, 74], 10),
        Color::new("Dark Tan", [149, 138, 115], 28),
        Color::new("Medium Lavender", [172, 120, 186], 30),
        Color::new("Medium Blue", [90, 147, 219], 73),
        Color::new("Maersk Blue", [53, 146, 198], 313),
        Color::new("Dark Pink", [200, 112, 160], 5),
        Color::new("Medium Nougat", [170, 125, 85], 84),
        Color::new("Sienna", [145, 92, 60], 422),
        Color::new("Reddish Orange", [219, 100, 50], 315),
        Color::new("Sand Blue", [96, 116, 161], 379),
        Color::new("Dark Azure", [7, 139, 201], 321),
        Color::new("Dark Turquoise", [0, 143, 155], 3),
        Color::new("Dark Bluish Gray", [108, 110, 104], 72),
        Color::new("Medium Brown", [123, 93, 65], 370),
        Color::new("Blue Violet", [100, 103, 178], 23),
        Color::new("Dark Orange", [169, 85, 0], 484),
        Color::new("Green", [35, 120, 65], 2),
        Color::new("Dark Gray", [107, 90, 90], 8),
        Color::new("Magenta", [146, 57, 120], 26),
        Color::new("Blue", [0, 85, 191], 1),
        Color::new("Red", [201, 26, 9], 4),
        Color::new("Umber", [94, 63, 47], 423),
        Color::new("Brown", [88, 57, 39], 6),
        Color::new("Dark Purple", [63, 54, 145], 85),
        Color::new("Purple", [129, 0, 123], 24),
        Color::new("Dark Green", [24, 70, 50], 288),
        Color::new("Reddish Brown", [88, 42, 18], 70),
        Color::new("Dark Blue", [10, 52, 99], 272),
        Color::new("Dark Red", [114, 14, 15], 320),
        Color::new("Dark Brown", [53, 33, 0], 308),
        Color::new("Black", [5, 19, 29], 0),
    ]
});

impl FromStr for Color {
    type Err = ColorParseError;

    /// Parses a color name case-insensitively (normalized to kebab-case) against [`COLORS`].
    ///
    /// Returns [`ColorParseError::UnknownColor`] if no matching color is found.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let normalized = s.to_case(Case::Kebab);
        COLORS
            .iter()
            .find(|c| c.normalized_name() == normalized)
            .copied()
            .ok_or_else(|| ColorParseError::UnknownColor {
                input: s.to_string(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_new_populates_fields_and_oklab() {
        let color = Color::new("Test Red", [201, 26, 9], 4);

        assert_eq!(color.name, "Test Red");
        assert_eq!(color.rgb, [201, 26, 9]);
        assert_eq!(color.ldraw_code, 4);
        assert!(color.oklab.l.is_finite());
        assert!(color.oklab.a.is_finite());
        assert!(color.oklab.b.is_finite());
    }

    #[test]
    fn colors_palette_is_non_empty_and_contains_known_entries() {
        assert!(!COLORS.is_empty());

        let white = COLORS.iter().find(|c| c.name == "White");
        assert_eq!(
            white.map(|c| (c.rgb, c.ldraw_code)),
            Some(([255, 255, 255], 15))
        );

        let black = COLORS.iter().find(|c| c.name == "Black");
        assert_eq!(black.map(|c| (c.rgb, c.ldraw_code)), Some(([5, 19, 29], 0)));
    }

    #[test]
    fn from_str_matches_case_and_case_styles() {
        let by_title: Color = "Bright Light Blue"
            .parse()
            .expect("title case should parse");
        let by_lower: Color = "bright light blue".parse().expect("lowercase should parse");
        let by_kebab: Color = "bright-light-blue"
            .parse()
            .expect("kebab-case should parse");
        let by_snake: Color = "bright_light_blue"
            .parse()
            .expect("snake_case should parse");

        assert_eq!(by_title, by_lower);
        assert_eq!(by_lower, by_kebab);
        assert_eq!(by_kebab, by_snake);
        assert_eq!(by_title.ldraw_code, 212);
    }

    #[test]
    fn from_str_returns_unknown_color_error_for_invalid_input() {
        let input = "Nonexistent Neon Teal";
        let err = input.parse::<Color>().unwrap_err();

        assert_eq!(
            err,
            ColorParseError::UnknownColor {
                input: input.to_string()
            }
        );
    }
}
