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
    /// Human-readable color name (BrickLink / LDraw convention).
    pub name: &'static str,
    /// Optional alternative names (e.g., official LEGO / TLG names).
    pub aliases: &'static [&'static str],
    /// sRGB color channels (`[red, green, blue]`).
    pub rgb: [u8; 3],
    /// Corresponding LDraw color ID.
    pub ldraw_code: u16,
    /// Color converted into the perceptual `Oklab` color space for distance comparisons.
    pub oklab: Oklab,
}

impl Color {
    /// Creates a new [`Color`] from a name, optional aliases, sRGB byte values, and an LDraw color code,
    /// automatically precomputing its `Oklab` representation.
    pub fn new(
        name: &'static str,
        aliases: &'static [&'static str],
        rgb: [u8; 3],
        ldraw_code: u16,
    ) -> Self {
        Self {
            name,
            aliases,
            rgb,
            ldraw_code,
            oklab: Srgb::from(rgb).into_format::<f32>().into_color(),
        }
    }

    /// Returns all normalized kebab-case names (primary name and aliases) for lookup.
    pub fn normalized_names(&self) -> impl Iterator<Item = String> + '_ {
        std::iter::once(self.name)
            .chain(self.aliases.iter().copied())
            .map(|n| n.to_case(Case::Kebab))
    }
}

/// Available brick colors in which the 1x1 plate (LDraw Part 3024) is produced.
pub static COLORS: LazyLock<Vec<Color>> = LazyLock::new(|| {
    vec![
        Color::new("White", &[], [255, 255, 255], 15),
        Color::new("Light Yellow", &[], [255, 255, 128], 33),
        Color::new("Bright Light Yellow", &["Cool Yellow"], [255, 240, 58], 226),
        Color::new(
            "Yellowish Green",
            &["Spring Yellowish Green"],
            [223, 238, 165],
            326,
        ),
        Color::new(
            "Very Light Bluish Gray",
            &["Light Stone Grey", "Very Light Bluish Grey"],
            [217, 228, 241],
            493,
        ),
        Color::new(
            "Very Light Gray",
            &["Very Light Grey"],
            [230, 227, 218],
            503,
        ),
        Color::new("Light Nougat", &["Light Flesh"], [246, 215, 179], 78),
        Color::new("Lavender", &[], [225, 213, 237], 31),
        Color::new("Vibrant Yellow", &["Neon Yellow"], [235, 216, 0], 368),
        Color::new("Lime", &["Bright Yellowish Green"], [187, 233, 11], 27),
        Color::new("Tan", &["Brick Yellow"], [228, 205, 158], 19),
        Color::new("Yellow", &["Bright Yellow"], [242, 205, 55], 14),
        Color::new("Rose Pink", &[], [247, 187, 201], 478),
        Color::new("Warm Pink", &["Flamingo Pink"], [255, 176, 205], 295),
        Color::new("Light Orange", &[], [255, 180, 100], 125),
        Color::new(
            "Bright Light Orange",
            &["Flame Yellowish Orange"],
            [248, 187, 61],
            191,
        ),
        Color::new("Light Aqua", &[], [173, 195, 192], 323),
        Color::new(
            "Bright Light Blue",
            &["Light Royal Blue"],
            [159, 195, 233],
            212,
        ),
        Color::new("Bright Pink", &["Light Purple"], [228, 173, 200], 29),
        Color::new("Medium Tan", &[], [204, 185, 141], 371),
        Color::new("Sand Green", &[], [160, 188, 172], 378),
        Color::new("Pink", &[], [252, 151, 172], 13),
        Color::new(
            "Light Bluish Gray",
            &["Medium Stone Grey", "Light Bluish Grey"],
            [160, 165, 169],
            71,
        ),
        Color::new("Orange", &["Bright Orange"], [254, 138, 24], 25),
        Color::new("Nougat", &["Flesh"], [208, 145, 104], 92),
        Color::new("Light Gray", &["Light Grey"], [155, 157, 156], 7),
        Color::new("Medium Orange", &[], [255, 126, 20], 462),
        Color::new("Coral", &["Vibrant Coral"], [255, 109, 119], 353),
        Color::new("Olive Green", &[], [155, 154, 90], 330),
        Color::new("Sand Red", &[], [214, 117, 114], 335),
        Color::new("Medium Azure", &["Medium Azur"], [54, 174, 191], 322),
        Color::new("Bright Green", &[], [75, 159, 74], 10),
        Color::new("Dark Tan", &["Sand Yellow"], [149, 138, 115], 28),
        Color::new("Medium Lavender", &[], [172, 120, 186], 30),
        Color::new("Medium Blue", &[], [90, 147, 219], 73),
        Color::new("Maersk Blue", &["Pastel Blue"], [53, 146, 198], 313),
        Color::new("Dark Pink", &["Bright Purple"], [200, 112, 160], 5),
        Color::new("Medium Nougat", &["Medium Dark Flesh"], [170, 125, 85], 84),
        Color::new("Sienna", &["Sienna Brown"], [145, 92, 60], 422),
        Color::new("Reddish Orange", &[], [219, 100, 50], 402),
        Color::new("Sand Blue", &[], [96, 116, 161], 379),
        Color::new("Dark Azure", &["Dark Azur"], [7, 139, 201], 321),
        Color::new("Dark Turquoise", &["Bright Bluish Green"], [0, 143, 155], 3),
        Color::new(
            "Dark Bluish Gray",
            &["Dark Stone Grey", "Dark Bluish Grey"],
            [108, 110, 104],
            72,
        ),
        Color::new("Medium Brown", &[], [123, 93, 65], 370),
        Color::new(
            "Blue Violet",
            &["Medium Bluish Violet"],
            [100, 103, 178],
            23,
        ),
        Color::new("Dark Orange", &[], [169, 85, 0], 484),
        Color::new("Green", &[], [35, 120, 65], 2),
        Color::new("Dark Gray", &["Dark Grey"], [107, 90, 90], 8),
        Color::new("Magenta", &["Bright Reddish Violet"], [146, 57, 120], 26),
        Color::new("Blue", &["Bright Blue"], [0, 85, 191], 1),
        Color::new("Red", &["Bright Red"], [201, 26, 9], 4),
        Color::new("Umber", &["Umber Brown"], [94, 63, 47], 423),
        Color::new("Brown", &[], [88, 57, 39], 6),
        Color::new("Dark Purple", &["Medium Lilac"], [63, 54, 145], 85),
        Color::new("Purple", &["Bright Violet"], [129, 0, 123], 24),
        Color::new("Dark Green", &["Earth Green"], [24, 70, 50], 288),
        Color::new("Reddish Brown", &[], [88, 42, 18], 70),
        Color::new("Dark Blue", &["Earth Blue"], [10, 52, 99], 272),
        Color::new("Dark Red", &["New Dark Red"], [114, 14, 15], 320),
        Color::new("Dark Brown", &[], [53, 33, 0], 308),
        Color::new("Black", &[], [5, 19, 29], 0),
    ]
});

