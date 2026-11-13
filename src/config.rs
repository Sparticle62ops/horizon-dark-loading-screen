//! 1:1 of config/Config.java.

use crate::seams;

// java: Factor to convert time from the config (in seconds) to the actual
// number of milliseconds to use. (Dividing by 2 because the game waits
// twice as long)
// private static final float FADE_DURATION_FACTOR = LoadingOverlay.FADE_OUT_TIME / 2f;
fn fade_duration_factor() -> f32 {
    seams::loading_overlay_fade_out_time() / 2.0
}

// java: static final float MAX_FADE_DURATION = 5;
pub const MAX_FADE_DURATION: f32 = 5.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    // Colors
    pub background_color: i32,
    pub bar_color: i32,
    pub bar_background_color: i32,
    pub bar_border_color: i32,
    pub logo_color: i32,

    // RGB channels of some colors
    pub background_red: f32,
    pub background_green: f32,
    pub background_blue: f32,
    pub logo_red: f32,
    pub logo_green: f32,
    pub logo_blue: f32,

    // Fade durations
    pub fade_in_duration: f32,
    pub fade_out_duration: f32,
    pub fade_in_millis: f32,
    pub fade_out_millis: f32,
}

impl Config {
    pub fn default() -> Config {
        // java: new Config(0x14181c, 0xe22837, 0x14181c, 0x303336, 0xffffff,
        //   LoadingOverlay.FADE_IN_TIME / FADE_DURATION_FACTOR,
        //   LoadingOverlay.FADE_OUT_TIME / FADE_DURATION_FACTOR);
        Config::new(
            0x14181c,
            0xe22837,
            0x14181c,
            0x303336,
            0xffffff,
            seams::loading_overlay_fade_in_time() / fade_duration_factor(),
            seams::loading_overlay_fade_out_time() / fade_duration_factor(),
        )
    }

    // java: @param fadeInDuration Fade in time in seconds
    // java: @param fadeOutDuration Fade out time in seconds
    pub fn new(
        background_color: i32,
        bar_color: i32,
        bar_background_color: i32,
        bar_border_color: i32,
        logo_color: i32,
        fade_in_duration: f32,
        fade_out_duration: f32,
    ) -> Config {
        Config {
            background_color,
            bar_color,
            bar_background_color,
            bar_border_color,
            logo_color,
            // java: this.fadeInDuration = Math.min(fadeInDuration, MAX_FADE_DURATION);
            fade_in_duration: fade_in_duration.min(MAX_FADE_DURATION),
            fade_out_duration: fade_out_duration.min(MAX_FADE_DURATION),
            background_red: seams::argb_red_float(background_color),
            background_green: seams::argb_green_float(background_color),
            background_blue: seams::argb_blue_float(background_color),
            logo_red: seams::argb_red_float(logo_color),
            logo_green: seams::argb_green_float(logo_color),
            logo_blue: seams::argb_blue_float(logo_color),
            // java: fadeInMillis = fadeInDuration * FADE_DURATION_FACTOR;
            fade_in_millis: fade_in_duration.min(MAX_FADE_DURATION) * fade_duration_factor(),
            fade_out_millis: fade_out_duration.min(MAX_FADE_DURATION) * fade_duration_factor(),
        }
    }
}
