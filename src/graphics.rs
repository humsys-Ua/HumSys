#![allow(dead_code)]

use crate::font::draw_text;
use crate::scanner::PhantomTarget;
use uefi::boot;
use uefi::proto::console::gop::{BltOp, BltPixel, BltRegion, GraphicsOutput};

/// Опис вікна конкретної Примари на спільному робочому столі HumSys
#[derive(Debug, Clone, Copy)]
pub struct PhantomWindow {
    pub owner: PhantomTarget,
    pub title: &'static str,
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub border_color: BltPixel,
}

/// Графічний композитор ядра, який керує фізичним екраном через UEFI GOP
pub struct Compositor;

impl Compositor {
    /// Малює робочий стіл, вікна Примар із заголовками та рядок стану ядра
    pub fn render_desktop(
        windows: &[PhantomWindow],
        status_line: &str,
    ) -> Result<(usize, usize), &'static str> {
        let gop_handle = boot::get_handle_for_protocol::<GraphicsOutput>()
            .map_err(|_| "Не знайдено графічний адаптер UEFI GOP")?;

        let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle)
            .map_err(|_| "Не вдалося отримати доступ до фреймбуфера")?;

        let (screen_w, screen_h) = gop.current_mode_info().resolution();
        let white = BltPixel::new(248, 250, 252);

        // 1. Фон робочого столу HumSys
        let bg_color = BltPixel::new(15, 23, 42);
        let _ = gop.blt(BltOp::VideoFill {
            color: bg_color,
            dest: (0, 0),
            dims: (screen_w, screen_h),
        });

        // 2. Верхня панель диспетчера ядра з назвою ОС
        let bar_color = BltPixel::new(249, 115, 22);
        let _ = gop.blt(BltOp::VideoFill {
            color: bar_color,
            dest: (0, 0),
            dims: (screen_w, 28),
        });
        draw_text(&mut gop, "HUMSYS OS V0.8 - RUST MICROKERNEL", 16, 6, white, 2);

        // 3. Вікна кожної активної Примари із текстовими заголовками
        for win in windows {
            if win.x + win.width <= screen_w && win.y + win.height <= screen_h {
                // Рамка та шапка вікна
                let _ = gop.blt(BltOp::VideoFill {
                    color: win.border_color,
                    dest: (win.x, win.y),
                    dims: (win.width, win.height),
                });

                // Заголовок Примари у шапці вікна
                draw_text(&mut gop, win.title, win.x + 10, win.y + 6, white, 2);

                // Внутрішня робоча область вікна
                if win.width > 8 && win.height > 32 {
                    let inner_bg = BltPixel::new(30, 41, 59);
                    let _ = gop.blt(BltOp::VideoFill {
                        color: inner_bg,
                        dest: (win.x + 4, win.y + 28),
                        dims: (win.width - 8, win.height - 32),
                    });

                    let info_label = match win.owner {
                        PhantomTarget::WindowsPE => "DIRECTX TURBO TUNNEL: 80% GPU",
                        PhantomTarget::LinuxELF => "POSIX SAFE BUS: 20% GPU",
                        _ => "SANDBOX READY",
                    };
                    draw_text(&mut gop, info_label, win.x + 14, win.y + 44, white, 1);
                }
            }
        }

        // 4. Нижній рядок стану (Status Bar)
        if screen_h > 36 {
            let status_bg = BltPixel::new(30, 41, 59);
            let _ = gop.blt(BltOp::VideoFill {
                color: status_bg,
                dest: (0, screen_h - 32),
                dims: (screen_w, 32),
            });
            draw_text(&mut gop, status_line, 16, screen_h - 24, white, 2);
        }

        let _ = gop.blt(BltOp::BufferToVideo {
            buffer: &[],
            src: BltRegion::Full,
            dest: (0, 0),
            dims: (0, 0),
        });

        Ok((screen_w, screen_h))
    }
}
