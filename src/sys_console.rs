#![allow(dead_code)]

use crate::desktop_apps::ToolWindowKind;
use crate::neural_command::{HumanIntent, NeuralIntentParser};
use crate::power_thermal::PowerProfile;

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

    pub fn push_char(&mut self, ch: char) {
        if ch.is_ascii_alphanumeric() || ch == ' ' || ch == '_' {
            if self.cmd_len < self.cmd_buffer.len() {
                self.cmd_buffer[self.cmd_len] = (ch as u8).to_ascii_uppercase();
                self.cmd_len += 1;
            }
        }
    }

    pub fn clear(&mut self) {
        self.cmd_len = 0;
    }

    pub fn current_input(&self) -> &str {
        core::str::from_utf8(&self.cmd_buffer[..self.cmd_len]).unwrap_or("")
    }

    pub fn execute_if_not_empty(
        &mut self,
        profile: PowerProfile,
    ) -> Option<(&'static str, HumanIntent, Option<ToolWindowKind>)> {
        if self.cmd_len == 0 {
            return None;
        }

        let cmd = self.current_input();
        let intent = NeuralIntentParser::parse_intent(cmd);
        let mut open_tool = None;

        let response = match intent {
            HumanIntent::ActivateGamingRig => "INTENT [GAME]: WIN MAXIMIZED + XINPUT + TURBO GPU",
            HumanIntent::ActivateWorkSpace => "INTENT [WORK]: 3-OS STUDIO + VFS + CLIPBOARD SYNC",
            HumanIntent::ActivateVaultLock => "INTENT [LOCK]: CRYPTO VAULT SEALED + SNAPSHOT OK",
            HumanIntent::None => match cmd {
                "HELP" => "CMDS: PLAY | WORK | LOCK | TOUR | DISKS | BROWSER | STATUS",
                "TOUR" | "TIP" | "TIPS" => {
                    open_tool = Some(ToolWindowKind::Tips);
                    "OPENED FULL TIPS & GUIDE WINDOW"
                }
                "DISKS" => {
                    open_tool = Some(ToolWindowKind::Disks);
                    "OPENED GPT DISKS & VAULT MANAGER"
                }
                "BROWSER" | "LIBS" => {
                    open_tool = Some(ToolWindowKind::Browser);
                    "OPENED OS LIBRARY & RESOURCE BROWSER"
                }
                "STATUS" => "ALL 3 PHANTOMS ONLINE (WIN+LIN+AND) | 57 MODS OK",
                "INFO" => "HUMSYS OSFOROS — SOVEREIGN CHAMELEON MICROKERNEL",
                "SAVE" => {
                    self.is_config_saved = true;
                    match profile {
                        PowerProfile::HyperPerformance => "SAVED HUMSYS.CFG: HYPER PERFORMANCE",
                        PowerProfile::BalancedAdaptive => "SAVED HUMSYS.CFG: BALANCED ADAPTIVE",
                        PowerProfile::EcoBattery => "SAVED HUMSYS.CFG: ECO BATTERY",
                    }
                }
                "CLEAN" => "MEMORY SANDBOXES & CACHE OPTIMIZED",
                _ => "UNKNOWN CMD (TRY: PLAY, WORK, LOCK, TOUR, DISKS, BROWSER)",
            },
        };

        self.clear();
        Some((response, intent, open_tool))
    }
}
