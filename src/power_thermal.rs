#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerProfile {
    HyperPerformance,
    BalancedAdaptive,
    EcoBattery,
}

pub struct PowerThermalController {
    pub profile: PowerProfile,
    pub package_temp_celsius: u8,
    pub allowed_gpu_cap_percent: u8,
}

impl PowerThermalController {
    pub const fn new() -> Self {
        Self {
            profile: PowerProfile::BalancedAdaptive,
            package_temp_celsius: 54,
            allowed_gpu_cap_percent: 80,
        }
    }

    pub fn cycle_profile(&mut self) -> &'static str {
        self.profile = match self.profile {
            PowerProfile::BalancedAdaptive => {
                self.allowed_gpu_cap_percent = 85;
                PowerProfile::HyperPerformance
            }
            PowerProfile::HyperPerformance => {
                self.allowed_gpu_cap_percent = 45;
                PowerProfile::EcoBattery
            }
            PowerProfile::EcoBattery => {
                self.allowed_gpu_cap_percent = 75;
                PowerProfile::BalancedAdaptive
            }
        };

        match self.profile {
            PowerProfile::HyperPerformance => "POWER: HYPER PERFORMANCE (GPU CAP 85%)",
            PowerProfile::BalancedAdaptive => "POWER: BALANCED ADAPTIVE (GPU CAP 75%)",
            PowerProfile::EcoBattery => "POWER: ECO BATTERY SAVER (GPU CAP 45%)",
        }
    }

    pub fn update_thermal(&mut self, current_temp: u8) -> bool {
        self.package_temp_celsius = current_temp;
        if current_temp >= 88 {
            self.allowed_gpu_cap_percent = 50;
            return true;
        }
        false
    }
}
