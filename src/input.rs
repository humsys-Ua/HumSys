#![allow(dead_code)]

use uefi::boot;
use uefi::proto::console::text::{Input, Key, ScanCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserAction {
    SwitchWindow,
    LaunchSelected,
    CrossCopyPaste,
    ToggleMute,
    CyclePowerMode,
    SaveSnapshot,
    InstallDrivers,
    ExitSystem,
    None,
}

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
                    match ch {
                        0x0009 => UserAction::SwitchWindow,
                        0x000D => UserAction::LaunchSelected,
                        0x0063 | 0x0043 => UserAction::CrossCopyPaste,
                        0x006D | 0x004D => UserAction::ToggleMute,
                        0x0070 | 0x0050 => UserAction::CyclePowerMode,
                        0x0073 | 0x0053 => UserAction::SaveSnapshot,
                        0x0069 | 0x0049 => UserAction::InstallDrivers,
                        _ => UserAction::None,
                    }
                }
                _ => UserAction::None,
            };
        }
        UserAction::None
    }
}
