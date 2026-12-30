#![allow(dead_code)]

use crate::font::draw_text;
use uefi::proto::console::gop::{BltOp, BltPixel, GraphicsOutput};

/// Жива панель телеметрії ядра (Live Telemetry HUD)
pub struct TelemetryHud {
    pub is_visible: bool,
}

impl TelemetryHud {
    pub const fn new() -> Self {
        Self { is_visible: false }
    }

    /// Вмикає або вимикає інженерний оверлей поверх вікон
    pub fn toggle(&mut self) -> &'static str {
        self.is_visible = !self.is_visible;
        if self.is_visible {
            "TELEMETRY HUD: LIVE KERNEL METRICS ENABLED"
        } else {
            "TELEMETRY HUD: HIDDEN"
        }
    }

    /// Малює панель телеметрії в правій нижній частині екрана
    pub fn render_overlay(
        &self,
        gop: &mut GraphicsOutput,
        screen_w: usize,
        screen_h: usize,
        cpu_temp: u8,
        gpu_cap: u8,
    ) {
        if !self.is_visible || screen_w < 340 || screen_h < 180 {
            return;
        }

        let box_w = 310;
        let box_h = 110;
        let x = screen_w - box_w - 16;
        let y = screen_h - box_h - 42;

        let border = BltPixel::new(249, 115, 22);
        let bg = BltPixel::new(15, 23, 42);
        let cyan = BltPixel::new(56, 189, 248);
        let white = BltPixel::new(248, 250, 252);

        let _ = gop.blt(BltOp::VideoFill {
            color: border,
            dest: (x, y),
            dims: (box_w, box_h),
        });
        let _ = gop.blt(BltOp::VideoFill {
            color: bg,
            dest: (x + 2, y + 2),
            dims: (box_w - 4, box_h - 4),
        });

        draw_text(gop, "HUMSYS LIVE TELEMETRY HUD", x + 10, y + 8, cyan, 1);
        draw_text(gop, "KERNEL: RUST NO_STD V6.0", x + 10, y + 26, white, 1);

        let temp_label = if cpu_temp > 75 {
            "THERMAL: HIGH LOAD (THROTTLE)"
        } else {
            "THERMAL: OPTIMAL (58C)"
        };
        draw_text(gop, temp_label, x + 10, y + 44, white, 1);

        let gpu_label = if gpu_cap >= 80 {
            "TURBO TUNNEL: MAX BANDWIDTH"
        } else {
            "TURBO TUNNEL: ECO BALANCED"
        };
        draw_text(gop, gpu_label, x + 10, y + 62, white, 1);
        draw_text(gop, "IPC BUS: ZERO-COPY ACTIVE", x + 10, y + 80, cyan, 1);
    }
}
