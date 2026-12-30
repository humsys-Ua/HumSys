#![allow(dead_code)]

use uefi::proto::console::gop::BltPixel;

/// Режими адаптації зображення під зір людини
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EyeComfortMode {
    DaylightCrisp, // Денний режим високої чіткості
    NightWarmth,   // Вечірній теплий фільтр без синього світла
}

pub struct EyeComfortEngine {
    pub mode: EyeComfortMode,
}

impl EyeComfortEngine {
    pub const fn new() -> Self {
        Self {
            mode: EyeComfortMode::DaylightCrisp,
        }
    }

    /// Перемикає денний та нічний режим захисту зору
    pub fn toggle_mode(&mut self) -> &'static str {
        self.mode = match self.mode {
            EyeComfortMode::DaylightCrisp => EyeComfortMode::NightWarmth,
            EyeComfortMode::NightWarmth => EyeComfortMode::DaylightCrisp,
        };
        match self.mode {
            EyeComfortMode::DaylightCrisp => "EYE-CARE: DAYLIGHT CRISP CONTRAST ACTIVE",
            EyeComfortMode::NightWarmth => "EYE-CARE: NIGHT WARM BLUE-LIGHT SHIELD ON",
        }
    }

    /// Повертає оптимальний колір фону робочого столу під поточний режим зору
    pub fn desktop_backdrop(&self) -> BltPixel {
        match self.mode {
            EyeComfortMode::DaylightCrisp => BltPixel::new(15, 23, 42),
            EyeComfortMode::NightWarmth => BltPixel::new(28, 22, 18),
        }
    }
}
