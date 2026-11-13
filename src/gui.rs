//! 1:1 of config/ModMenuApiImpl.java, config/ConfigScreenFactoryImpl.java
//! (with its inner ConfigEntries) and config/ButtonEntry.java.

use crate::config;
use crate::config_serialization;
use crate::dark_loading_screen;
use crate::seams;

/// java: public class ModMenuApiImpl implements ModMenuApi.
/// The static FACTORY picks the cloth-config screen factory only when
/// cloth-config2 is loaded; otherwise it is the `-> null` factory.
pub struct ModMenuApiImpl;

impl ModMenuApiImpl {
    // java: private static final ConfigScreenFactory<?> FACTORY =
    //   FabricLoader.getInstance().isModLoaded("cloth-config2")
    //       ? new ConfigScreenFactoryImpl() : _ -> null;
    // java: public ConfigScreenFactory<?> getModConfigScreenFactory() { return FACTORY; }
    pub fn get_mod_config_screen_factory(parent: &seams::ScreenHandle) -> Option<seams::ScreenHandle> {
        if seams::is_mod_loaded("cloth-config2") {
            config_screen_factory_create(parent)
        } else {
            None
        }
    }
}

/// java: public class ConfigScreenFactoryImpl implements ConfigScreenFactory<Screen> {
///   public Screen create(Screen parent) { ... } }
pub fn config_screen_factory_create(parent: &seams::ScreenHandle) -> Option<seams::ScreenHandle> {
    // java: ConfigBuilder builder = ConfigBuilder.create()
    //     .setParentScreen(parent)
    //     .setTitle(Component.translatable("darkLoadingScreen.config.title"));
    let builder = seams::ConfigBuilder::create()
        .set_parent_screen(parent)
        .set_title(seams::Component::translatable(
            "darkLoadingScreen.config.title",
        ));

    // java: Config oldConfig = DarkLoadingScreen.config;
    let old_config = dark_loading_screen::config().lock().unwrap().clone();

    // java: ConfigCategory category = builder.getOrCreateCategory(Component.empty());
    let category = builder.get_or_create_category(seams::Component::empty());

    // java: ConfigEntries entries = new ConfigEntries(builder.entryBuilder(), category);
    let entries = ConfigEntries::new(&builder.entry_builder(), &category);

    // java: category.addEntry(new ButtonEntry(
    //     Component.translatable("darkLoadingScreen.config.entry.preview"),
    //     _ -> {
    //       DarkLoadingScreen.config = entries.createConfig();
    //       Minecraft.getInstance().gui.setOverlay(
    //           new PreviewSplashOverlay(500, () -> DarkLoadingScreen.config = oldConfig));
    //     }));
    let preview_on_press: Box<dyn Fn()> = Box::new(move || {
        let config_now = entries.create_config();
        dark_loading_screen::set_config(config_now);
        // java lambda captures oldConfig by reference; the Rust callback owns
        // a clone for the restore run.
        let old_for_restore = old_config.clone();
        let restore: Box<dyn Fn()> = Box::new(move || {
            // java: () -> DarkLoadingScreen.config = oldConfig (reference capture;
            // the Rust closure owns a clone it restores once).
            dark_loading_screen::set_config(old_for_restore.clone())
        });
        let overlay = crate::preview::PreviewSplashOverlay::new(500, restore);
        seams::gui_set_overlay(&overlay.base);
    });
    let button_entry = ButtonEntry::new(
        seams::Component::translatable("darkLoadingScreen.config.entry.preview"),
        preview_on_press,
    );
    category.add_entry(Box::new(button_entry) as Box<dyn seams::AnyConfigEntry>);

    // java: builder.setSavingRunnable(() -> {
    //   Config config = DarkLoadingScreen.config = entries.createConfig();
    //   ConfigSerialization.write(config); });
    let saving: Box<dyn Fn()> = Box::new(move || {
        let config_now = dark_loading_screen::config().lock().unwrap().clone();
        config_serialization::write(&config_now);
    });
    builder.set_saving_runnable(saving);

    // java: return builder.build();
    Some(builder.build())
}

