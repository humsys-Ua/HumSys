#![allow(dead_code)]

/// Ексклюзивні модулі розширення ядра HumSys (.hmod)
#[derive(Debug, Clone, Copy)]
pub struct KernelPlugin {
    pub code_name: &'static str,
    pub is_enabled: bool,
}

/// Шина гарячого підключення плагінів без перезавантаження ОС
pub struct PluginExtensionBus {
    pub plugins: [KernelPlugin; 3],
    pub active_idx: usize,
}

impl PluginExtensionBus {
    pub const fn new() -> Self {
        Self {
            plugins: [
                KernelPlugin {
                    code_name: "PLUGIN: AI_FRAME_GEN (FPS BOOST +40%)",
                    is_enabled: true,
                },
                KernelPlugin {
                    code_name: "PLUGIN: STEALTH_VPN_TUNNEL (ENCRYPTED)",
                    is_enabled: true,
                },
                KernelPlugin {
                    code_name: "PLUGIN: KERNEL_ANTICHEAT_ISOLATOR",
                    is_enabled: true,
                },
            ],
            active_idx: 0,
        }
    }

    /// Перемикає активний плагін ядра по колу
    pub fn cycle_plugin(&mut self) -> &'static str {
        self.active_idx = (self.active_idx + 1) % self.plugins.len();
        self.plugins[self.active_idx].code_name
    }
}
