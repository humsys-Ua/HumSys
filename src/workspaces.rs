#![allow(dead_code)]

/// Готові профілі середовища «Хамелеон» під різні сценарії людини
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceScene {
    ProGaming,     // Максимальний фокус на іграх Windows + XInput
    CreatorStudio, // Баланс усіх 3 ОС + активний буфер обміну
    StealthTravel, // Економія батареї + крипто-захист в дорозі
}

pub struct SmartWorkspaceManager {
    pub current_scene: WorkspaceScene,
}

impl SmartWorkspaceManager {
    pub const fn new() -> Self {
        Self {
            current_scene: WorkspaceScene::CreatorStudio,
        }
    }

    /// Перемикає робочу сцену по колу
    pub fn cycle_scene(&mut self) -> &'static str {
        self.current_scene = match self.current_scene {
            WorkspaceScene::CreatorStudio => WorkspaceScene::ProGaming,
            WorkspaceScene::ProGaming => WorkspaceScene::StealthTravel,
            WorkspaceScene::StealthTravel => WorkspaceScene::CreatorStudio,
        };

        match self.current_scene {
            WorkspaceScene::ProGaming => "SCENE: PRO GAMING (WIN MAX + XINPUT + TURBO)",
            WorkspaceScene::CreatorStudio => "SCENE: CREATOR STUDIO (3-OS TRIO + VFS SYNC)",
            WorkspaceScene::StealthTravel => "SCENE: STEALTH TRAVEL (ECO POWER + VAULT)",
        }
    }
}
