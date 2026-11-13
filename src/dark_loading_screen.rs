//! 1:1 of DarkLoadingScreen.java.

use std::sync::Mutex;
use std::sync::OnceLock;

use crate::config::Config;
use crate::config_serialization;
use crate::seams;

// java: public static final String MOD_ID = "dark-loading-screen";
pub const MOD_ID: &str = "dark-loading-screen";

// java: public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);
// the seams log helpers carry the logger name implicitly.

// java: public static final RenderPipeline MOJANG_LOGO_SHADOWS =
//   RenderPipelines.register(RenderPipeline.builder(RenderPipelines.GUI_TEXTURED_SNIPPET)
//     .withLocation(Identifier.fromNamespaceAndPath(MOD_ID, "pipeline/mojang_logo_shadows"))
//     .withColorTargetState(new ColorTargetState(new BlendFunction(
//         BlendFactor.SRC_ALPHA, BlendFactor.ONE, BlendOp.REVERSE_SUBTRACT)))
//     .build());
// Registered once at first touch, exactly like the java static initializer.
static MOJANG_LOGO_SHADOWS: OnceLock<seams::RenderPipelineRef> = OnceLock::new();

pub fn mojang_logo_shadows() -> seams::RenderPipelineRef {
    *MOJANG_LOGO_SHADOWS.get_or_init(|| {
        seams::register_render_pipeline(seams::PipelineSpec {
            base_snippet: seams::GuiTexturedSnippet,
            location: format!("{MOD_ID}:pipeline/mojang_logo_shadows"),
            blend: seams::BlendFunction {
                src_factor: seams::BlendFactor::SrcAlpha,
                dst_factor: seams::BlendFactor::One,
                op: seams::BlendOp::ReverseSubtract,
            },
        })
    })
}

// java: public static Config config = ConfigSerialization.read();
static CONFIG: OnceLock<Mutex<Config>> = OnceLock::new();

pub fn config() -> &'static Mutex<Config> {
    CONFIG.get_or_init(|| Mutex::new(config_serialization::read()))
}

// java: DarkLoadingScreen.config = <value> assignments (preview + save).
pub fn set_config(value: Config) {
    *config().lock().unwrap() = value;
}
