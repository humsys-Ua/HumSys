#![allow(dead_code)]

use crate::font::draw_text;
use uefi::boot;
use uefi::proto::console::gop::{BltOp, BltPixel, GraphicsOutput};

/// Графічний екран завантаження HumSys OSforOS (до появи робочого столу)
pub struct BootSplashScreen;

impl BootSplashScreen {
    pub fn show_boot_sequence() {
        let Ok(gop_handle) = boot::get_handle_for_protocol::<GraphicsOutput>() else {
            return;
        };
        let Ok(mut gop) = boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle) else {
            return;
        };

        let (w, h) = gop.current_mode_info().resolution();
        let bg = BltPixel::new(12, 16, 28);
        let accent = BltPixel::new(56, 189, 248);
        let track = BltPixel::new(30, 41, 59);
        let white = BltPixel::new(241, 245, 249);
        let muted = BltPixel::new(148, 163, 184);

        let _ = gop.blt(BltOp::VideoFill {
            color: bg,
            dest: (0, 0),
            dims: (w, h),
        });

        let cx = w / 2;
        let cy = h / 2;

        // Логотип по центру екрана
        draw_text(&mut gop, "HUMSYS OSFOROS", cx.saturating_sub(110), cy.saturating_sub(50), white, 2);
        draw_text(&mut gop, "HUMAN CHAMELEON MICROKERNEL", cx.saturating_sub(108), cy.saturating_sub(22), muted, 1);

        let bar_w = 260usize;
        let bar_x = cx.saturating_sub(bar_w / 2);
        let bar_y = cy + 12;

        let _ = gop.blt(BltOp::VideoFill {
            color: track,
            dest: (bar_x, bar_y),
            dims: (bar_w, 6),
        });

        // Плавна анімація завантаження модулів
        for step in 1..=10 {
            let fill_w = (bar_w * step) / 10;
            let _ = gop.blt(BltOp::VideoFill {
                color: accent,
                dest: (bar_x, bar_y),
                dims: (fill_w, 6),
            });
            boot::stall(45_000);
        }
    }
}
