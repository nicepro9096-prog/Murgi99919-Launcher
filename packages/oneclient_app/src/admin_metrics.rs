//! Expose Freya's real frame metrics to the hidden admin toggle.
use std::sync::atomic::{AtomicBool, Ordering};
use freya::metrics::MetricsPlugin;
use freya_winit::plugins::{Code, FreyaPlugin, Key, Modifiers, PluginEvent, PluginHandle};

static ENABLED: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_enabled(enabled: bool) { ENABLED.store(enabled, Ordering::Relaxed); }

pub struct AdminMetrics {
    plugin: MetricsPlugin,
    visible: bool,
}

impl Default for AdminMetrics {
    fn default() -> Self {
        Self {
            plugin: MetricsPlugin::default().with_performance_toggle_shortcut(
                Key::Character("p".into()), Modifiers::CONTROL | Modifiers::SHIFT),
            visible: false,
        }
    }
}

impl FreyaPlugin for AdminMetrics {
    // Deduplicate Freya's default debug-build metrics plugin.
    fn plugin_id(&self) -> &'static str { "freya-metrics-overlay" }

    fn on_event(&mut self, event: &mut PluginEvent, handle: PluginHandle) {
        if let PluginEvent::BeforeRender { window, .. } = event {
            let enabled = ENABLED.load(Ordering::Relaxed);
            if enabled != self.visible {
                let mut toggle = PluginEvent::KeyboardInput {
                    window: *window,
                    key: Key::Character("p".into()),
                    code: Code::KeyP,
                    modifiers: Modifiers::CONTROL | Modifiers::SHIFT,
                    is_pressed: true,
                };
                self.plugin.on_event(&mut toggle, handle.clone());
                self.visible = enabled;
            }
        }
        // The toggle is admin-controlled; don't let the plugin's own shortcut
        // desynchronise its internal visibility from the saved setting.
        if let PluginEvent::KeyboardInput { key: Key::Character(key), modifiers, .. } = event {
            if key.eq_ignore_ascii_case("p") && *modifiers == (Modifiers::CONTROL | Modifiers::SHIFT) {
                return;
            }
        }
        self.plugin.on_event(event, handle);
    }
}
