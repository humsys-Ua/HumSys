#![allow(dead_code)]

/// Режими розподілу вікон Примар між фізичними моніторами
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayTopology {
    SinglePrimary,      // Усі 3 ОС на одному екрані
    DualDedicatedGame,  // Гра Windows на головному моніторі, Linux+Android на другому
    TripleMatrix,       // Кожна операційна система на власному окремому моніторі
}

/// Контролер мульти-моніторної конфігурації UEFI GOP
pub struct MultiDisplayController {
    pub topology: DisplayTopology,
    pub detected_monitors: u8,
}

impl MultiDisplayController {
    pub const fn new() -> Self {
        Self {
            topology: DisplayTopology::SinglePrimary,
            detected_monitors: 2,
        }
    }

    /// Перемикає режим роботи кількох моніторів по колу
    pub fn cycle_topology(&mut self) -> &'static str {
        self.topology = match self.topology {
            DisplayTopology::SinglePrimary => DisplayTopology::DualDedicatedGame,
            DisplayTopology::DualDedicatedGame => DisplayTopology::TripleMatrix,
            DisplayTopology::TripleMatrix => DisplayTopology::SinglePrimary,
        };

        match self.topology {
            DisplayTopology::SinglePrimary => "DISPLAY: SINGLE UNIFIED SCREEN (3 OS)",
            DisplayTopology::DualDedicatedGame => "DISPLAY: DUAL (MON1: WIN GAME | MON2: LIN+AND)",
            DisplayTopology::TripleMatrix => "DISPLAY: TRIPLE MATRIX (1 OS PER MONITOR)",
        }
    }
}
