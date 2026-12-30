#![allow(dead_code)]

use crate::hardware_beep::HardwareAcousticSignaler;
use crate::scanner::PhantomTarget;

/// Звуковий оформлювач середовища «Хамелеон» (PIT 8254 Chords)
pub struct AcousticThemePlayer;

impl AcousticThemePlayer {
    /// Програє фірмовий тринотний акорд при успішному завантаженні HumSys
    pub fn play_boot_melody(beeper: &HardwareAcousticSignaler) {
        beeper.emit_chime(523);  // Нота До (C5)
        beeper.emit_chime(659);  // Нота Мі (E5)
        beeper.emit_chime(1046); // Нота До октавою вище (C6)
    }

    /// Програє короткий звуковий відгук, характерний для обраної ОС
    pub fn play_os_feedback(beeper: &HardwareAcousticSignaler, target: PhantomTarget) {
        let freq = match target {
            PhantomTarget::WindowsPE => 880,  // Чистий тон A5
            PhantomTarget::LinuxELF => 440,   // Глибокий тон A4
            PhantomTarget::AndroidDEX => 1174, // Дзвінкий тон D6
            _ => 660,
        };
        beeper.emit_chime(freq);
    }
}
