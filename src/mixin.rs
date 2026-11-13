//! 1:1 of mixin/LoadingOverlayMixin.java. Every injection point is exposed
//! as a callback the host mixin wires onto net.minecraft.client.gui.screens.
//! LoadingOverlay; the bodies keep the upstream branch order and the
//! java-level quirks (alpha masks, the `> 0` guard, `(Object) this`
//! instanceof, negative fade passthrough).

use crate::blit_lambda::BlitLambda;
use crate::dark_loading_screen;
use crate::preview::PreviewSplashOverlay;
use crate::seams;

/// The BlitLambda closure of `onBlitLogo`, as a named struct: it captures
/// the wrapped operation's fixed blit arguments and the logo alpha, then
/// renders on `call(pipeline, r, g, b)` exactly like the java lambda.
struct BlitImpl<'a> {
    original: &'a mut seams::BlitOperation,
    graphics: &'a seams::GraphicsRef,
    texture: &'a seams::TextureRef,
    x: i32,
    y: i32,
    u: f32,
    v: f32,
    width: i32,
    height: i32,
    src_width: i32,
    src_height: i32,
    texture_width: i32,
    texture_height: i32,
    alpha: i32,
}

impl BlitLambda for BlitImpl<'_> {
    fn call(&mut self, pipeline: seams::RenderPipelineRef, r: f32, g: f32, b: f32) {
        if r > 0.0 || g > 0.0 || b > 0.0 {
            self.original.call(
                self.graphics,
                pipeline,
                self.texture,
                self.x,
                self.y,
                self.u,
                self.v,
                self.width,
                self.height,
                self.src_width,
                self.src_height,
                self.texture_width,
                self.texture_height,
                seams::argb_color(
                    self.alpha,
                    seams::argb_as8_bit_channel(r.max(0.0)),
                    seams::argb_as8_bit_channel(g.max(0.0)),
                    seams::argb_as8_bit_channel(b.max(0.0)),
                ),
            );
        }
    }
}

// java: @Mutable @Shadow private static @Final IntSupplier BRAND_BACKGROUND;
// @Inject(method = "<clinit>", at = @At("RETURN")) -> the host's BRAND_BACKGROUND
// supplier becomes the value this returns.
pub fn modify_background_color() -> i32 {
    dark_loading_screen::config().lock().unwrap().background_color
}

// java: private int modifyBarColorAndFillBackground(int white, GuiGraphicsExtractor
// graphics, int x0, int y0, int x1, int y1, float fade):
//   int alpha = white & (0xff000000u32 as i32);
//   graphics.fill(x0 + 1, y0 + 1, x1 - 1, y1 - 1, config.barBackgroundColor | alpha);
//   return config.barColor | alpha;
pub fn modify_bar_color_and_fill_background(
    white: i32,
    graphics: &seams::GraphicsRef,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    fade: f32,
) -> i32 {
    let _ = fade;
    let alpha = white & (0xff000000u32 as i32);
    let cfg = dark_loading_screen::config().lock().unwrap();
    graphics.fill(x0 + 1, y0 + 1, x1 - 1, y1 - 1, cfg.bar_background_color | alpha);
    cfg.bar_color | alpha
}

// java: private int modifyBarBorderColor(int white):
//   return DarkLoadingScreen.config.barBorderColor | white & (0xff000000u32 as i32);
// (java precedence: | binds looser than &, so this is barBorderColor | (white & (0xff000000u32 as i32)))
pub fn modify_bar_border_color(white: i32) -> i32 {
    dark_loading_screen::config().lock().unwrap().bar_border_color | (white & (0xff000000u32 as i32))
}

/// java: Changes the logo color. @WrapOperation on the GuiGraphicsExtractor.blit
/// call inside extractRenderState. The `original` operation is the upstream
/// blit; we call it twice with per-channel color corrections because
/// `RenderSystem.blendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SOURCE_ALPHA)` causes an
/// ugly outline: once for channels brighter than the background, once for
/// those darker.
pub fn on_blit_logo(
    graphics: &seams::GraphicsRef,
    render_pipeline: seams::RenderPipelineRef,
    texture: &seams::TextureRef,
    x: i32,
    y: i32,
    u: f32,
    v: f32,
    width: i32,
    height: i32,
    src_width: i32,
    src_height: i32,
    texture_width: i32,
    texture_height: i32,
    color: i32,
    original: &mut seams::BlitOperation,
) {
    let alpha = seams::argb_alpha(color);

    // java: BlitLambda blit = (pipeline, r, g, b) -> {
    //   if (r > 0 || g > 0 || b > 0) {
    //     original.call(graphics, pipeline, texture, x, y, u, v, width, height,
    //         srcWidth, srcHeight, textureWidth, textureHeight,
    //         ARGB.color(alpha, ARGB.as8BitChannel(Math.max(r, 0)),
    //             ARGB.as8BitChannel(Math.max(g, 0)), ARGB.as8BitChannel(Math.max(b, 0))));
    //   } };
    let mut blit = BlitImpl {
        original,
        graphics,
        texture,
        x,
        y,
        u,
        v,
        width,
        height,
        src_width,
        src_height,
        texture_width,
        texture_height,
        alpha,
    };

    let cfg = dark_loading_screen::config().lock().unwrap();
    let background_red = cfg.background_red;
    let background_green = cfg.background_green;
    let background_blue = cfg.background_blue;
    let logo_red = cfg.logo_red;
    let logo_green = cfg.logo_green;
    let logo_blue = cfg.logo_blue;
    drop(cfg);

    blit.call(
        dark_loading_screen::mojang_logo_shadows(),
        background_red - logo_red,
        background_green - logo_green,
        background_blue - logo_blue,
    );

    blit.call(
        render_pipeline,
        logo_red - background_red,
        logo_green - background_green,
        logo_blue - background_blue,
    );
}

// java: @Inject(method = "extractRenderState", at = @At(value = "INVOKE",
// target = "...Gui;setOverlay(...)V")) -> fires when the overlay is removed.
// if ((Object) this instanceof PreviewSplashOverlay previewScreen) previewScreen.onRemoved();
pub fn on_overlay_removed(this: Option<&PreviewSplashOverlay>) {
    if let Some(preview_screen) = this {
        preview_screen.on_removed();
    }
}

// java: @ModifyVariable(method = "extractRenderState", at = @At(value = "STORE"), name = "fadeInAnim")
pub fn modify_fade_in_anim(fade_in_anim: f32) -> f32 {
    modify_fade_anim(
        fade_in_anim,
        seams::loading_overlay_fade_in_time(),
        dark_loading_screen::config().lock().unwrap().fade_in_millis,
    )
}

// java: @ModifyVariable(method = "extractRenderState", at = @At(value = "STORE"), name = "fadeOutAnim")
pub fn modify_fade_out_anim(fade_out_anim: f32) -> f32 {
    modify_fade_anim(
        fade_out_anim,
        seams::loading_overlay_fade_out_time(),
        dark_loading_screen::config().lock().unwrap().fade_out_millis,
    )
}

// java: @Unique private float modifyFadeAnim(float value, float vanillaValue, float newValue) {
//   return value >= 0 ? value * vanillaValue / newValue : value; }
pub fn modify_fade_anim(value: f32, vanilla_value: f32, new_value: f32) -> f32 {
    if value >= 0.0 {
        value * vanilla_value / new_value
    } else {
        value
    }
}
