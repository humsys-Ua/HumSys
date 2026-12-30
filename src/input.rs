#![allow(dead_code)]

use uefi::boot;
use uefi::proto::console::text::{Input, Key, ScanCode};

/// Дії користувача, які розпізнає мікроядро HumSys
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserAction {
    SwitchWindow,   // Перемкнути фокус між Примарами (Tab або Стрілки)
    LaunchSelected, // Запустити системний виклик активної програми (Enter)
    CrossCopyPaste, // Передати дані через спільний буфер обміну між ОС (Клавіша C)
    ToggleMute,     // Вимкнути/увімкнути звук активної Примари (Клавіша M)
    ExitSystem,     // Вихід із системи (Esc)
    None,           // Клавіш не натиснуто
}

/// Контролер введення для роботи з клавіатурою через UEFI
pub struct InputController;

impl InputController {
    pub fn poll_key() -> UserAction {
        let Ok(handle) = boot::get_handle_for_protocol::<Input>() else {
            return UserAction::None;
        };

        let Ok(mut input) = boot::open_protocol_exclusive::<Input>(handle) else {
            return UserAction::None;
        };

        if let Ok(Some(key)) = input.read_key() {
            return match key {
                Key::Special(ScanCode::ESCAPE) => UserAction::ExitSystem,
                Key::Special(ScanCode::LEFT) | Key::Special(ScanCode::RIGHT) => {
                    UserAction::SwitchWindow
                }
                Key::Printable(c) => {
                    let ch = u16::from(c);
                    if ch == 0x0009 {
                        UserAction::SwitchWindow
                    } else if ch == 0x000D {
                        UserAction::LaunchSelected
                    } else if ch == 0x0063 || ch == 0x0043 {
                        UserAction::CrossCopyPaste
                    } else if ch == 0x006D || ch == 0x004D {
                        UserAction::ToggleMute
                    } else {
                        UserAction::None
                    }
                }
                _ => UserAction::None,
            };
        }

        UserAction::None
    }
}
