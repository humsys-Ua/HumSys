#![allow(dead_code)]

use crate::scanner::PhantomTarget;
use uefi::proto::console::gop::BltPixel;

/// Профіль мімікрії «Хамелеон»: колір панелі ядра та назва активного середовища
#[derive(Debug, Clone, Copy)]
pub struct ChameleonSkin {
    pub accent_color: BltPixel,
    pub header_banner: &'static str,
}

/// Двигун візуальної та поведінкової адаптації під потреби людини
pub struct ChameleonEngine;

impl ChameleonEngine {
    /// Підлаштовує колір системної панелі та заголовок ядра під поточну активну ОС
    pub fn adapt_to_target(active_os: PhantomTarget) -> ChameleonSkin {
        match active_os {
            PhantomTarget::WindowsPE => ChameleonSkin {
                accent_color: BltPixel::new(37, 99, 235), // Глибокий синій (Windows Mode)
                header_banner: "HUMSYS CHAMELEON [WIN32/DIRECTX MODE]",
            },
            PhantomTarget::LinuxELF => ChameleonSkin {
                accent_color: BltPixel::new(147, 51, 234), // Фіолетовий (Linux POSIX Mode)
                header_banner: "HUMSYS CHAMELEON [LINUX/VULKAN MODE]",
            },
            PhantomTarget::AndroidDEX => ChameleonSkin {
                accent_color: BltPixel::new(22, 163, 74), // Смарагдовий (Android Touch Mode)
                header_banner: "HUMSYS CHAMELEON [ANDROID TOUCH MODE]",
            },
            _ => ChameleonSkin {
                accent_color: BltPixel::new(249, 115, 22), // Базовий помаранчевий Rust
                header_banner: "HUMSYS CHAMELEON - HUMAN SYSTEM CORE",
            },
        }
    }
}
