#![allow(dead_code)]

use crate::chameleon::ChameleonSkin;
use crate::desktop_apps::{ToolWindowKind, WindowWorkspaceState};
use crate::font::get_glyph;
use crate::rtc_clock::HardwareClock;
use uefi::boot::{self, AllocateType, MemoryType};
use uefi::proto::console::gop::{BltOp, BltPixel, BltRegion, GraphicsOutput};

pub struct Compositor;

fn fill_rect(buf: &mut [BltPixel], sw: usize, sh: usize, x: i32, y: i32, w: i32, h: i32, color: BltPixel) {
    if w <= 0 || h <= 0 {
        return;
    }
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = (x + w).min(sw as i32).max(0) as usize;
    let y1 = (y + h).min(sh as i32).max(0) as usize;

    for py in y0..y1 {
        let row_start = py * sw;
        for px in x0..x1 {
            buf[row_start + px] = color;
        }
    }
}

fn draw_soft_card(
    buf: &mut [BltPixel],
    sw: usize,
    sh: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    body_color: BltPixel,
    border_color: BltPixel,
) {
    fill_rect(buf, sw, sh, x + 4, y + 4, w, h, BltPixel::new(8, 12, 20));
    fill_rect(buf, sw, sh, x + 2, y, w - 4, h, border_color);
    fill_rect(buf, sw, sh, x, y + 2, w, h - 4, border_color);
    fill_rect(buf, sw, sh, x + 2, y + 2, w - 4, h - 4, body_color);
}

fn draw_char_to_buf(buf: &mut [BltPixel], sw: usize, sh: usize, ch: char, x: usize, y: usize, color: BltPixel) {
    let glyph = get_glyph(ch);
    for (row, &bits) in glyph.iter().enumerate() {
        let py = y + row;
        if py >= sh {
            break;
        }
        for col in 0..8 {
            if (bits >> (7 - col)) & 1 == 1 {
                let px = x + col;
                if px < sw {
                    buf[py * sw + px] = color;
                }
            }
        }
    }
}

fn draw_text_buf(buf: &mut [BltPixel], sw: usize, sh: usize, text: &str, mut x: usize, y: usize, color: BltPixel) {
    for ch in text.chars() {
        draw_char_to_buf(buf, sw, sh, ch, x, y, color);
        x += 7;
    }
}

