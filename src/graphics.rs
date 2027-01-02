#![allow(dead_code)]

use crate::app_registry::{AppPackageManager, AppTargetOs};
use crate::chameleon::ChameleonSkin;
use crate::desktop_apps::{ToolWindowInstance, ToolWindowKind, WindowWorkspaceState};
use crate::font::get_glyph;
use crate::modern_gfx::{
    blend_pixel, draw_aa_rounded_rect, draw_hq_app_icon, draw_modern_window, draw_neon_cursor,
    fill_vertical_gradient,
};
use crate::ntfs_reader::NtfsVolumeNavigator;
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
        pkg: &AppPackageManager,
        ntfs: &NtfsVolumeNavigator,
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
        let green = BltPixel::new(74, 222, 128);

        // 1. Сучасний градієнтний фон робочого столу (без зайвих верхніх написів!)
        let (bg_top, bg_bot) = match ws.main_desktop_os {
            Some(0) => (BltPixel::new(15, 28, 56), BltPixel::new(26, 48, 92)),
            Some(1) => (BltPixel::new(32, 18, 54), BltPixel::new(58, 28, 86)),
            Some(2) => (BltPixel::new(12, 38, 32), BltPixel::new(20, 64, 52)),
            _ => (backdrop_color, BltPixel::new(18, 27, 46)),
        };
        fill_vertical_gradient(buf, sw, sh, 0, 0, sw as i32, sh as i32, bg_top, bg_bot);

        // Векторні іконки 44x44 на робочому столі Головної ОС
        if let Some(m_idx) = ws.main_desktop_os {
            let target_os = match m_idx {
                0 => AppTargetOs::Windows,
                1 => AppTargetOs::Linux,
                _ => AppTargetOs::Android,
            };
            let mut tile_x = 28usize;
            let tile_y = 24usize;
            for i in 0..6 {
                let app = pkg.apps[i];
                if app.os == target_os && app.is_installed {
                    draw_hq_app_icon(buf, sw, sh, app.icon, tile_x, tile_y);
                    draw_text_buf(buf, sw, sh, app.short_label, tile_x + 2, tile_y + 49, white);
                    tile_x += 78;
                }
            }
        }

        // 2. Вікна операційних систем зі згладжуванням 4x4 MSAA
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

            draw_modern_window(buf, sw, sh, wx, wy, ww, wh, BltPixel::new(22, 31, 48), border, idx == active_idx);
            fill_rect(buf, sw, sh, wx + 4, wy + 26, ww - 8, 2, accent);

            // Згладжені кнопки [_] [+] [*]
            draw_aa_rounded_rect(buf, sw, sh, wx + ww - 64, wy + 6, 17, 15, 4, BltPixel::new(51, 65, 85), 255);
            draw_aa_rounded_rect(buf, sw, sh, wx + ww - 44, wy + 6, 17, 15, 4, BltPixel::new(51, 65, 85), 255);
            draw_aa_rounded_rect(buf, sw, sh, wx + ww - 24, wy + 6, 17, 15, 4, accent, 255);

            if wx >= 0 && wy >= 0 {
                let title = match idx {
                    0 => "WINDOWS PE",
                    1 => "LINUX ELF",
                    _ => "ANDROID DEX",
                };
                draw_aa_rounded_rect(buf, sw, sh, wx + 10, wy + 8, 10, 10, 3, accent, 255);
                draw_text_buf(buf, sw, sh, title, (wx + 26) as usize, (wy + 9) as usize, white);
                draw_text_buf(buf, sw, sh, "_", (wx + ww - 59) as usize, (wy + 7) as usize, white);
                draw_text_buf(buf, sw, sh, "+", (wx + ww - 39) as usize, (wy + 9) as usize, white);
                draw_text_buf(buf, sw, sh, "*", (wx + ww - 19) as usize, (wy + 9) as usize, white);

                if wh > 105 {
                    let target_os = match idx {
                        0 => AppTargetOs::Windows,
                        1 => AppTargetOs::Linux,
                        _ => AppTargetOs::Android,
                    };
                    let mut ix = (wx + 16) as usize;
                    let iy = (wy + 38) as usize;
                    let mut any_app = false;
                    for i in 0..6 {
                        let app = pkg.apps[i];
                        if app.os == target_os && app.is_installed {
                            draw_hq_app_icon(buf, sw, sh, app.icon, ix, iy);
                            draw_text_buf(buf, sw, sh, app.short_label, ix + 2, iy + 48, white);
                            ix += 68;
                            any_app = true;
                        }
                    }
                    if !any_app {
                        draw_text_buf(buf, sw, sh, "OPEN [BROWSER] TO INSTALL APPS", (wx + 14) as usize, iy + 14, muted);
                    }
                }

                if wh > 70 {
                    fill_rect(buf, sw, sh, wx + 3, wy + wh - 24, ww - 6, 21, BltPixel::new(16, 23, 36));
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
        }
        // 3. Повноцінний багатовіконний стек (малюємо спочатку фонові вікна, а в кінці — активне у фокусі!)
        let mut slot = 0usize;
        while slot < 6 {
            if ws.focused_tool != Some(slot) {
                if let Some(twin) = ws.tool_wins[slot] {
                    Self::render_single_tool_window(buf, sw, sh, twin, false, pkg, ntfs, console_input, status_line);
                }
            }
            slot += 1;
        }
        if let Some(f_slot) = ws.focused_tool {
            if let Some(twin) = ws.tool_wins[f_slot] {
                Self::render_single_tool_window(buf, sw, sh, twin, true, pkg, ntfs, console_input, status_line);
            }
        }

        // 4. Напівпрозора сучасна нижня панель керування
        let bar_y = (sh as i32) - 34;
        let bar_color = match ws.main_desktop_os {
            Some(0) => BltPixel::new(20, 34, 76),
            Some(1) => BltPixel::new(42, 16, 88),
            Some(2) => BltPixel::new(8, 66, 52),
            _ => BltPixel::new(18, 26, 42),
        };
        for py in (bar_y.max(0) as usize)..sh {
            let row = py * sw;
            for px in 0..sw {
                buf[row + px] = blend_pixel(buf[row + px], bar_color, 230);
            }
        }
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

        // 5. Згладжене контекстне меню RMB
        if ws.context_menu.visible {
            draw_modern_window(
                buf,
                sw,
                sh,
                ws.context_menu.x,
                ws.context_menu.y,
                194,
                138,
                BltPixel::new(24, 34, 52),
                BltPixel::new(94, 234, 212),
                true,
            );
            if ws.context_menu.x >= 0 && ws.context_menu.y >= 0 {
                let cx = (ws.context_menu.x + 14) as usize;
                let cy = (ws.context_menu.y + 12) as usize;
                draw_text_buf(buf, sw, sh, "OPEN CONSOLE", cx, cy, white);
                draw_text_buf(buf, sw, sh, "OPEN DISKS", cx, cy + 24, white);
                draw_text_buf(buf, sw, sh, "LIB BROWSER", cx, cy + 48, white);
                draw_text_buf(buf, sw, sh, "ALL TIPS / TOUR", cx, cy + 72, white);
                draw_text_buf(buf, sw, sh, "RESTORE ALL OS", cx, cy + 96, cyan);
            }
        }

        // 6. Фірмовий неоновий трикутний курсор зі світінням!
        draw_neon_cursor(buf, sw, sh, cursor.0, cursor.1);

        // 7. Єдиний атомарний вивід кадру (0 блимання)
        let _ = gop.blt(BltOp::BufferToVideo {
            buffer: buf,
            src: BltRegion::Full,
            dest: (0, 0),
            dims: (sw, sh),
        });

        let _ = unsafe { boot::free_pages(buf_ptr, pages) };
        Ok((sw, sh))
    }

    fn render_single_tool_window(
        buf: &mut [BltPixel],
        sw: usize,
        sh: usize,
        twin: ToolWindowInstance,
        is_focused: bool,
        pkg: &AppPackageManager,
        ntfs: &NtfsVolumeNavigator,
        console_input: &str,
        status_line: &str,
    ) {
        let white = BltPixel::new(241, 245, 249);
        let muted = BltPixel::new(148, 163, 184);
        let cyan = BltPixel::new(56, 189, 248);
        let green = BltPixel::new(74, 222, 128);
        let border = if is_focused { cyan } else { BltPixel::new(51, 65, 85) };

        draw_modern_window(buf, sw, sh, twin.x, twin.y, twin.w, twin.h, BltPixel::new(18, 25, 40), border, is_focused);
        draw_aa_rounded_rect(buf, sw, sh, twin.x + twin.w - 26, twin.y + 6, 18, 16, 4, BltPixel::new(220, 38, 38), 255);

        if twin.x < 0 || twin.y < 0 {
            return;
        }
        let tx = twin.x as usize;
        let ty = twin.y as usize;
        draw_text_buf(buf, sw, sh, "X", tx + (twin.w as usize) - 20, ty + 10, white);

        match twin.kind {
            ToolWindowKind::Console => {
                draw_text_buf(buf, sw, sh, "HUMSYS SYSTEM CONSOLE", tx + 14, ty + 10, cyan);
                draw_text_buf(buf, sw, sh, "CMDS: PLAY | WORK | LOCK | TOUR | DISKS | BROWSER", tx + 14, ty + 42, muted);
                draw_text_buf(buf, sw, sh, status_line, tx + 14, ty + 70, white);
                draw_text_buf(buf, sw, sh, ">", tx + 14, ty + 120, cyan);
                draw_text_buf(buf, sw, sh, console_input, tx + 28, ty + 120, white);
            }
            ToolWindowKind::Tips => {
                draw_text_buf(buf, sw, sh, "HUMSYS OSFOROS — ALL SYSTEM TIPS", tx + 14, ty + 10, cyan);
                draw_text_buf(buf, sw, sh, "1. USE UP/DOWN ARROWS + ENTER IN LISTS", tx + 14, ty + 42, white);
                draw_text_buf(buf, sw, sh, "2. PRESS TAB (OR TAB+LEFT/RIGHT) TO SWITCH OS", tx + 14, ty + 66, white);
                draw_text_buf(buf, sw, sh, "3. OPEN MULTIPLE WINDOWS SIMULTANEOUSLY", tx + 14, ty + 90, white);
                draw_text_buf(buf, sw, sh, "4. CLICK [*] ON WINDOW FOR MAIN DESKTOP MODE", tx + 14, ty + 114, white);
                draw_text_buf(buf, sw, sh, "5. RIGHT CLICK (RMB) ANYWHERE FOR QUICK MENU", tx + 14, ty + 138, white);
            }
            ToolWindowKind::Disks => {
                draw_text_buf(buf, sw, sh, ntfs.current_path, tx + 14, ty + 10, cyan);
                for r in 0..ntfs.entry_count {
                    let row_y = twin.y + 36 + (r as i32) * 24;
                    if r == twin.selected_row {
                        draw_aa_rounded_rect(buf, sw, sh, twin.x + 12, row_y - 3, twin.w - 24, 20, 5, BltPixel::new(37, 99, 235), 160);
                    }
                    let entry = ntfs.entries[r];
                    let col = if entry.is_dir { cyan } else { green };
                    draw_text_buf(buf, sw, sh, entry.as_str(), tx + 20, (row_y + 3) as usize, col);
                }
                draw_aa_rounded_rect(buf, sw, sh, twin.x + 14, twin.y + 190, 195, 22, 6, BltPixel::new(37, 99, 235), 255);
                draw_text_buf(buf, sw, sh, "[SCAN NTFS & USB]", tx + 26, ty + 197, white);
                draw_text_buf(buf, sw, sh, ntfs.status_msg, tx + 14, ty + 226, green);
            }
            ToolWindowKind::Browser => {
                draw_text_buf(buf, sw, sh, "APP STORE (ARROWS + ENTER OR CLICK)", tx + 14, ty + 10, cyan);
                for i in 0..6 {
                    let row_y = twin.y + 36 + (i as i32) * 26;
                    if i == twin.selected_row {
                        draw_aa_rounded_rect(buf, sw, sh, twin.x + 10, row_y - 3, twin.w - 20, 22, 5, BltPixel::new(37, 99, 235), 160);
                    }
                    let app = pkg.apps[i];
                    let row_color = if app.is_installed { green } else { white };
                    let btn_text = if app.is_installed { "[OPEN]" } else { "[INSTALL]" };
                    draw_text_buf(buf, sw, sh, app.name, tx + 16, (row_y + 4) as usize, row_color);
                    draw_text_buf(buf, sw, sh, app.source_label, tx + 225, (row_y + 4) as usize, muted);
                    draw_text_buf(buf, sw, sh, btn_text, tx + 365, (row_y + 4) as usize, cyan);
                }
                draw_text_buf(buf, sw, sh, pkg.last_action_msg, tx + 14, ty + 222, green);
            }
            ToolWindowKind::AppChrome => {
                draw_text_buf(buf, sw, sh, "GOOGLE CHROME — WINDOWS PE SANDBOX", tx + 14, ty + 10, cyan);
                draw_aa_rounded_rect(buf, sw, sh, twin.x + 14, twin.y + 34, 432, 22, 6, BltPixel::new(15, 23, 42), 255);
                draw_text_buf(buf, sw, sh, "https://humsys.local  [WIN32 ENGINE OK]", tx + 22, ty + 41, green);
                draw_text_buf(buf, sw, sh, "CHROME IS RUNNING IN MULTI-WINDOW MODE!", tx + 18, ty + 78, white);
                draw_text_buf(buf, sw, sh, "DIRECTX 12 HARDWARE ACCELERATION: ENABLED", tx + 18, ty + 106, muted);
            }
            ToolWindowKind::AppOpera => {
                draw_text_buf(buf, sw, sh, "OPERA BROWSER — LINUX WAYLAND SANDBOX", tx + 14, ty + 10, BltPixel::new(248, 113, 113));
                draw_aa_rounded_rect(buf, sw, sh, twin.x + 14, twin.y + 34, 432, 22, 6, BltPixel::new(15, 23, 42), 255);
                draw_text_buf(buf, sw, sh, "OPERA://STARTPAGE  [VULKAN MESA + VPN READY]", tx + 22, ty + 41, green);
                draw_text_buf(buf, sw, sh, "OPERA FOR LINUX ELF IS RUNNING!", tx + 18, ty + 78, white);
            }
            ToolWindowKind::AppTerminal => {
                draw_text_buf(buf, sw, sh, "LINUX BASH TERMINAL — POSIX / KERNEL 6.8", tx + 14, ty + 10, green);
                draw_text_buf(buf, sw, sh, "ROOT@HUMSYS-OSFOROS:~# UNAME -A", tx + 14, ty + 42, green);
                draw_text_buf(buf, sw, sh, "LINUX HUMSYS 6.8.0-CHAMELEON X86_64 GNU/LINUX", tx + 14, ty + 64, white);
                draw_text_buf(buf, sw, sh, "ROOT@HUMSYS-OSFOROS:~# LS /MNT/NTFS/BELOFF2026", tx + 14, ty + 94, green);
                draw_text_buf(buf, sw, sh, "CHROME_PORTABLE.EXE  OPERA_LINUX.ELF  APP.APK", tx + 14, ty + 116, cyan);
                draw_text_buf(buf, sw, sh, "ROOT@HUMSYS-OSFOROS:~#", tx + 14, ty + 152, green);
                draw_text_buf(buf, sw, sh, console_input, tx + 175, ty + 152, white);
            }
            ToolWindowKind::AppAndroid => {
                draw_text_buf(buf, sw, sh, "ANDROID DEX RUNTIME — ART VM 14", tx + 14, ty + 10, green);
                draw_text_buf(buf, sw, sh, "TOUCH BRIDGE: LMB TAP & SWIPE ACTIVE", tx + 18, ty + 48, cyan);
                draw_text_buf(buf, sw, sh, "OPENGL ES 3.2 RENDERER: HARDWARE ACCELERATED", tx + 18, ty + 76, white);
            }
            ToolWindowKind::None => {}
          }
     }
}
