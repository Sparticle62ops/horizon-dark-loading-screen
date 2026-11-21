//! 1:1 of config/ConfigSerialization.java. The Gson DTO (record ConfigDto)
//! is kept as-is: nullable color strings, plain floats, the same JSON field
//! names, Gson's pretty printing and its null-omitting writer behavior.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::dark_loading_screen;
use crate::seams;
use crate::util;

// java: private static final Path CONFIG_PATH =
//   FabricLoader.getInstance().getConfigDir().resolve(DarkLoadingScreen.MOD_ID + ".json");
fn config_path() -> PathBuf {
    let mut path = seams::fabric_config_dir();
    path.push(format!("{}.json", dark_loading_screen::MOD_ID));
    path
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ConfigDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    background: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bar: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(rename = "barBackground")]
    bar_background: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    border: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    logo: Option<String>,
    #[serde(default)]
    fade_in: f32,
    #[serde(default)]
    fade_out: f32,
}

impl ConfigDto {
    // java: public ConfigDto(Config config) { this(stringifyColor(...), ..., config.fadeInDuration, config.fadeOutDuration); }
    pub(crate) fn from_config(config: &Config) -> ConfigDto {
        ConfigDto {
            background: Some(Self::stringify_color(config.background_color)),
            bar: Some(Self::stringify_color(config.bar_color)),
            bar_background: Some(Self::stringify_color(config.bar_background_color)),
            border: Some(Self::stringify_color(config.bar_border_color)),
            logo: Some(Self::stringify_color(config.logo_color)),
            fade_in: config.fade_in_duration,
            fade_out: config.fade_out_duration,
        }
    }

    // java: public Config toConfig() { return new Config(parseColor(...), ..., fadeIn, fadeOut); }
    pub(crate) fn to_config(&self) -> Config {
        Config::new(
            Self::parse_color(self.background.as_deref(), Config::default().background_color),
            Self::parse_color(self.bar.as_deref(), Config::default().bar_color),
            Self::parse_color(
                self.bar_background.as_deref(),
                Config::default().bar_background_color,
            ),
            Self::parse_color(self.border.as_deref(), Config::default().bar_border_color),
            Self::parse_color(self.logo.as_deref(), Config::default().logo_color),
            self.fade_in,
            self.fade_out,
        )
    }

    // java: private static String stringifyColor(int color) { return Util.padStart(Integer.toString(color, 16), 6, '0'); }
    pub(crate) fn stringify_color(color: i32) -> String {
        util::pad_start(&format!("{:x}", color), 6, '0')
    }

    // java: private static int parseColor(@Nullable String value, int fallback) {
    //   if (value == null) return fallback;
    //   try { return Integer.parseInt(value, 16); }
    //   catch (NumberFormatException ignored) { LOGGER.warn("[Dark Loading Screen] Failed to parse config color '{}'", value); return fallback; } }
    pub(crate) fn parse_color(value: Option<&str>, fallback: i32) -> i32 {
        match value {
            None => fallback,
            Some(value) => match i32::from_str_radix(value, 16) {
                Ok(parsed) => parsed,
                Err(_) => {
                    seams::log_warn(&format!(
                        "[Dark Loading Screen] Failed to parse config color '{value}'"
                    ));
                    fallback
                }
            },
        }
    }
}

// java: public static Config read() { ... FileNotFoundException -> DEFAULT;
//   IOException | JsonParseException -> error log + DEFAULT; }
pub fn read() -> Config {
    let path = config_path();
    match std::fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<ConfigDto>(&text) {
            Ok(dto) => dto.to_config(),
            Err(_) => {
                // Gson throws JsonParseException for malformed JSON.
                seams::log_error(&format!(
                    "[Dark Loading Screen] Couldn't read config at {}, using default config instead (bad JSON)",
                    path.display()
                ));
                Config::default()
            }
        },
        Err(_) => Config::default(),
    }
}

// java: public static void write(Config config) { ... IOException | JsonIOException -> error log; }
pub fn write(config: &Config) {
    let path = config_path();
    let dto = ConfigDto::from_config(config);
    match serde_json::to_string_pretty(&dto) {
        Ok(text) => {
            if let Err(_) = std::fs::write(&path, text) {
                seams::log_error(&format!(
                    "[Dark Loading Screen] Couldn't write config to {}",
                    path.display()
                ));
            }
        }
        Err(_) => {
            seams::log_error(&format!(
                "[Dark Loading Screen] Couldn't write config to {}",
                path.display()
            ));
        }
    }
}
