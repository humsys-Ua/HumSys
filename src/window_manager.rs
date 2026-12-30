#![allow(dead_code)]

use crate::graphics::PhantomWindow;
use crate::scanner::PhantomTarget;
use uefi::proto::console::gop::BltPixel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    SplitTrio,
    FocusTheater,
}

pub struct DynamicWindowManager {
    pub mode: LayoutMode,
}

impl DynamicWindowManager {
    pub const fn new() -> Self {
        Self {
            mode: LayoutMode::SplitTrio,
        }
    }

    pub fn toggle_layout(&mut self) -> &'static str {
        self.mode = match self.mode {
            LayoutMode::SplitTrio => LayoutMode::FocusTheater,
            LayoutMode::FocusTheater => LayoutMode::SplitTrio,
        };
        match self.mode {
            LayoutMode::SplitTrio => "WM LAYOUT: SPLIT TRIO (ADAPTIVE SCREEN)",
            LayoutMode::FocusTheater => "WM LAYOUT: FOCUS THEATER (FULLSCREEN STAGE)",
        }
    }

    /// Пропорційно розраховує розміри вікон під будь-яку роздільну здатність (800x600 .. 4K)
    pub fn compute_windows(
        &self,
        active_idx: usize,
        screen_w: usize,
        screen_h: usize,
        win_p: PhantomTarget,
        lin_p: PhantomTarget,
        and_p: PhantomTarget,
    ) -> ([PhantomWindow; 3], (usize, usize, usize, usize)) {
        let org = BltPixel::new(249, 115, 22);
        let c_win = if active_idx == 0 { org } else { BltPixel::new(59, 130, 246) };
        let c_lin = if active_idx == 1 { org } else { BltPixel::new(168, 85, 247) };
        let c_and = if active_idx == 2 { org } else { BltPixel::new(34, 197, 94) };

        let margin = 16;
        let top_y = 44;
        let usable_h = screen_h.saturating_sub(top_y + 44);

        match self.mode {
            LayoutMode::SplitTrio => {
                let col_w = (screen_w.saturating_sub(margin * 4)) / 3;
                let win_h = (usable_h * 75) / 100;
                let x1 = margin;
                let x2 = margin * 2 + col_w;
                let x3 = margin * 3 + col_w * 2;

                let and_rect = (x3, top_y, col_w, win_h);
                let wins = [
                    PhantomWindow { owner: win_p, title: "WINDOWS PE", x: x1, y: top_y, width: col_w, height: win_h, border_color: c_win, gpu_load_percent: 70 },
                    PhantomWindow { owner: lin_p, title: "LINUX ELF", x: x2, y: top_y, width: col_w, height: win_h, border_color: c_lin, gpu_load_percent: 15 },
                    PhantomWindow { owner: and_p, title: "ANDROID DEX", x: and_rect.0, y: and_rect.1, width: and_rect.2, height: and_rect.3, border_color: c_and, gpu_load_percent: 15 },
                ];
                (wins, and_rect)
            }
            LayoutMode::FocusTheater => {
                let main_w = (screen_w * 64) / 100;
                let side_w = screen_w.saturating_sub(main_w + margin * 3);
                let side_x = margin * 2 + main_w;
                let half_h = (usable_h.saturating_sub(margin)) / 2;
                let y2 = top_y + half_h + margin;

                match active_idx {
                    0 => {
                        let and_rect = (side_x, y2, side_w, half_h);
                        let wins = [
                            PhantomWindow { owner: win_p, title: "WINDOWS PE [MAX]", x: margin, y: top_y, width: main_w, height: usable_h, border_color: c_win, gpu_load_percent: 80 },
                            PhantomWindow { owner: lin_p, title: "LINUX", x: side_x, y: top_y, width: side_w, height: half_h, border_color: c_lin, gpu_load_percent: 10 },
                            PhantomWindow { owner: and_p, title: "ANDROID", x: and_rect.0, y: and_rect.1, width: and_rect.2, height: and_rect.3, border_color: c_and, gpu_load_percent: 10 },
                        ];
                        (wins, and_rect)
                    }
                    1 => {
                        let and_rect = (side_x, y2, side_w, half_h);
                        let wins = [
                            PhantomWindow { owner: win_p, title: "WINDOWS", x: side_x, y: top_y, width: side_w, height: half_h, border_color: c_win, gpu_load_percent: 20 },
                            PhantomWindow { owner: lin_p, title: "LINUX ELF [MAX]", x: margin, y: top_y, width: main_w, height: usable_h, border_color: c_lin, gpu_load_percent: 65 },
                            PhantomWindow { owner: and_p, title: "ANDROID", x: and_rect.0, y: and_rect.1, width: and_rect.2, height: and_rect.3, border_color: c_and, gpu_load_percent: 15 },
                        ];
                        (wins, and_rect)
                    }
                    _ => {
                        let and_rect = (margin, top_y, main_w, usable_h);
                        let wins = [
                            PhantomWindow { owner: win_p, title: "WINDOWS", x: side_x, y: top_y, width: side_w, height: half_h, border_color: c_win, gpu_load_percent: 20 },
                            PhantomWindow { owner: lin_p, title: "LINUX", x: side_x, y: y2, width: side_w, height: half_h, border_color: c_lin, gpu_load_percent: 15 },
                            PhantomWindow { owner: and_p, title: "ANDROID DEX [MAX]", x: and_rect.0, y: and_rect.1, width: and_rect.2, height: and_rect.3, border_color: c_and, gpu_load_percent: 65 },
                        ];
                        (wins, and_rect)
                    }
                }
            }
        }
    }
}
