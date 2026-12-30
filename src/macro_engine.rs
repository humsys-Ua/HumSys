#![allow(dead_code)]

/// Складені користувацькі макроси автоматизації (One-Click Pipelines)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomationMacro {
    StreamAndPlay,   // Гра + Стрім + Турбо-мережа + Скріншот
    DeepFocusCoding, // Тихий режим + Розгортання Linux + Синхронізація VFS
    MorningBriefing, // Перевірка телеметрії + Очищення кешу + Sync профілю
}

pub struct UserMacroEngine {
    pub active_macro: AutomationMacro,
}

impl UserMacroEngine {
    pub const fn new() -> Self {
        Self {
            active_macro: AutomationMacro::StreamAndPlay,
        }
    }

    /// Перемикає та запускає наступний макрос автоматизації
    pub fn trigger_next_macro(&mut self) -> &'static str {
        self.active_macro = match self.active_macro {
            AutomationMacro::StreamAndPlay => AutomationMacro::DeepFocusCoding,
            AutomationMacro::DeepFocusCoding => AutomationMacro::MorningBriefing,
            AutomationMacro::MorningBriefing => AutomationMacro::StreamAndPlay,
        };

        match self.active_macro {
            AutomationMacro::StreamAndPlay => "MACRO: STREAM+PLAY (WIN MAX + QOS NET + CAPTURE)",
            AutomationMacro::DeepFocusCoding => "MACRO: DEEP CODING (LINUX FOCUS + MUTE + VFS)",
            AutomationMacro::MorningBriefing => "MACRO: BRIEFING (HUD + CACHE CLEAN + CLOUD SYNC)",
        }
    }
}