impl Compositor {
    pub fn render_desktop(
        ws: &WindowWorkspaceState,
        active_idx: usize,
        console_input: &str,
        status_line: &str,
        cursor: (i32, i32),
        skin: ChameleonSkin,
        backdrop_color: BltPixel,
    ) -> Result<(usize, usize), &'static str> {
        let gop_handle = boot::get_handle_for_protocol::<GraphicsOutput>()
            .map_err(|_| "GOP not found")?;
        let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle)
            .map_err(|_| "GOP open error")?;

        let (sw, sh) = gop.current_mode_info().resolution();
        let total_pixels = sw * sh;
        let bytes_needed = total_pixels * core::mem::size_of::<BltPixel>();
        let pages = (bytes_needed + 4095) / 4096;

        let buf_ptr = boot::allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, pages)
            .map_err(|_| "Buffer alloc error")?;

        let buf = unsafe { core::slice::from_raw_parts_mut(buf_ptr.as_ptr() as *mut BltPixel, total_pixels) };

        let white = BltPixel::new(241, 245, 249);
        let muted = BltPixel::new(148, 163, 184);
        let cyan = BltPixel::new(56, 189, 248);

        // 1. Фон робочого столу
        let main_bg = match ws.main_desktop_os {
            Some(0) => BltPixel::new(18, 32, 58),
            Some(1) => BltPixel::new(34, 22, 52),
            Some(2) => BltPixel::new(16, 42, 34),
            _ => backdrop_color,
        };
        fill_rect(buf, sw, sh, 0, 0, sw as i32, sh as i32, main_bg);

        if let Some(m_idx) = ws.main_desktop_os {
            let banner = match m_idx {
                0 => "WINDOWS PE — MAIN WORKSPACE (FULLSCREEN)",
                1 => "LINUX ELF — MAIN WORKSPACE (FULLSCREEN)",
                _ => "ANDROID DEX — MAIN WORKSPACE (FULLSCREEN)",
            };
            draw_text_buf(buf, sw, sh, banner, 24, 18, cyan);
            draw_text_buf(buf, sw, sh, "CLICK [HOME] ON TASKBAR TO RESTORE MULTI-WINDOW DESKTOP", 24, 36, muted);
        }
        // 2. Вікна операційних систем (текст і графіка малюються разом у буфер — 0 блимання!)
        let (d0, d1, d2) = match active_idx {
            0 => (1, 2, 0),
            1 => (0, 2, 1),
            _ => (0, 1, 2),
        };

        for idx in core::iter::once(d0).chain(core::iter::once(d1)).chain(core::iter::once(d2)) {
            let win = ws.os_wins[idx];
            if win.is_minimized || ws.main_desktop_os == Some(idx) {
                continue;
            }

            let (wx, wy, ww, wh) = if win.is_maximized {
                (8, 8, (sw as i32) - 16, (sh as i32) - 52)
            } else {
                (win.x, win.y, win.w, win.h)
            };

            let accent = match idx {
                0 => BltPixel::new(59, 130, 246),
                1 => BltPixel::new(168, 85, 247),
                _ => BltPixel::new(34, 197, 94),
            };
            let border = if idx == active_idx {
                BltPixel::new(125, 211, 252)
            } else {
                BltPixel::new(51, 65, 85)
            };

            draw_soft_card(buf, sw, sh, wx, wy, ww, wh, BltPixel::new(24, 33, 49), border);
            fill_rect(buf, sw, sh, wx + 2, wy + 2, ww - 4, 24, BltPixel::new(32, 44, 64));
            fill_rect(buf, sw, sh, wx + 2, wy + 25, ww - 4, 2, accent);

            // Кнопки [_] [+] [*]
            fill_rect(buf, sw, sh, wx + ww - 62, wy + 6, 16, 14, BltPixel::new(51, 65, 85));
            fill_rect(buf, sw, sh, wx + ww - 42, wy + 6, 16, 14, BltPixel::new(51, 65, 85));
            fill_rect(buf, sw, sh, wx + ww - 22, wy + 6, 16, 14, accent);

            if wx >= 0 && wy >= 0 {
                let title = match idx {
                    0 => "WINDOWS PE",
                    1 => "LINUX ELF",
                    _ => "ANDROID DEX",
                };
                // Кольоровий індикатор-іконка ОС у буфері
                fill_rect(buf, sw, sh, wx + 10, wy + 8, 10, 10, accent);
                draw_text_buf(buf, sw, sh, title, (wx + 26) as usize, (wy + 9) as usize, white);
                draw_text_buf(buf, sw, sh, "_", (wx + ww - 57) as usize, (wy + 7) as usize, white);
                draw_text_buf(buf, sw, sh, "+", (wx + ww - 37) as usize, (wy + 9) as usize, white);
                draw_text_buf(buf, sw, sh, "*", (wx + ww - 17) as usize, (wy + 9) as usize, white);

                if wh > 80 {
                    let sub = match idx {
                        0 => "DIRECTX 12 / WIN32 SANDBOX READY",
                        1 => "POSIX / VULKAN WAYLAND READY",
                        _ => "ANDROID ART / TOUCH LMB READY",
                    };
                    draw_text_buf(buf, sw, sh, sub, (wx + 12) as usize, (wy + 38) as usize, muted);

                    // Шкала ресурсів у буфері
                    let bar_w = (ww - 24).max(20);
                    let fill_w = (bar_w * if idx == 0 { 70 } else { 30 }) / 100;
                    fill_rect(buf, sw, sh, wx + 12, wy + 56, bar_w, 6, BltPixel::new(15, 23, 42));
                    fill_rect(buf, sw, sh, wx + 12, wy + 56, fill_w, 6, accent);
                }

                if wh > 70 {
                    fill_rect(buf, sw, sh, wx + 2, wy + wh - 24, ww - 4, 22, BltPixel::new(19, 27, 41));
                    draw_text_buf(
                        buf,
                        sw,
                        sh,
                        "[CONSOLE]  [DISKS]  [BROWSER]  [OS]",
                        (wx + 10) as usize,
                        (wy + wh - 17) as usize,
                        cyan,
                    );
                }
            }

            fill_rect(buf, sw, sh, wx + ww - 10, wy + wh - 10, 6, 6, accent);
        }

        // 3. Службове вікно (Консоль / Поради / Диски / Браузер)
        if ws.active_tool != ToolWindowKind::None {
            draw_soft_card(buf, sw, sh, ws.tool_x, ws.tool_y, 440, 220, BltPixel::new(19, 26, 40), cyan);
            fill_rect(buf, sw, sh, ws.tool_x + 2, ws.tool_y + 2, 436, 24, BltPixel::new(30, 41, 59));
            fill_rect(buf, sw, sh, ws.tool_x + 414, ws.tool_y + 6, 18, 16, BltPixel::new(220, 38, 38));

            if ws.tool_x >= 0 && ws.tool_y >= 0 {
                let tx = ws.tool_x as usize;
                let ty = ws.tool_y as usize;
                draw_text_buf(buf, sw, sh, "X", tx + 420, ty + 10, white);
                match ws.active_tool {
                    ToolWindowKind::Console => {
                        draw_text_buf(buf, sw, sh, "HUMSYS INTERACTIVE CONSOLE", tx + 14, ty + 10, cyan);
                        draw_text_buf(buf, sw, sh, "COMMANDS: PLAY | WORK | LOCK | TOUR | DISKS | BROWSER", tx + 14, ty + 42, muted);
                        draw_text_buf(buf, sw, sh, status_line, tx + 14, ty + 70, white);
                        draw_text_buf(buf, sw, sh, ">", tx + 14, ty + 110, cyan);
                        draw_text_buf(buf, sw, sh, console_input, tx + 28, ty + 110, white);
                    }
                    ToolWindowKind::Tips => {
                        draw_text_buf(buf, sw, sh, "HUMSYS OSFOROS — ALL SYSTEM TIPS & GUIDE", tx + 14, ty + 10, cyan);
                        draw_text_buf(buf, sw, sh, "1. DRAG WINDOW TITLE TO MOVE, CORNER TO RESIZE", tx + 14, ty + 42, white);
                        draw_text_buf(buf, sw, sh, "2. CLICK [*] ON WINDOW TO SET AS MAIN DESKTOP", tx + 14, ty + 66, white);
                        draw_text_buf(buf, sw, sh, "3. CLICK [_] TO MINIMIZE, RESTORE FROM BOTTOM BAR", tx + 14, ty + 90, white);
                        draw_text_buf(buf, sw, sh, "4. RIGHT CLICK (RMB) ANYWHERE FOR CONTEXT MENU", tx + 14, ty + 114, white);
                        draw_text_buf(buf, sw, sh, "5. USE [DISKS] & [BROWSER] TO FETCH OS LIBS", tx + 14, ty + 138, white);
                    }
                    ToolWindowKind::Disks => {
                        draw_text_buf(buf, sw, sh, "STORAGE & GPT PARTITIONS MANAGER", tx + 14, ty + 10, cyan);
                        draw_text_buf(buf, sw, sh, "[DISK 0] UEFI ESP (FAT32) — BOOTX64.EFI ACTIVE", tx + 14, ty + 46, white);
                        draw_text_buf(buf, sw, sh, "[VAULT]  /HUM_VAULT/ — SHARED WIN+LIN+AND DRIVE", tx + 14, ty + 74, white);
                        draw_text_buf(buf, sw, sh, "[USB]    HOT-PLUG READY (PRESS F12->X TO RESCAN)", tx + 14, ty + 102, muted);
                    }
                    ToolWindowKind::Browser => {
                        draw_text_buf(buf, sw, sh, "HUMSYS LIBRARY & RESOURCE BROWSER", tx + 14, ty + 10, cyan);
                        draw_text_buf(buf, sw, sh, "[WIN32] DIRECTX 12 + DXVK + VC++ RUNTIME [READY]", tx + 14, ty + 46, white);
                        draw_text_buf(buf, sw, sh, "[LINUX] POSIX + VULKAN + WAYLAND MESA    [READY]", tx + 14, ty + 74, white);
                        draw_text_buf(buf, sw, sh, "[ANDR]  ANDROID ART + OPENGL ES + TOUCH  [READY]", tx + 14, ty + 102, white);
                    }
                    ToolWindowKind::None => {}
                }
            }
        }

        // 4. Головна нижня панель керування
        let bar_y = (sh as i32) - 34;
        let bar_color = match ws.main_desktop_os {
            Some(0) => BltPixel::new(23, 37, 84),
            Some(1) => BltPixel::new(46, 16, 101),
            Some(2) => BltPixel::new(6, 78, 59),
            _ => BltPixel::new(20, 28, 44),
        };
        fill_rect(buf, sw, sh, 0, bar_y, sw as i32, 34, bar_color);
        fill_rect(buf, sw, sh, 0, bar_y, sw as i32, 1, skin.accent_color);

        let by = (sh - 22) as usize;
        draw_text_buf(
            buf,
            sw,
            sh,
            "[HOME]  [DISKS]  [BROWSER]  [CONSOLE]  [TIPS]  |  [WIN]  [LIN]  [AND]",
            14,
            by,
            white,
        );

        let (hh, mm) = HardwareClock::read_hh_mm();
        let time_bytes = HardwareClock::format_time_buf(hh, mm);
        if let Ok(time_str) = core::str::from_utf8(&time_bytes) {
            if sw > 120 {
                draw_text_buf(buf, sw, sh, time_str, sw - 60, by, cyan);
            }
        }

        // 5. Контекстне меню RMB
        if ws.context_menu.visible {
            draw_soft_card(buf, sw, sh, ws.context_menu.x, ws.context_menu.y, 190, 136, BltPixel::new(26, 36, 54), BltPixel::new(94, 234, 212));
            if ws.context_menu.x >= 0 && ws.context_menu.y >= 0 {
                let cx = (ws.context_menu.x + 12) as usize;
                let cy = (ws.context_menu.y + 10) as usize;
                draw_text_buf(buf, sw, sh, "OPEN CONSOLE", cx, cy, white);
                draw_text_buf(buf, sw, sh, "OPEN DISKS", cx, cy + 24, white);
                draw_text_buf(buf, sw, sh, "LIB BROWSER", cx, cy + 48, white);
                draw_text_buf(buf, sw, sh, "ALL TIPS / TOUR", cx, cy + 72, white);
                draw_text_buf(buf, sw, sh, "RESTORE ALL OS", cx, cy + 96, cyan);
            }
        }

        // 6. Курсор миші (малюється поверх усього прямо в буфер!)
        fill_rect(buf, sw, sh, cursor.0, cursor.1, 11, 11, BltPixel::new(15, 23, 42));
        fill_rect(buf, sw, sh, cursor.0 + 1, cursor.1 + 1, 8, 8, BltPixel::new(248, 250, 252));

        // 7. ЄДИНИЙ фінальний вивід усього кадру разом із літерами (0 блимання!)
        let _ = gop.blt(BltOp::BufferToVideo {
            buffer: buf,
            src: BltRegion::Full,
            dest: (0, 0),
            dims: (sw, sh),
        });

        let _ = unsafe { boot::free_pages(buf_ptr, pages) };
        Ok((sw, sh))
    }
}
