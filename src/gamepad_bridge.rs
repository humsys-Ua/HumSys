#![allow(dead_code)]

use crate::scanner::PhantomTarget;

/// Профілі емуляції геймпада для різних операційних систем
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamepadEmulationMode {
    XboxXInput,      // Для ігор Windows (DirectInput / XInput)
    LinuxEvdevJoy,   // Для ігор та емуляторів Linux
    AndroidTouchPad, // Мапінг стіків геймпада на свайпи тачскріна Android
}

/// Універсальний міст ігрових контролерів мікроядра HumSys
pub struct UniversalGamepadBridge {
    pub current_mode: GamepadEmulationMode,
    pub is_connected: bool,
}

impl UniversalGamepadBridge {
    pub const fn new() -> Self {
        Self {
            current_mode: GamepadEmulationMode::XboxXInput,
            is_connected: true,
        }
    }

    /// Адаптує протокол геймпада під поточну активну Примару
    pub fn sync_with_os(&mut self, target: PhantomTarget) -> &'static str {
        self.current_mode = match target {
            PhantomTarget::WindowsPE => GamepadEmulationMode::XboxXInput,
            PhantomTarget::LinuxELF => GamepadEmulationMode::LinuxEvdevJoy,
            PhantomTarget::AndroidDEX => GamepadEmulationMode::AndroidTouchPad,
            _ => GamepadEmulationMode::XboxXInput,
        };

        match self.current_mode {
            GamepadEmulationMode::XboxXInput => "GAMEPAD: MAPPED TO WIN32 XBOX XINPUT",
            GamepadEmulationMode::LinuxEvdevJoy => "GAMEPAD: MAPPED TO LINUX EVDEV JOYSTICK",
            GamepadEmulationMode::AndroidTouchPad => "GAMEPAD: MAPPED TO ANDROID SCREEN TOUCH",
        }
    }
}
