#![allow(dead_code)]

use crate::graphics::PhantomWindow;
use crate::scanner::PhantomTarget;
use uefi::proto::console::gop::BltPixel;

/// Режими компонування вікон на робочому столі HumSys
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    SplitTrio,    // Три рівноправні вікна в ряд
    FocusTheater, // Активне вікно розгорнуто (500px), інші згорнуті збоку
}

/// Динамічний віконний менеджер мікроядра
pub struct DynamicWindowManager {
    pub mode: LayoutMode,
}

impl DynamicWindowManager {
    pub const fn new() -> Self {
        Self {
            mode: LayoutMode::SplitTrio,
        }
    }

    /// Перемикає режим вікон (Тріо <-> Розгорнутий фокус)
    pub fn toggle_layout(&mut self) -> &'static str {
        self.mode = match self.mode {
            LayoutMode::SplitTrio => LayoutMode::FocusTheater,
            LayoutMode::FocusTheater => LayoutMode::SplitTrio,
        };
        match self.mode {
            LayoutMode::SplitTrio => "WM LAYOUT: SPLIT TRIO (3 EQUAL WINDOWS)",
            LayoutMode::FocusTheater => "WM LAYOUT: FOCUS THEATER (ACTIVE MAXIMIZED)",
        }
    }

    /// Розраховує координати та розміри всіх трьох вікон залежно від активної ОС
    pub fn compute_windows(
        &self,
        active_idx: usize,
        win_p: PhantomTarget,
        lin_p: PhantomTarget,
        and_p: PhantomTarget,
    ) -> ([PhantomWindow; 3], (usize, usize, usize, usize)) {
        let org = BltPixel::new(249, 115, 22);
        let c_win = if active_idx == 0 { org } else { BltPixel::new(59, 130, 246) };
        let c_lin = if active_idx == 1 { org } else { BltPixel::new(168, 85, 247) };
        let c_and = if active_idx == 2 { org } else { BltPixel::new(34, 197, 94) };

        match self.mode {
            LayoutMode::SplitTrio => {
                let and_rect = (520, 55, 240, 260);
                let wins = [
                    PhantomWindow { owner: win_p, title: "WINDOWS PE", x: 20, y: 55, width: 240, height: 260, border_color: c_win, gpu_load_percent: 70 },
                    PhantomWindow { owner: lin_p, title: "LINUX ELF", x: 270, y: 55, width: 240, height: 260, border_color: c_lin, gpu_load_percent: 15 },
                    PhantomWindow { owner: and_p, title: "ANDROID DEX", x: and_rect.0, y: and_rect.1, width: and_rect.2, height: and_rect.3, border_color: c_and, gpu_load_percent: 15 },
                ];
                (wins, and_rect)
            }
            LayoutMode::FocusTheater => {
                // Активне вікно займає головну сцену (20, 50, 490, 380), інші два — збоку (525, ...)
                match active_idx {
                    0 => {
                        let and_rect = (525, 250, 235, 180);
                        let wins = [
                            PhantomWindow { owner: win_p, title: "WINDOWS PE [MAX]", x: 20, y: 50, width: 490, height: 380, border_color: c_win, gpu_load_percent: 80 },
                            PhantomWindow { owner: lin_p, title: "LINUX", x: 525, y: 50, width: 235, height: 185, border_color: c_lin, gpu_load_percent: 10 },
                            PhantomWindow { owner: and_p, title: "ANDROID", x: and_rect.0, y: and_rect.1, width: and_rect.2, height: and_rect.3, border_color: c_and, gpu_load_percent: 10 },
                        ];
                        (wins, and_rect)
                    }
                    1 => {
                        let and_rect = (525, 250, 235, 180);
                        let wins = [
                            PhantomWindow { owner: win_p, title: "WINDOWS", x: 525, y: 50, width: 235, height: 185, border_color: c_win, gpu_load_percent: 20 },
                            PhantomWindow { owner: lin_p, title: "LINUX ELF [MAX]", x: 20, y: 50, width: 490, height: 380, border_color: c_lin, gpu_load_percent: 65 },
                            PhantomWindow { owner: and_p, title: "ANDROID", x: and_rect.0, y: and_rect.1, width: and_rect.2, height: and_rect.3, border_color: c_and, gpu_load_percent: 15 },
                        ];
                        (wins, and_rect)
                    }
                    _ => {
                        let and_rect = (20, 50, 490, 380);
                        let wins = [
                            PhantomWindow { owner: win_p, title: "WINDOWS", x: 525, y: 50, width: 235, height: 185, border_color: c_win, gpu_load_percent: 20 },
                            PhantomWindow { owner: lin_p, title: "LINUX", x: 525, y: 250, width: 235, height: 180, border_color: c_lin, gpu_load_percent: 15 },
                            PhantomWindow { owner: and_p, title: "ANDROID DEX [MAX]", x: and_rect.0, y: and_rect.1, width: and_rect.2, height: and_rect.3, border_color: c_and, gpu_load_percent: 65 },
                        ];
                        (wins, and_rect)
                    }
                }
            }
        }
    }
}
