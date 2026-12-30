#![allow(dead_code)]

use crate::chameleon::ChameleonSkin;
use crate::font::draw_text;
use crate::rtc_clock::HardwareClock;
use crate::scanner::PhantomTarget;
use crate::telemetry_hud::TelemetryHud;
use crate::ui_widgets::{draw_os_icon, draw_resource_bar};
use uefi::boot;
use uefi::proto::console::gop::{BltOp, BltPixel, BltRegion, GraphicsOutput};

#[derive(Debug, Clone, Copy)]
pub struct PhantomWindow {
    pub owner: PhantomTarget,
    pub title: &'static str,
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub border_color: BltPixel,
    pub gpu_load_percent: usize,
}

pub struct Compositor;

impl Compositor {
    pub fn render_desktop(
        windows: &[PhantomWindow],
        status_line: &str,
        cursor: (usize, usize),
        skin: ChameleonSkin,
        hud: &TelemetryHud,
        cpu_temp: u8,
        gpu_cap: u8,
        backdrop_color: BltPixel,
    ) -> Result<(usize, usize), &'static str> {
        let gop_handle = boot::get_handle_for_protocol::<GraphicsOutput>()
            .map_err(|_| "Не знайдено графічний адаптер UEFI GOP")?;

        let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle)
            .map_err(|_| "Не вдалося отримати доступ до фреймбуфера")?;

        let (screen_w, screen_h) = gop.current_mode_info().resolution();
        let white = BltPixel::new(248, 250, 252);

        // 1. Фон робочого столу (адаптується під денний або нічний режим Eye-Care!)
        let _ = gop.blt(BltOp::VideoFill {
            color: backdrop_color,
            dest: (0, 0),
            dims: (screen_w, screen_h),
        });

        // 2. Верхня панель «Хамелеон» + Апаратний годинник CMOS праворуч
        let _ = gop.blt(BltOp::VideoFill {
            color: skin.accent_color,
            dest: (0, 0),
            dims: (screen_w, 28),
        });
        draw_text(&mut gop, skin.header_banner, 16, 6, white, 2);

        let (hh, mm) = HardwareClock::read_hh_mm();
        let time_bytes = HardwareClock::format_time_buf(hh, mm);
        if let Ok(time_str) = core::str::from_utf8(&time_bytes) {
            if screen_w > 120 {
                draw_text(&mut gop, time_str, screen_w - 105, 6, white, 2);
            }
        }

        // 3. Вікна Примар із захистом геометрії
        for win in windows {
            if win.x + win.width <= screen_w && win.y + win.height <= screen_h {
                let _ = gop.blt(BltOp::VideoFill {
                    color: win.border_color,
                    dest: (win.x, win.y),
                    dims: (win.width, win.height),
                });

                draw_os_icon(&mut gop, win.owner, win.x + 8, win.y + 6);
                draw_text(&mut gop, win.title, win.x + 30, win.y + 6, white, 2);

                if win.width > 16 && win.height > 36 {
                    let _ = gop.blt(BltOp::VideoFill {
                        color: BltPixel::new(30, 41, 59),
                        dest: (win.x + 4, win.y + 28),
                        dims: (win.width - 8, win.height - 32),
                    });

                    let info_label = match win.owner {
                        PhantomTarget::WindowsPE => "DIRECTX TURBO: 70% GPU",
                        PhantomTarget::LinuxELF => "POSIX SAFE BUS: 15% GPU",
                        PhantomTarget::AndroidDEX => "TOUCH BRIDGE: LMB = FINGER",
                        _ => "SANDBOX READY",
                    };
                    draw_text(&mut gop, info_label, win.x + 10, win.y + 42, white, 1);

                    // Малюємо шкалу ресурсів лише якщо висота вікна дозволяє (не вилізе за рамку)
                    if win.height > 96 && win.width > 30 {
                        draw_text(&mut gop, "GPU QUOTA:", win.x + 10, win.y + 64, white, 1);
                        draw_resource_bar(
                            &mut gop,
                            win.x + 10,
                            win.y + 78,
                            win.width - 24,
                            win.gpu_load_percent,
                            win.border_color,
                        );
                    }
                }
            }
        }

        // 4. Оверлей телеметрії HUD
        hud.render_overlay(&mut gop, screen_w, screen_h, cpu_temp, gpu_cap);

        // 5. Нижній рядок стану
        if screen_h > 36 {
            let _ = gop.blt(BltOp::VideoFill {
                color: BltPixel::new(30, 41, 59),
                dest: (0, screen_h - 32),
                dims: (screen_w, 32),
            });
            draw_text(&mut gop, status_line, 16, screen_h - 24, white, 2);
        }

        // 6. Курсор миші
        if cursor.0 + 10 < screen_w && cursor.1 + 10 < screen_h {
            let _ = gop.blt(BltOp::VideoFill {
                color: BltPixel::new(250, 204, 21),
                dest: cursor,
                dims: (10, 10),
            });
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