impl FromStr for Color {
    type Err = ColorParseError;

    /// Parses a color name or alias case-insensitively (normalized to kebab-case) against [`COLORS`].
    ///
    /// Returns [`ColorParseError::UnknownColor`] if no matching color is found.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let normalized = s.trim().to_case(Case::Kebab);
        COLORS
            .iter()
            .find(|c| c.normalized_names().any(|name| name == normalized))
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
        let color = Color::new("Test Red", &[], [201, 26, 9], 4);

        assert_eq!(color.name, "Test Red");
        assert!(color.aliases.is_empty());
        assert_eq!(color.rgb, [201, 26, 9]);
        assert_eq!(color.ldraw_code, 4);
        assert!(color.oklab.l.is_finite());
        assert!(color.oklab.a.is_finite());
        assert!(color.oklab.b.is_finite());
    }

    #[test]
    fn color_new_stores_aliases_and_normalizes_names() {
        let color = Color::new(
            "Dark Purple",
            &["Medium Lilac", "Dark_Purple"],
            [63, 54, 145],
            85,
        );

        assert_eq!(color.aliases, &["Medium Lilac", "Dark_Purple"]);

        let normalized: Vec<String> = color.normalized_names().collect();
        assert_eq!(
            normalized,
            vec!["dark-purple", "medium-lilac", "dark-purple"]
        );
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
    fn from_str_matches_cases_aliases_and_rejects_unknown() {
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

        let from_primary: Color = "dark-purple".parse().expect("primary name should parse");
        let from_alias: Color = "Medium Lilac".parse().expect("TLG alias should parse");
        let from_grey_alias: Color = "  medium_stone_grey  "
            .parse()
            .expect("normalized alias should parse");

        assert_eq!(from_primary.name, "Dark Purple");
        assert_eq!(from_primary.ldraw_code, 85);
        assert_eq!(from_alias, from_primary);
        assert_eq!(from_grey_alias.name, "Light Bluish Gray");
        assert_eq!(from_grey_alias.ldraw_code, 71);

        let unknown_input = "Nonexistent Neon Teal";
        let err = unknown_input.parse::<Color>().unwrap_err();
        assert_eq!(
            err,
            ColorParseError::UnknownColor {
                input: unknown_input.to_string()
            }
        );
    }
}
