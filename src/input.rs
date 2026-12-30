#![allow(dead_code)]

use uefi::boot;
use uefi::proto::console::text::{Input, Key, ScanCode};

/// Дії користувача з розділенням на звичайний набір тексту та системні команди ядра
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserAction {
    SwitchWindow,          // Перемкнути вікно (F1 або Стрілки Вліво/Вправо)
    ToggleSystemOverlay,   // Увімкнути/вимкнути системний режим команд (F12 — Host Key)
    LaunchSelected,        // Enter
    CrossCopyPaste,        // Тільки в системному режимі: C
    ToggleMute,            // Тільки в системному режимі: M
    CyclePowerMode,        // Тільки в системному режимі: P
    SaveSnapshot,          // Тільки в системному режимі: S
    InstallDrivers,        // Тільки в системному режимі: I
    AppTextChar(char),     // Звичайна літера для друку всередині програми (не чіпає ядро!)
    ExitSystem,            // Esc
    None,
}

pub struct InputController {
    /// Чи активовано зараз системний пульт ядра (через F12)
    pub system_command_mode: bool,
}

impl InputController {
    pub const fn new() -> Self {
        Self {
            system_command_mode: false,
        }
    }

    pub fn poll_key(&mut self) -> UserAction {
        let Ok(handle) = boot::get_handle_for_protocol::<Input>() else {
            return UserAction::None;
        };
        let Ok(mut input) = boot::open_protocol_exclusive::<Input>(handle) else {
            return UserAction::None;
        };

        if let Ok(Some(key)) = input.read_key() {
            return match key {
                Key::Special(ScanCode::ESCAPE) => {
                    self.system_command_mode = false;
                    UserAction::ExitSystem
                }
                // F12 — системний ключ ядра (Host Key)
                Key::Special(ScanCode::FUNCTION_12) => {
                    self.system_command_mode = !self.system_command_mode;
                    UserAction::ToggleSystemOverlay
                }
                // F1 або стрілки Вліво/Вправо — швидке перемикання вікон
                Key::Special(ScanCode::FUNCTION_1)
                | Key::Special(ScanCode::LEFT)
                | Key::Special(ScanCode::RIGHT) => UserAction::SwitchWindow,

                Key::Printable(c) => {
                    let ch_code = u16::from(c);
                    if ch_code == 0x000D {
                        return UserAction::LaunchSelected;
                    }

                    // Якщо увімкнено системний режим (після F12) — виконуємо команду ядра і повертаємось у режим друку
                    if self.system_command_mode {
                        self.system_command_mode = false;
                        return match ch_code {
                            0x0063 | 0x0043 => UserAction::CrossCopyPaste,
                            0x006D | 0x004D => UserAction::ToggleMute,
                            0x0070 | 0x0050 => UserAction::CyclePowerMode,
                            0x0073 | 0x0053 => UserAction::SaveSnapshot,
                            0x0069 | 0x0049 => UserAction::InstallDrivers,
                            _ => UserAction::None,
                        };
                    }

                    // Інакше — це звичайний набір тексту для активної програми!
                    if let Some(real_char) = char::from_u32(ch_code as u32) {
                        return UserAction::AppTextChar(real_char);
                    }
                    UserAction::None
                }
                _ => UserAction::None,
            };
        }

        UserAction::None
    }
}
