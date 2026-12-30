#![allow(dead_code)]

use crate::scanner::PhantomTarget;
use uefi::proto::console::gop::{BltOp, BltPixel, GraphicsOutput};

/// Малює фірмову міні-іконку (16x16 пікселів) для кожної операційної системи
pub fn draw_os_icon(gop: &mut GraphicsOutput, target: PhantomTarget, x: usize, y: usize) {
    match target {
        PhantomTarget::WindowsPE => {
            // Класичні 4 квадратики Windows
            let c1 = BltPixel::new(239, 68, 68);   // Червоний
            let c2 = BltPixel::new(34, 197, 94);   // Зелений
            let c3 = BltPixel::new(59, 130, 246);  // Синій
            let c4 = BltPixel::new(234, 179, 8);   // Жовтий
            let _ = gop.blt(BltOp::VideoFill { color: c1, dest: (x, y), dims: (7, 7) });
            let _ = gop.blt(BltOp::VideoFill { color: c2, dest: (x + 9, y), dims: (7, 7) });
            let _ = gop.blt(BltOp::VideoFill { color: c3, dest: (x, y + 9), dims: (7, 7) });
            let _ = gop.blt(BltOp::VideoFill { color: c4, dest: (x + 9, y + 9), dims: (7, 7) });
        }
        PhantomTarget::LinuxELF => {
            // Контрастний знак терміналу Linux (>_)
            let amber = BltPixel::new(251, 191, 36);
            let dark = BltPixel::new(15, 23, 42);
            let _ = gop.blt(BltOp::VideoFill { color: dark, dest: (x, y), dims: (16, 16) });
            let _ = gop.blt(BltOp::VideoFill { color: amber, dest: (x + 3, y + 4), dims: (4, 4) });
            let _ = gop.blt(BltOp::VideoFill { color: amber, dest: (x + 8, y + 10), dims: (6, 3) });
        }
        PhantomTarget::AndroidDEX => {
            // Зелений робот Android (голова + антени)
            let green = BltPixel::new(163, 230, 53);
            let _ = gop.blt(BltOp::VideoFill { color: green, dest: (x + 3, y + 1), dims: (2, 3) });
            let _ = gop.blt(BltOp::VideoFill { color: green, dest: (x + 11, y + 1), dims: (2, 3) });
            let _ = gop.blt(BltOp::VideoFill { color: green, dest: (x + 2, y + 4), dims: (12, 10) });
        }
        _ => {}
    }
}

/// Малює візуальну шкалу завантаження ресурсу (Progress Bar)
pub fn draw_resource_bar(
    gop: &mut GraphicsOutput,
    x: usize,
    y: usize,
    width: usize,
    fill_percent: usize,
    bar_color: BltPixel,
) {
    let track_bg = BltPixel::new(15, 23, 42);
    let _ = gop.blt(BltOp::VideoFill {
        color: track_bg,
        dest: (x, y),
        dims: (width, 10),
    });

    let filled_w = (width * fill_percent.min(100)) / 100;
    if filled_w > 0 {
        let _ = gop.blt(BltOp::VideoFill {
            color: bar_color,
            dest: (x, y),
            dims: (filled_w, 10),
        });
    }
}
