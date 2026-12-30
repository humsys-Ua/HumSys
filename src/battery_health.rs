#![allow(dead_code)]

/// Інтелектуальний контролер батареї та захисту від деградації акумулятора
pub struct SmartBatteryGuard {
    pub charge_percent: u8,
    pub conservation_80_limit: bool,
}

impl SmartBatteryGuard {
    pub const fn new() -> Self {
        Self {
            charge_percent: 82,
            conservation_80_limit: true,
        }
    }

    /// Перевіряє рівень заряду та перемикає режим збереження ресурсу батареї (80% Cap)
    pub fn toggle_conservation_mode(&mut self) -> &'static str {
        self.conservation_80_limit = !self.conservation_80_limit;
        if self.conservation_80_limit {
            "BATTERY: 80% CONSERVATION CAP ON (LONG LIFESPAN)"
        } else {
            "BATTERY: 100% FULL CHARGE MODE (MAX TRAVEL TIME)"
        }
    }
}
