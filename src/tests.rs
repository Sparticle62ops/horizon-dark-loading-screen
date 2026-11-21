//! 1:1 tests over the ported logic: the config math, the Gson-shaped
//! serialization, the util padding, the mixin branch behavior and the
//! preview progress clamp. Engine-bound surfaces stay behind the seams
//! harness (the seams constants stand in for the host).

use crate::config::{Config, MAX_FADE_DURATION};
use crate::config_serialization::{self, ConfigDto};
use crate::mixin;
use crate::preview::FakeReloadInstance;
use crate::seams;
use crate::util;

#[test]
fn config_defaults_match_upstream() {
    // java: new Config(0x14181c, 0xe22837, 0x14181c, 0x303336, 0xffffff, ...)
    let d = Config::default();
    assert_eq!(d.background_color, 0x14181c);
    assert_eq!(d.bar_color, 0xe22837);
    assert_eq!(d.bar_background_color, 0x14181c);
    assert_eq!(d.bar_border_color, 0x303336);
    assert_eq!(d.logo_color, 0xffffff);
    // java: fadeInDuration = LoadingOverlay.FADE_IN_TIME / FADE_DURATION_FACTOR
    // = 1000 / (1000/2) = 2; fadeOutDuration likewise 2.
    assert_eq!(d.fade_in_duration, 2.0);
    assert_eq!(d.fade_out_duration, 2.0);
    // java: fadeInMillis = fadeInDuration * FADE_DURATION_FACTOR = 1000.
    assert_eq!(d.fade_in_millis, 1000.0);
    assert_eq!(d.fade_out_millis, 1000.0);
}

#[test]
fn config_clamps_fade_durations_at_max() {
    // java: this.fadeInDuration = Math.min(fadeInDuration, MAX_FADE_DURATION)
    let c = Config::new(0, 0, 0, 0, 0, 10.0, 42.0);
    assert_eq!(c.fade_in_duration, MAX_FADE_DURATION);
    assert_eq!(c.fade_out_duration, MAX_FADE_DURATION);
}

#[test]
fn config_computes_rgb_floats_1_1() {
    let c = Config::new(0x14181c, 0xe22837, 0x14181c, 0x303336, 0xffffff, 2.0, 2.0);
    assert_eq!(c.background_red, 0x14 as f32 / 255.0);
    assert_eq!(c.background_green, 0x18 as f32 / 255.0);
    assert_eq!(c.background_blue, 0x1c as f32 / 255.0);
    assert_eq!(c.logo_red, 1.0);
    assert_eq!(c.logo_green, 1.0);
    assert_eq!(c.logo_blue, 1.0);
}

#[test]
fn config_dto_round_trips_and_skips_nulls_like_gson() {
    let d = Config::default();
    let dto = ConfigDto::from_config(&d);
    // Gson's pretty printing with null-omitting writer: an all-set config
    // serializes every field, barBackground camelCase.
    let json = serde_json::to_string_pretty(&dto).unwrap();
    assert!(json.contains("\"barBackground\""));
    assert!(!json.contains("null"));
    // Round-trip: the parsed DTO builds the same config.
    let parsed: ConfigDto = serde_json::from_str(&json).unwrap();
    let back = parsed.to_config();
    assert_eq!(back.background_color, d.background_color);
    assert_eq!(back.bar_color, d.bar_color);
    assert_eq!(back.bar_background_color, d.bar_background_color);
    assert_eq!(back.bar_border_color, d.bar_border_color);
    assert_eq!(back.logo_color, d.logo_color);
}

#[test]
fn config_dto_null_color_fields_fall_back_1_1() {
    // java: parseColor(null, fallback) returns the fallback.
    let dto = ConfigDto::default();
    let c = dto.to_config();
    assert_eq!(c.background_color, Config::default().background_color);
    assert_eq!(c.logo_color, Config::default().logo_color);
}

#[test]
fn color_strings_pad_and_parse_like_the_upstream_helpers() {
    // java: stringifyColor pads the hex to 6 chars with '0'.
    assert_eq!(ConfigDto::stringify_color(0x14181c), "14181c");
    assert_eq!(ConfigDto::stringify_color(0xe22837), "e22837");
    assert_eq!(ConfigDto::stringify_color(0x123), "000123");
    // java: parseColor with a malformed string logs and keeps the fallback.
    assert_eq!(ConfigDto::parse_color(Some("zzzz"), 0x14181c), 0x14181c);
    assert_eq!(ConfigDto::parse_color(Some("ffffff"), 0), 0xffffff);
    assert_eq!(ConfigDto::parse_color(None, 0x303336), 0x303336);
}

#[test]
fn pad_start_matches_java_string_builder_padding() {
    assert_eq!(util::pad_start("f", 6, '0'), "00000f");
    assert_eq!(util::pad_start("14181c", 6, '0'), "14181c");
    assert_eq!(util::pad_start("abcdef", 3, '0'), "abcdef");
}

#[test]
fn fade_anim_scales_and_passes_negatives_through() {
    // java: value >= 0 ? value * vanillaValue / newValue : value
    assert_eq!(mixin::modify_fade_anim(1.0, 1000.0, 2000.0), 0.5);
    assert_eq!(mixin::modify_fade_anim(0.0, 1000.0, 2000.0), 0.0);
    assert_eq!(mixin::modify_fade_anim(-1.0, 1000.0, 2000.0), -1.0);
}

#[test]
fn color_modifiers_or_in_the_alpha_mask() {
    crate::dark_loading_screen::set_config(Config::new(
        0x14181c, 0xe22837, 0x14181c, 0x303336, 0xffffff, 2.0, 2.0,
    ));
    // java: BRAND_BACKGROUND becomes the config's background color.
    assert_eq!(mixin::modify_background_color(), 0x14181c);
    // java: barBorderColor | (white & 0xff000000)
    assert_eq!(mixin::modify_bar_border_color(0xff000000_u32 as i32), 0xff303336_u32 as i32);
    assert_eq!(
        mixin::modify_bar_border_color(0x80ffffff_u32 as i32),
        0x80303336_u32 as i32
    );
    // barColorAndFillBackground fills the inner rect and returns the bar color
    // with the alpha mask kept.
    let g = seams::GraphicsRef;
    let got = mixin::modify_bar_color_and_fill_background(0xff000000_u32 as i32, &g, 0, 0, 10, 10, 0.5);
    assert_eq!(got, 0xffe22837_u32 as i32);
}

#[test]
fn config_read_on_a_missing_file_falls_back_to_defaults() {
    // config/dark-loading-screen.json does not exist in the harness.
    let got = config_serialization::read();
    assert_eq!(got.background_color, Config::default().background_color);
}

#[test]
fn preview_progress_clamps_to_0_1() {
    // seams::millis() is a stub at 0: progress stays clamped at 0.
    let f = FakeReloadInstance::new(1000);
    assert_eq!(f.get_actual_progress(), 0.0);
}
