#![allow(dead_code)]

use uefi::boot;
use uefi::proto::console::text::{Input, Key, ScanCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserAction {
    None,
    ToggleSystemOverlay,
    AppTextChar(char),
    SwitchWindow,
    ListUp,
    ListDown,
    CycleDockApp,
    InstallDrivers,
    CrossCopyPaste,
    ToggleMute,
    CyclePowerMode,
    SaveSnapshot,
    LaunchSelected,
    FetchLibraries,
    SyncPortableProfile,
    InspectVfsPath,
    ToggleWindowLayout,
    ToggleTelemetryHud,
    CycleKernelPlugin,
    ToggleCryptoSeal,
    TriggerAiBoost,
    SyncGamepadBridge,
    CycleWorkspace,
    CaptureScreenshot,
    ProbeNetworkStack,
    VerifyHumanBio,
    CycleDisplayTopology,
    RunAutomationMacro,
    ScanUsbHotplug,
    ToggleHybridSleep,
    ToggleBatteryLimit,
    ToggleWirelessMesh,
    ToggleNeuralNpu,
    ToggleEyeComfort,
    VerifyOtaSlot,
    ToggleFocusShield,
    EngageSovereignHarmony,
    ExitSystem,
}

pub struct InputController {
    pub system_command_mode: bool,
    pub tab_held_mode: bool,
}

impl InputController {
    pub const fn new() -> Self {
        Self {
            system_command_mode: false,
            tab_held_mode: false,
        }
    }

    pub fn poll_key(&mut self) -> UserAction {
        let Ok(handle) = boot::get_handle_for_protocol::<Input>() else {
            return UserAction::None;
        };
        let Ok(mut input) = boot::open_protocol_exclusive::<Input>(handle) else {
            return UserAction::None;
        };
        let Ok(Some(key)) = input.read_key() else {
            return UserAction::None;
        };

        match key {
            Key::Special(ScanCode::FUNCTION_12) => {
                self.system_command_mode = !self.system_command_mode;
                UserAction::ToggleSystemOverlay
            }
            Key::Special(ScanCode::ESCAPE) => UserAction::ExitSystem,
            Key::Special(ScanCode::UP) => UserAction::ListUp,
            Key::Special(ScanCode::DOWN) => UserAction::ListDown,
            Key::Special(ScanCode::LEFT) | Key::Special(ScanCode::RIGHT) => {
                if self.tab_held_mode || self.system_command_mode {
                    self.tab_held_mode = false;
                    UserAction::SwitchWindow
                } else {
                    UserAction::None
                }
            }
            Key::Special(ScanCode::FUNCTION_1) => UserAction::SwitchWindow,
            Key::Printable(ch) => {
                let c = char::from(ch);
                if c == '\t' {
                    self.tab_held_mode = true;
                    return UserAction::SwitchWindow;
                }
                if c == '\r' || c == '\n' {
                    self.system_command_mode = false;
                    self.tab_held_mode = false;
                    return UserAction::LaunchSelected;
                }
                if self.system_command_mode {
                    self.system_command_mode = false;
                    match c.to_ascii_uppercase() {
                        '0' => UserAction::EngageSovereignHarmony,
                        '3' => UserAction::ToggleFocusShield,
                        '4' => UserAction::VerifyOtaSlot,
                        '1' => UserAction::ToggleEyeComfort,
                        '2' => UserAction::ToggleNeuralNpu,
                        'Y' => UserAction::ToggleWirelessMesh,
                        'Q' => UserAction::ToggleBatteryLimit,
                        'Z' => UserAction::ToggleHybridSleep,
                        'X' => UserAction::ScanUsbHotplug,
                        'J' => UserAction::RunAutomationMacro,
                        'O' => UserAction::CycleDisplayTopology,
                        'H' => UserAction::VerifyHumanBio,
                        'N' => UserAction::ProbeNetworkStack,
                        'R' => UserAction::CaptureScreenshot,
                        'B' => UserAction::CycleWorkspace,
                        'G' => UserAction::SyncGamepadBridge,
                        'A' => UserAction::TriggerAiBoost,
                        'K' => UserAction::ToggleCryptoSeal,
                        'E' => UserAction::CycleKernelPlugin,
                        'T' => UserAction::ToggleTelemetryHud,
                        'W' => UserAction::ToggleWindowLayout,
                        'V' => UserAction::InspectVfsPath,
                        'U' => UserAction::SyncPortableProfile,
                        'F' => UserAction::FetchLibraries,
                        'L' => UserAction::CycleDockApp,
                        'I' => UserAction::InstallDrivers,
                        'C' => UserAction::CrossCopyPaste,
                        'M' => UserAction::ToggleMute,
                        'P' => UserAction::CyclePowerMode,
                        'S' => UserAction::SaveSnapshot,
                        _ => UserAction::None,
                    }
                } else {
                    self.tab_held_mode = false;
                    UserAction::AppTextChar(c)
                }
            }
            _ => UserAction::None,
        }
    }
}
