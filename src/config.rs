use std::{fs, io, path::PathBuf};
use console::Color;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorName {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White
}

impl ColorName {
    pub fn from_text(name: &str) -> Result<Self, serde::de::value::Error> {
        let normalized = name.to_ascii_lowercase();

        Self::deserialize(
            serde::de::value::StrDeserializer::<serde::de::value::Error>::new(&normalized)
        )
    }
}

impl From<ColorName> for Color {
    fn from(name: ColorName) -> Self {
        match name {
            ColorName::Black => Color::Black,
            ColorName::Red => Color::Red,
            ColorName::Green => Color::Green,
            ColorName::Yellow => Color::Yellow,
            ColorName::Blue => Color::Blue,
            ColorName::Magenta => Color::Magenta,
            ColorName::Cyan => Color::Cyan,
            ColorName::White => Color::White,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Element {
    Word,
    Reading,
    Pattern,
    Graph,
    Space,
    Line
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    pub dictionary: DictionaryConfig,
    pub display: DisplayConfig,
    pub graph: GraphConfig,
    pub headword: HeadwordConfig,
    pub reading: ReadingConfig,
    pub pattern: PatternConfig,
    pub line: LineConfig
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct DisplayConfig {
    pub centered: bool,
    pub elements: Vec<Element>
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct DictionaryConfig {
    pub source: Option<String>
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct GraphConfig {
    pub bold : [bool; 2],
    #[serde(deserialize_with = "deserialize_color")]
    pub to_low: console::Color,
    #[serde(deserialize_with = "deserialize_color")]
    pub to_high: console::Color,
    #[serde(deserialize_with = "deserialize_color")]
    pub low: console::Color,
    #[serde(deserialize_with = "deserialize_color")]
    pub high: console::Color,
    #[serde(deserialize_with = "deserialize_color")]
    pub reading: console::Color
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct HeadwordConfig {
    pub bold: bool,
    #[serde(deserialize_with = "deserialize_color")]
    pub color: console::Color
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct ReadingConfig {
    pub bold: bool,
    #[serde(deserialize_with = "deserialize_color")]
    pub color: console::Color
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct PatternConfig {
    pub bold: bool,
    #[serde(deserialize_with = "deserialize_color")]
    pub high_color: console::Color,
    #[serde(deserialize_with = "deserialize_color")]
    pub low_color: console::Color
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct LineConfig {
    pub bold: bool,
    #[serde(deserialize_with = "deserialize_color")]
    pub color: console::Color
}

fn deserialize_color<'de, D>(
    deserializer: D,
) -> Result<Color, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum ColorValue {
        Rgb([u8; 3]),
        Color256(u8),
        Name(String),
    }

    match ColorValue::deserialize(deserializer)? {
        ColorValue::Rgb([r, g, b]) => {
            Ok(Color::TrueColor(r, g, b))
        }

        ColorValue::Color256(n) => {
            Ok(Color::Color256(n))
        }

        ColorValue::Name(name) => {
            let name = ColorName::from_text(&name)
                .map_err(serde::de::Error::custom)?;

            Ok(name.into())
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            dictionary: DictionaryConfig::default(),
            display: DisplayConfig::default(),
            graph: GraphConfig::default(),
            headword: HeadwordConfig::default(),
            reading: ReadingConfig::default(),
            pattern: PatternConfig::default(),
            line: LineConfig::default()
        }
    }
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self { centered: true, elements: vec![
            Element::Word,
            Element::Graph,
            Element::Line,
            Element::Pattern,
            Element::Space
        ] }
    }
}

impl Default for DictionaryConfig {
    fn default() -> Self {
        Self { source: None}
    }
}

impl Default for GraphConfig {
    fn default() -> Self {
        Self { bold: [false, false], to_low: Color::Magenta, to_high: Color::Yellow, low: Color::Blue, high: Color::Red, reading: Color::White }
    }
}

impl Default for HeadwordConfig {
    fn default() -> Self {
        Self { bold: true, color: Color::White }
    }
}

impl Default for ReadingConfig {
    fn default() -> Self {
        Self { bold: false, color: Color::White }
    }
}

impl Default for PatternConfig {
    fn default() -> Self {
        Self { bold: true, high_color: Color::Red, low_color: Color::Blue }
    }
}

impl Default for LineConfig {
    fn default() -> Self {
        Self { bold: false, color: Color::White}
    }
}

impl Config {
    pub fn apply_cli_args(&mut self, dictionary_path: Option<String>) {
        if let Some(cli_path) = dictionary_path {
            self.dictionary.source = Some(cli_path);
        }
    }

    pub fn default_config_path() -> io::Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| io::Error::new(
                io::ErrorKind::NotFound,
                "could not determine config directory"
            ))?;

        Ok(config_dir.join("jhilo").join("config.toml"))
    }

    pub fn load() -> io::Result<Self> {
        let config_path = Self::default_config_path()?;

        if !config_path.exists() {
            return Ok(Self::default());
        }

        let contents = fs::read_to_string(config_path)?;

        let config = toml::from_str(&contents)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        Ok(config)
    }
}

pub fn shellexpand(source: &str) -> String {
    if source == "~" || source.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            return home
                .join(source.strip_prefix("~/").unwrap_or(""))
                .to_string_lossy()
                .into_owned();
        }
    }
    source.to_string()
}
