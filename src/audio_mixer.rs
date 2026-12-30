#![allow(dead_code)]

use crate::scanner::PhantomTarget;

/// Віртуальний аудіоканал конкретної Примари
#[derive(Debug, Clone, Copy)]
pub struct AudioChannel {
    pub owner: PhantomTarget,
    pub volume_percent: u8, // Гучність від 0 до 100
    pub is_muted: bool,
    pub sample_rate_hz: u32, // Наприклад, 48000 Гц
}

/// Апаратний аудіомікшер мікроядра HumSys
pub struct RustAudioMixer {
    channels: [Option<AudioChannel>; 8],
    master_volume: u8,
}

impl RustAudioMixer {
    pub const fn new() -> Self {
        Self {
            channels: [None; 8],
            master_volume: 100,
        }
    }

    /// Реєструє новий віртуальний звуковий потік для ОС-примари
    pub fn register_stream(
        &mut self,
        owner: PhantomTarget,
        initial_volume: u8,
        sample_rate_hz: u32,
    ) -> Result<usize, &'static str> {
        for (idx, slot) in self.channels.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(AudioChannel {
                    owner,
                    volume_percent: initial_volume.min(100),
                    is_muted: false,
                    sample_rate_hz,
                });
                return Ok(idx);
            }
        }
        Err("Усі аудіоканали мікшера зайняті")
    }

    /// Розумне приглушення (Auto-Ducking): притишує інші системи при важливому сигналі
    pub fn trigger_priority_ducking(&mut self, priority_owner: PhantomTarget) -> &'static str {
        for ch in self.channels.iter_mut().flatten() {
            if ch.owner == priority_owner {
                ch.volume_percent = 100;
                ch.is_muted = false;
            } else {
                // Притишуємо фонові потоки інших ОС до 25%
                ch.volume_percent = 25;
            }
        }
        "AUDIO [AUTO-DUCKING]: PRIORITY STREAM AT 100%, OTHERS AT 25%"
    }

    /// Вимикає або вмикає звук (Mute) для обраної Примари
    pub fn toggle_mute(&mut self, owner: PhantomTarget) -> &'static str {
        for ch in self.channels.iter_mut().flatten() {
            if ch.owner == owner {
                ch.is_muted = !ch.is_muted;
                return if ch.is_muted {
                    "AUDIO: ACTIVE PHANTOM MUTED"
                } else {
                    "AUDIO: ACTIVE PHANTOM UNMUTED"
                };
            }
        }
        "AUDIO: CHANNEL NOT FOUND"
    }
}