/// java: private static class ConfigEntries { ... } (fields + createConfig +
/// the two create*Field helpers, in upstream order).
struct ConfigEntries {
    background_color_field: seams::ColorEntry,
    bar_color_field: seams::ColorEntry,
    bar_background_color_field: seams::ColorEntry,
    bar_border_color_field: seams::ColorEntry,
    logo_color_field: seams::ColorEntry,
    fade_in_duration_field: seams::FloatListEntry,
    fade_out_duration_field: seams::FloatListEntry,
}

impl ConfigEntries {
    // java: /** Creates all the fields and adds them to {@code category}. */
    // public ConfigEntries(ConfigEntryBuilder builder, ConfigCategory category) { ... }
    fn new(builder: &seams::ConfigEntryBuilder, category: &seams::ConfigCategory) -> ConfigEntries {
        let cfg = dark_loading_screen::config().lock().unwrap();
        ConfigEntries {
            background_color_field: Self::create_color_field(
                builder,
                category,
                seams::Component::translatable("darkLoadingScreen.config.entry.background"),
                cfg.background_color,
                config::Config::default().background_color,
            ),
            bar_color_field: Self::create_color_field(
                builder,
                category,
                seams::Component::translatable("darkLoadingScreen.config.entry.bar"),
                cfg.bar_color,
                config::Config::default().bar_color,
            ),
            bar_background_color_field: Self::create_color_field(
                builder,
                category,
                seams::Component::translatable("darkLoadingScreen.config.entry.barBackground"),
                cfg.bar_background_color,
                config::Config::default().bar_background_color,
            ),
            bar_border_color_field: Self::create_color_field(
                builder,
                category,
                seams::Component::translatable("darkLoadingScreen.config.entry.border"),
                cfg.bar_border_color,
                config::Config::default().bar_border_color,
            ),
            logo_color_field: Self::create_color_field(
                builder,
                category,
                seams::Component::translatable("darkLoadingScreen.config.entry.logo"),
                cfg.logo_color,
                config::Config::default().logo_color,
            ),
            fade_in_duration_field: Self::create_fade_time_field(
                builder,
                category,
                seams::Component::translatable("darkLoadingScreen.config.entry.fadeIn"),
                cfg.fade_in_duration,
                config::Config::default().fade_in_duration,
            ),
            fade_out_duration_field: Self::create_fade_time_field(
                builder,
                category,
                seams::Component::translatable("darkLoadingScreen.config.entry.fadeOut"),
                cfg.fade_out_duration,
                config::Config::default().fade_out_duration,
            ),
        }
    }

    // java: public Config createConfig() { return new Config(...); }
    fn create_config(&self) -> config::Config {
        config::Config::new(
            self.background_color_field.get_value(),
            self.bar_color_field.get_value(),
            self.bar_background_color_field.get_value(),
            self.bar_border_color_field.get_value(),
            self.logo_color_field.get_value(),
            self.fade_in_duration_field.get_value(),
            self.fade_out_duration_field.get_value(),
        )
    }

    // java: private ColorEntry createColorField(Component name, int value, int defaultValue) {
    //   ColorEntry entry = builder.startColorField(name, value).setDefaultValue(defaultValue).build();
    //   category.addEntry(entry); return entry; }
    fn create_color_field(
        builder: &seams::ConfigEntryBuilder,
        category: &seams::ConfigCategory,
        name: seams::Component,
        value: i32,
        default_value: i32,
    ) -> seams::ColorEntry {
        let entry = builder
            .start_color_field(name, value)
            .set_default_value(default_value)
            .build();
        category.add_entry(Box::new(seams::FieldWidget(entry.handle())) as Box<dyn seams::AnyConfigEntry>);
        entry
    }

