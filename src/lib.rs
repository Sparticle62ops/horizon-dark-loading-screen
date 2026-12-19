//! Exact 1:1 Rust translation of Dark Loading Screen by A5b84
//! (github.com/A5b84/dark-loading-screen, v1.6.20, LGPL-3.0-only).
//! Upstream Java package io.github.a5b84.darkloadingscreen maps to the
//! modules below; every Minecraft client type sits behind the host seams
//! in `seams`. Log lines, field names, branch order and quirks are kept
//! as-is.
//!
//! - `dark_loading_screen` <- DarkLoadingScreen.java (entry + statics)
//! - `util`                <- Util.java
//! - `blit_lambda`         <- BlitLambda.java
//! - `config`              <- config/Config.java
//! - `config_serialization` <- config/ConfigSerialization.java
//! - `mixin`               <- mixin/LoadingOverlayMixin.java
//! - `preview`             <- config/FakeReloadInstance.java +
//!                            config/PreviewSplashOverlay.java
//! - `gui`                 <- config/ModMenuApiImpl.java +
//!                            config/ConfigScreenFactoryImpl.java (+ inner
//!                            ConfigEntries) + config/ButtonEntry.java

pub mod dark_loading_screen;
pub mod util;
pub mod blit_lambda;
pub mod config;
pub mod config_serialization;
pub mod mixin;
pub mod preview;
pub mod gui;
pub mod seams;
#[cfg(test)]
pub mod tests;

use mod_api::Hooks;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {}
