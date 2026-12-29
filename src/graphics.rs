#![allow(dead_code)]

use crate::scanner::PhantomTarget;
use uefi::boot;
use uefi::proto::console::gop::{BltOp, BltPixel, BltRegion, GraphicsOutput};

/// Опис вікна конкретної Примари на спільному робочому столі HumSys
#[derive(Debug, Clone, Copy)]
pub struct PhantomWindow {
    pub owner: PhantomTarget,
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub border_color: BltPixel,
}

/// Графічний композитор ядра, який керує фізичним екраном через UEFI GOP
pub struct Compositor;

impl Compositor {
    /// Ініціалізує графічний режим, заливає робочий стіл та малює ізольовані вікна Примар
    pub fn render_desktop(windows: &[PhantomWindow]) -> Result<(usize, usize), &'static str> {
        // Знаходимо протокол відеовиходу UEFI GOP
        let gop_handle = boot::get_handle_for_protocol::<GraphicsOutput>()
            .map_err(|_| "Не знайдено графічний адаптер UEFI GOP")?;

        let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle)
            .map_err(|_| "Не вдалося отримати доступ до фреймбуфера")?;

        let (screen_w, screen_h) = gop.current_mode_info().resolution();

        // 1. Малюємо фон робочого столу HumSys (глибокий темно-синій колір)
        let bg_color = BltPixel::new(15, 23, 42);
        let _ = gop.blt(BltOp::VideoFill {
            color: bg_color,
            dest: (0, 0),
            dims: (screen_w, screen_h),
        });

        // 2. Малюємо верхню панель диспетчера ядра
        let bar_color = BltPixel::new(249, 115, 22); // Фірмовий помаранчевий акцент Rust/HumSys
        let _ = gop.blt(BltOp::VideoFill {
            color: bar_color,
            dest: (0, 0),
            dims: (screen_w, 6),
        });

        // 3. Відображаємо вікна кожної активної Примари на єдиному полотні
        for win in windows {
            if win.x + win.width <= screen_w && win.y + win.height <= screen_h {
                // Рамка вікна (колір залежить від ОС-примари)
                let _ = gop.blt(BltOp::VideoFill {
                    color: win.border_color,
                    dest: (win.x, win.y),
                    dims: (win.width, win.height),
                });

                // Внутрішня робоча область вікна (ізольований буфер програми)
                if win.width > 8 && win.height > 28 {
                    let inner_bg = BltPixel::new(30, 41, 59);
                    let _ = gop.blt(BltOp::VideoFill {
                        color: inner_bg,
                        dest: (win.x + 4, win.y + 24),
                        dims: (win.width - 8, win.height - 28),
                    });
                }
            }
        }

        // Оновлюємо буфер екрана
        let _ = gop.blt(BltOp::BufferToVideo {
            buffer: &[],
            src: BltRegion::Full,
            dest: (0, 0),
            dims: (0, 0),
        });

        Ok((screen_w, screen_h))
    }
}

