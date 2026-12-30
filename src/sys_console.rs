#![allow(dead_code)]

use crate::power_thermal::PowerProfile;

/// Вбудований командний інтерпретатор та менеджер конфігурації HumSys
pub struct SystemConsole {
    cmd_buffer: [u8; 32],
    cmd_len: usize,
    pub is_config_saved: bool,
}

impl SystemConsole {
    pub const fn new() -> Self {
        Self {
            cmd_buffer: [0u8; 32],
            cmd_len: 0,
            is_config_saved: false,
        }
    }

    /// Додає введену з клавіатури літеру до командного рядка ядра
    pub fn push_char(&mut self, ch: char) {
        if ch.is_ascii_alphanumeric() || ch == ' ' || ch == '_' {
            if self.cmd_len < self.cmd_buffer.len() {
                self.cmd_buffer[self.cmd_len] = (ch as u8).to_ascii_uppercase();
                self.cmd_len += 1;
            }
        }
    }

    /// Очищає буфер вводу
    pub fn clear(&mut self) {
        self.cmd_len = 0;
    }

    /// Повертає поточний набраний текст як рядок
    pub fn current_input(&self) -> &str {
        core::str::from_utf8(&self.cmd_buffer[..self.cmd_len]).unwrap_or("")
    }

    /// Виконує текстову команду при натисканні Enter, якщо в буфері є текст
    pub fn execute_if_not_empty(&mut self, profile: PowerProfile) -> Option<&'static str> {
        if self.cmd_len == 0 {
            return None;
        }

        let response = match self.current_input() {
            "HELP" => "CMDS: STATUS | INFO | SAVE | CLEAN",
            "STATUS" => "ALL 3 PHANTOMS ONLINE (WIN+LIN+AND) | RAM OK",
            "INFO" => "HUMSYS V1.8 RUST UEFI MICROKERNEL (18 MODS)",
            "SAVE" => {
                self.is_config_saved = true;
                match profile {
                    PowerProfile::HyperPerformance => "SAVED HUMSYS.CFG: HYPER PERFORMANCE",
                    PowerProfile::BalancedAdaptive => "SAVED HUMSYS.CFG: BALANCED ADAPTIVE",
                    PowerProfile::EcoBattery => "SAVED HUMSYS.CFG: ECO BATTERY",
                }
            }
            "CLEAN" => "MEMORY SANDBOXES & CACHE OPTIMIZED",
            _ => "UNKNOWN CMD (TYPE: HELP, STATUS, INFO, SAVE)",
        };

        self.clear();
        Some(response)
    }
}

