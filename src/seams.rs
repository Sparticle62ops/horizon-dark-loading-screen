//! Host seams: every Minecraft client / Fabric / MixinExtras type the port
//! touches sits here, as a thin no-op-default surface the engine binds.
//! Signatures mirror the upstream Java calls one to one.

use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderPipelineRef(pub u64);

pub struct GuiTexturedSnippet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendFactor {
    SrcAlpha,
    One,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendOp {
    ReverseSubtract,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlendFunction {
    pub src_factor: BlendFactor,
    pub dst_factor: BlendFactor,
    pub op: BlendOp,
}

pub struct PipelineSpec {
    pub base_snippet: GuiTexturedSnippet,
    pub location: String,
    pub blend: BlendFunction,
}

pub fn register_render_pipeline(spec: PipelineSpec) -> RenderPipelineRef {
    // RenderPipelines.register(builder(GUI_TEXTURED_SNIPPET).withLocation(...)
    //     .withColorTargetState(...).build()); the engine binds this.
    let _ = spec;
    RenderPipelineRef(0)
}

// java: LoadingOverlay.FADE_IN_TIME / FADE_OUT_TIME (vanilla ms constants).
pub fn loading_overlay_fade_in_time() -> f32 {
    1000.0
}

pub fn loading_overlay_fade_out_time() -> f32 {
    1000.0
}

// java: net.minecraft.util.ARGB helpers, exact bit math.
pub fn argb_red_float(color: i32) -> f32 {
    ((color >> 16) & 0xff) as f32 / 255.0
}

pub fn argb_green_float(color: i32) -> f32 {
    ((color >> 8) & 0xff) as f32 / 255.0
}

pub fn argb_blue_float(color: i32) -> f32 {
    (color & 0xff) as f32 / 255.0
}

pub fn argb_alpha(color: i32) -> i32 {
    (color >> 24) & 0xff
}

// java: ARGB.as8BitChannel(float) -> (int) (value * 255)
pub fn argb_as8_bit_channel(value: f32) -> i32 {
    (value * 255.0) as i32
}

// java: ARGB.color(alpha, red, green, blue)
pub fn argb_color(alpha: i32, red: i32, green: i32, blue: i32) -> i32 {
    (alpha << 24) | (red << 16) | (green << 8) | blue
}

// java: FabricLoader.getInstance().getConfigDir()
pub fn fabric_config_dir() -> std::path::PathBuf {
    std::path::PathBuf::from("config")
}

pub fn log_warn(message: &str) {
    eprintln!("{message}");
}

pub fn log_error(message: &str) {
    eprintln!("{message}");
}

// java: net.minecraft.util.Util.getMillis()
pub fn millis() -> u64 {
    0
}

// java: net.minecraft.util.Mth.clamp(float, min, max)
pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

// java: CompletableFuture.runAsync(() -> {}, CompletableFuture.delayedExecutor(ms, MILLISECONDS))
#[derive(Debug, Clone)]
pub struct FutureHandle(pub u64);

pub fn delayed_complete_future(_ms: u64) -> FutureHandle {
    FutureHandle(0)
}

// java: net.minecraft.resources.Identifier texture handle.
pub type TextureRef = String;

/// java: GuiGraphicsExtractor — fill + the blit variant the mixin wraps.
pub struct GraphicsRef;

impl GraphicsRef {
    // java: graphics.fill(int x0, int y0, int x1, int y1, int color)
    pub fn fill(&self, _x0: i32, _y0: i32, _x1: i32, _y1: i32, _color: i32) {}
}

/// java: MixinExtras Operation<Void> for the blit WrapOperation.
pub struct BlitOperation(pub Arc<dyn Fn(&GraphicsRef, RenderPipelineRef, &TextureRef, i32, i32, f32, f32, i32, i32, i32, i32, i32, i32, i32)>);

impl BlitOperation {
    #[allow(clippy::too_many_arguments)]
    pub fn call(
        &self,
        graphics: &GraphicsRef,
        pipeline: RenderPipelineRef,
        texture: &TextureRef,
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
    ) {
        (self.0)(graphics, pipeline, texture, x, y, u, v, width, height, src_width, src_height, texture_width, texture_height, color);
    }
}

// java: Minecraft.getInstance() / Screen / overlay handles.
pub type ScreenHandle = u64;

pub fn is_mod_loaded(_id: &str) -> bool {
    false
}

pub fn font_width(_text: &Component) -> i32 {
    0
}

pub fn gui_set_overlay(_overlay: &LoadingOverlayHandle) {}

pub type LoadingOverlayHandle = u64;

/// java: net.minecraft.server.packs.resources.ReloadInstance surface used here.
pub trait ReloadInstance {
    fn done(&self) -> FutureHandle;
    fn get_actual_progress(&self) -> f32;
}

// java: LoadingOverlay(Minecraft, ReloadInstance, consumer, bool) constructor.
pub fn loading_overlay_new(
    _reload: Box<dyn ReloadInstance>,
    _on_done: Box<dyn Fn()>,
    _b: bool,
) -> LoadingOverlayHandle {
    0
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component(pub String);

impl Component {
    pub fn translatable(key: &str) -> Component {
        Component(key.to_string())
    }

    pub fn empty() -> Component {
        Component(String::new())
    }
}

// java: me.shedaniel.clothconfig2 GUI seams.
pub struct ConfigBuilder(pub u64);

impl ConfigBuilder {
    pub fn create() -> ConfigBuilderBuilder {
        ConfigBuilderBuilder
    }
}

pub struct ConfigBuilderBuilder;

impl ConfigBuilderBuilder {
    pub fn set_parent_screen(self, _parent: &ScreenHandle) -> Self {
        self
    }

    pub fn set_title(self, _title: Component) -> ConfigBuilder {
        ConfigBuilder(0)
    }
}

impl ConfigBuilder {
    pub fn get_or_create_category(&self, _name: Component) -> ConfigCategory {
        ConfigCategory
    }

    pub fn entry_builder(&self) -> ConfigEntryBuilder {
        ConfigEntryBuilder
    }

    pub fn set_saving_runnable(&self, _runnable: Box<dyn Fn()>) {}

    pub fn build(&self) -> ScreenHandle {
        0
    }
}

pub struct ConfigCategory;

/// Any entry row the Cloth category can hold (color/float fields, the
/// ButtonEntry). Mirrors AbstractConfigListEntry's render surface.
pub trait AnyConfigEntry {
    #[allow(clippy::too_many_arguments)]
    fn extract_render_state(
        &mut self,
        _graphics: &GraphicsRef,
        _index: i32,
        _y: i32,
        _x: i32,
        _entry_width: i32,
        _entry_height: i32,
        _mouse_x: i32,
        _mouse_y: i32,
        _is_hovered: bool,
        _delta: f32,
    ) {
    }
}

pub struct FieldWidget<T>(pub T);

impl<T> AnyConfigEntry for FieldWidget<T> {}

impl ConfigCategory {
    pub fn add_entry(&self, _entry: Box<dyn AnyConfigEntry>) {}
}

pub struct ConfigEntryBuilder;

impl ConfigEntryBuilder {
    pub fn start_color_field(&self, _name: Component, value: i32) -> ColorEntryBuilder {
        ColorEntryBuilder(value)
    }

    pub fn start_float_field(&self, _name: Component, value: f32) -> FloatEntryBuilder {
        FloatEntryBuilder(value)
    }
}

pub struct ColorEntryBuilder(i32);

impl ColorEntryBuilder {
    pub fn set_default_value(self, _default: i32) -> Self {
        self
    }

    pub fn build(self) -> ColorEntry {
        ColorEntry { value: self.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorEntry {
    value: i32,
}

impl ColorEntry {
    pub fn get_value(&self) -> i32 {
        self.value
    }

    pub fn handle(&self) -> ColorEntry {
        *self
    }
}

pub struct FloatEntryBuilder(f32);

impl FloatEntryBuilder {
    pub fn set_default_value(self, _default: f32) -> Self {
        self
    }

    pub fn set_min(self, _min: f32) -> Self {
        self
    }

    pub fn set_max(self, _max: f32) -> Self {
        self
    }

    pub fn build(self) -> FloatListEntry {
        FloatListEntry { value: self.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloatListEntry {
    value: f32,
}

impl FloatListEntry {
    pub fn get_value(&self) -> f32 {
        self.value
    }

    pub fn handle(&self) -> FloatListEntry {
        *self
    }
}

/// java: AbstractConfigListEntry<Void> base class.
pub struct AbstractConfigListEntry {
    #[allow(dead_code)]
    name: Component,
    #[allow(dead_code)]
    expanded: bool,
}

impl AbstractConfigListEntry {
    pub fn new(name: Component, expanded: bool) -> AbstractConfigListEntry {
        AbstractConfigListEntry { name, expanded }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn extract_render_state(
        &self,
        _graphics: &GraphicsRef,
        _index: i32,
        _y: i32,
        _x: i32,
        _entry_width: i32,
        _entry_height: i32,
        _mouse_x: i32,
        _mouse_y: i32,
        _is_hovered: bool,
        _delta: f32,
    ) {
        // super.extractRenderState: base draws the label; engine binds it.
    }
}

/// java: net.minecraft.client.gui.components.Button.
#[derive(Debug, Clone, Copy)]
pub struct Button {
    pub width: i32,
    pub height: i32,
    pub x: i32,
    pub y: i32,
}

pub struct ButtonBuilder {
    width: i32,
    #[allow(dead_code)]
    on_press: Box<dyn Fn()>,
}

impl Button {
    pub fn builder(label: Component, on_press: Box<dyn Fn()>) -> ButtonBuilder {
        let _ = label;
        ButtonBuilder {
            width: 0,
            on_press,
        }
    }

    pub fn clone_handle(&self) -> Button {
        *self
    }

    pub fn get_width(&self) -> i32 {
        self.width
    }

    pub fn get_height(&self) -> i32 {
        self.height
    }

    pub fn set_x(&mut self, x: i32) {
        self.x = x;
    }

    pub fn set_y(&mut self, y: i32) {
        self.y = y;
    }

    pub fn extract_render_state(
        &self,
        _graphics: &GraphicsRef,
        _mouse_x: i32,
        _mouse_y: i32,
        _delta: f32,
    ) {
    }
}

impl ButtonBuilder {
    pub fn width(mut self, width: i32) -> Self {
        self.width = width;
        self
    }

    pub fn build(self) -> Button {
        Button {
            width: self.width,
            height: 20,
            x: 0,
            y: 0,
        }
    }
}
