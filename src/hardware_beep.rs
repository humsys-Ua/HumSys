#![allow(dead_code)]

use core::arch::asm;

/// Апаратний драйвер системного спікера через порти материнської плати (PIT 8254)
pub struct HardwareAcousticSignaler {
    pub sound_feedback_enabled: bool,
}

impl HardwareAcousticSignaler {
    pub const fn new() -> Self {
        Self {
            sound_feedback_enabled: true,
        }
    }

    /// Генерує короткий тактильний звуковий імпульс через порти x86_64 I/O
    pub fn emit_chime(&self, frequency_hz: u32) {
        if !self.sound_feedback_enabled || frequency_hz == 0 {
            return;
        }

        #[cfg(target_arch = "x86_64")]
        unsafe {
            let divisor: u16 = (1_193_180 / frequency_hz) as u16;
            // Налаштовуємо канал 2 програмованого таймера 8254 (порт 0x43)
            asm!("out 0x43, al", in("al") 0xB6u8, options(nomem, nostack));
            asm!("out 0x42, al", in("al") (divisor & 0xFF) as u8, options(nomem, nostack));
            asm!("out 0x42, al", in("al") (divisor >> 8) as u8, options(nomem, nostack));

            // Вмикаємо динамік через порт 0x61
            let mut tmp: u8;
            asm!("in al, 0x61", out("al") tmp, options(nomem, nostack));
            if (tmp & 3) != 3 {
                asm!("out 0x61, al", in("al") (tmp | 3), options(nomem, nostack));
            }

            // Коротка затримка імпульсу
            for _ in 0..50_000 {
                core::hint::spin_loop();
            }

            // Вимикаємо динамік
            asm!("in al, 0x61", out("al") tmp, options(nomem, nostack));
            asm!("out 0x61, al", in("al") (tmp & 0xFC), options(nomem, nostack));
        }
    }
}