    // java: private FloatListEntry createFadeTimeField(Component name, float value, float defaultValue) {
    //   FloatListEntry entry = builder.startFloatField(name, value).setDefaultValue(defaultValue)
    //       .setMin(0).setMax(Config.MAX_FADE_DURATION).build();
    //   category.addEntry(entry); return entry; }
    fn create_fade_time_field(
        builder: &seams::ConfigEntryBuilder,
        category: &seams::ConfigCategory,
        name: seams::Component,
        value: f32,
        default_value: f32,
    ) -> seams::FloatListEntry {
        let entry = builder
            .start_float_field(name, value)
            .set_default_value(default_value)
            .set_min(0.0)
            .set_max(config::MAX_FADE_DURATION)
            .build();
        category.add_entry(Box::new(seams::FieldWidget(entry.handle())) as Box<dyn seams::AnyConfigEntry>);
        entry
    }
}

/// java: /** Clickable Cloth Config button entry that doesn't hold any data. */
/// public class ButtonEntry extends AbstractConfigListEntry<Void>.
pub struct ButtonEntry {
    base: seams::AbstractConfigListEntry,
    button: seams::Button,
}

impl ButtonEntry {
    // java: private static final int HORIZONTAL_PADDING = 24;
    const HORIZONTAL_PADDING: i32 = 24;

    // java: public ButtonEntry(Component fieldName, Button.OnPress onPress) {
    //   super(fieldName, false);
    //   int width = Minecraft.getInstance().font.width(fieldName) + HORIZONTAL_PADDING;
    //   button = Button.builder(fieldName, onPress).width(width).build(); }
    pub fn new(field_name: seams::Component, on_press: Box<dyn Fn()>) -> ButtonEntry {
        let width = seams::font_width(&field_name) + Self::HORIZONTAL_PADDING;
        ButtonEntry {
            base: seams::AbstractConfigListEntry::new(field_name.clone(), false),
            button: seams::Button::builder(field_name, on_press).width(width).build(),
        }
    }

    // java: public void extractRenderState(...) { super.extractRenderState(...);
    //   button.setX(x + (entryWidth - button.getWidth()) / 2);
    //   button.setY(y + (entryHeight - button.getHeight()) / 2);
    //   button.extractRenderState(graphics, mouseX, mouseY, delta); }
    pub fn extract_render_state(
        &mut self,
        graphics: &seams::GraphicsRef,
        index: i32,
        y: i32,
        x: i32,
        entry_width: i32,
        entry_height: i32,
        mouse_x: i32,
        mouse_y: i32,
        is_hovered: bool,
        delta: f32,
    ) {
        self.base
            .extract_render_state(graphics, index, y, x, entry_width, entry_height, mouse_x, mouse_y, is_hovered, delta);
        let button_width = self.button.get_width();
        self.button
            .set_x(x + (entry_width - button_width) / 2);
        self.button
            .set_y(y + (entry_height - self.button.get_height()) / 2);
        self.button
            .extract_render_state(graphics, mouse_x, mouse_y, delta);
    }

    // java: public Void getValue() { return null; }
    pub fn get_value(&self) -> Option<()> {
        None
    }

    // java: public Optional<Void> getDefaultValue() { return Optional.empty(); }
    pub fn get_default_value(&self) -> Option<()> {
        None
    }

    // java: public void save() {}
    pub fn save(&self) {}

    // java: public List<? extends GuiEventListener> children() { return List.of(button); }
    pub fn children(&self) -> [seams::Button; 1] {
        [seams::Button::clone_handle(&self.button)]
    }

    // java: public List<? extends NarratableEntry> narratables() { return List.of(button); }
    pub fn narratables(&self) -> [seams::Button; 1] {
        [seams::Button::clone_handle(&self.button)]
    }
}

impl seams::AnyConfigEntry for ButtonEntry {
    fn extract_render_state(
        &mut self,
        graphics: &seams::GraphicsRef,
        index: i32,
        y: i32,
        x: i32,
        entry_width: i32,
        entry_height: i32,
        mouse_x: i32,
        mouse_y: i32,
        is_hovered: bool,
        delta: f32,
    ) {
        // java calls the same method on the class itself (the inherent method).
        self.extract_render_state(
            graphics, index, y, x, entry_width, entry_height, mouse_x, mouse_y, is_hovered, delta,
        );
    }
}
