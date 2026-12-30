#![allow(dead_code)]

use uefi::boot;
use uefi::proto::console::text::{Input, Key, ScanCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserAction {
    SwitchWindow,
    ToggleSystemOverlay,
    LaunchSelected,
    CrossCopyPaste,
    ToggleMute,
    CyclePowerMode,
    SaveSnapshot,
    InstallDrivers,
    FetchLibraries,
    CycleDockApp,
    ToggleWindowLayout,
    InspectVfsPath,
    SyncPortableProfile,
    CycleKernelPlugin,
    ToggleTelemetryHud,
    ToggleCryptoSeal,
    SyncGamepadBridge,
    TriggerAiBoost,
    CaptureScreenshot,
    CycleWorkspace,
    ProbeNetworkStack,
    CycleDisplayTopology,
    VerifyHumanBio,
    RunAutomationMacro,
    ScanUsbHotplug,
    ToggleHybridSleep,
    ToggleWirelessMesh,
    ToggleBatteryLimit,
    ToggleEyeComfort,
    ToggleNeuralNpu,
    ToggleFocusShield,
    VerifyOtaSlot,
    EngageSovereignHarmony, // F12 -> 0 (Режим повної гармонії v20.0)
    AppTextChar(char),
    ExitSystem,
    None,
}

pub struct InputController {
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
                Key::Special(ScanCode::FUNCTION_12) => {
                    self.system_command_mode = !self.system_command_mode;
                    UserAction::ToggleSystemOverlay
                }
                Key::Special(ScanCode::FUNCTION_1)
                | Key::Special(ScanCode::LEFT)
                | Key::Special(ScanCode::RIGHT) => UserAction::SwitchWindow,

                Key::Printable(c) => {
                    let ch_code = u16::from(c);
                    if ch_code == 0x000D {
                        return UserAction::LaunchSelected;
                    }

                    if self.system_command_mode {
                        self.system_command_mode = false;
                        return match ch_code {
                            0x0063 | 0x0043 => UserAction::CrossCopyPaste,
                            0x006D | 0x004D => UserAction::ToggleMute,
                            0x0070 | 0x0050 => UserAction::CyclePowerMode,
                            0x0073 | 0x0053 => UserAction::SaveSnapshot,
                            0x0069 | 0x0049 => UserAction::InstallDrivers,
                            0x0064 | 0x0044 => UserAction::FetchLibraries,
                            0x006C | 0x004C => UserAction::CycleDockApp,
                            0x0077 | 0x0057 => UserAction::ToggleWindowLayout,
                            0x0076 | 0x0056 => UserAction::InspectVfsPath,
                            0x0075 | 0x0055 => UserAction::SyncPortableProfile,
                            0x0065 | 0x0045 => UserAction::CycleKernelPlugin,
                            0x0074 | 0x0054 => UserAction::ToggleTelemetryHud,
                            0x006B | 0x004B => UserAction::ToggleCryptoSeal,
                            0x0067 | 0x0047 => UserAction::SyncGamepadBridge,
                            0x0061 | 0x0041 => UserAction::TriggerAiBoost,
                            0x0072 | 0x0052 => UserAction::CaptureScreenshot,
                            0x0062 | 0x0042 => UserAction::CycleWorkspace,
                            0x006E | 0x004E => UserAction::ProbeNetworkStack,
                            0x006F | 0x004F => UserAction::CycleDisplayTopology,
                            0x0068 | 0x0048 => UserAction::VerifyHumanBio,
                            0x006A | 0x004A => UserAction::RunAutomationMacro,
                            0x0078 | 0x0058 => UserAction::ScanUsbHotplug,
                            0x007A | 0x005A => UserAction::ToggleHybridSleep,
                            0x0079 | 0x0059 => UserAction::ToggleWirelessMesh,
                            0x0071 | 0x0051 => UserAction::ToggleBatteryLimit,
                            0x0031 => UserAction::ToggleEyeComfort,
                            0x0032 => UserAction::ToggleNeuralNpu,
                            0x0033 => UserAction::ToggleFocusShield,
                            0x0034 => UserAction::VerifyOtaSlot,
                            0x0030 => UserAction::EngageSovereignHarmony,
                            _ => UserAction::None,
                        };
                    }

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
