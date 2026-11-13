//! 1:1 of config/FakeReloadInstance.java and config/PreviewSplashOverlay.java.

use crate::seams;

/// java: {@link ReloadInstance} that automatically completes after some time.
pub struct FakeReloadInstance {
    start: u64,
    duration: u64,
    // java: private final CompletableFuture<Void> future;
    future: seams::FutureHandle,
}

impl FakeReloadInstance {
    pub fn new(duration_ms: u64) -> FakeReloadInstance {
        // java: start = Util.getMillis(); duration = durationMs;
        // future = CompletableFuture.runAsync(() -> {},
        //     CompletableFuture.delayedExecutor(durationMs, TimeUnit.MILLISECONDS));
        FakeReloadInstance {
            start: seams::millis(),
            duration: duration_ms,
            future: seams::delayed_complete_future(duration_ms),
        }
    }

    // java: public CompletableFuture<Void> done() { return future; }
    pub fn done(&self) -> seams::FutureHandle {
        self.future.clone()
    }

    // java: public float getActualProgress() {
    //   float progress = (float) (Util.getMillis() - start) / duration;
    //   return Mth.clamp(progress, 0, 1); }
    pub fn get_actual_progress(&self) -> f32 {
        let progress = (seams::millis() as f64 - self.start as f64) as f32 / self.duration as f32;
        seams::clamp(progress, 0.0, 1.0)
    }
}

/// java: public class PreviewSplashOverlay extends LoadingOverlay.
pub struct PreviewSplashOverlay {
    // java: super(Minecraft.getInstance(), new FakeReloadInstance(durationMs), _ -> {}, true);
    pub base: seams::LoadingOverlayHandle,
    on_removed: Box<dyn Fn()>,
}

impl PreviewSplashOverlay {
    pub fn new(duration_ms: u64, on_removed: Box<dyn Fn()>) -> PreviewSplashOverlay {
        PreviewSplashOverlay {
            base: seams::loading_overlay_new(
                Box::new(FakeReloadInstance::new(duration_ms)) as Box<dyn seams::ReloadInstance>,
                Box::new(|| {}),
                true,
            ),
            on_removed,
        }
    }

    // java: public void onRemoved() { onRemoved.run(); }
    pub fn on_removed(&self) {
        (self.on_removed)()
    }
}

impl seams::ReloadInstance for FakeReloadInstance {
    fn done(&self) -> seams::FutureHandle {
        self.done()
    }

    fn get_actual_progress(&self) -> f32 {
        self.get_actual_progress()
    }
}
