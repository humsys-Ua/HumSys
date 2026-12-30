#![allow(dead_code)]

use crate::scanner::PhantomTarget;

/// Елемент єдиного меню швидкого запуску програм різних ОС
#[derive(Debug, Clone, Copy)]
pub struct DockAppEntry {
    pub title: &'static str,
    pub os_type: PhantomTarget,
    pub is_running: bool,
}

/// Єдина док-панель швидкого запуску («Встановив і користуйся»)
pub struct UnifiedAppDock {
    pub entries: [DockAppEntry; 3],
    pub selected_idx: usize,
}

impl UnifiedAppDock {
    pub const fn new() -> Self {
        Self {
            entries: [
                DockAppEntry {
                    title: "CYBER_GAME.EXE (WIN)",
                    os_type: PhantomTarget::WindowsPE,
                    is_running: true,
                },
                DockAppEntry {
                    title: "BLENDER_STUDIO.ELF (LIN)",
                    os_type: PhantomTarget::LinuxELF,
                    is_running: true,
                },
                DockAppEntry {
                    title: "TELEGRAM_MOBILE.APK (AND)",
                    os_type: PhantomTarget::AndroidDEX,
                    is_running: true,
                },
            ],
            selected_idx: 0,
        }
    }

    /// Перемикає обраний додаток у док-панелі та повертає його статус
    pub fn cycle_app(&mut self) -> &'static str {
        self.selected_idx = (self.selected_idx + 1) % self.entries.len();
        self.entries[self.selected_idx].title
    }
}
