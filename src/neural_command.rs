#![allow(dead_code)]

/// Складені макро-сценарії, які розпізнає ядро з природних запитів людини
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HumanIntent {
    ActivateGamingRig,  // Запит "PLAY" або "GAME": розгорнути Windows + XInput + Turbo GPU
    ActivateWorkSpace,  // Запит "WORK" або "STUDIO": 3 вікна + VFS + Clipboard
    ActivateVaultLock,  // Запит "LOCK" або "SAFE": крипто-сейф + снепшот
    None,
}

/// Інтелектуальний інтерпретатор намірів користувача
pub struct NeuralIntentParser;

impl NeuralIntentParser {
    /// Аналізує текст із консолі та визначає комплексний сценарій
    pub fn parse_intent(input: &str) -> HumanIntent {
        match input {
            "PLAY" | "GAME" | "BOOST" => HumanIntent::ActivateGamingRig,
            "WORK" | "STUDIO" | "DEV" => HumanIntent::ActivateWorkSpace,
            "LOCK" | "SAFE" | "SEAL" => HumanIntent::ActivateVaultLock,
            _ => HumanIntent::None,
        }
    }
}
