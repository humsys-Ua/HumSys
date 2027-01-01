#![allow(dead_code)]

use crate::chameleon::ChameleonSkin;
use crate::desktop_apps::{ToolWindowKind, WindowWorkspaceState};
use crate::font::draw_text;
use crate::rtc_clock::HardwareClock;
use crate::scanner::PhantomTarget;
use crate::ui_widgets::{draw_os_icon, draw_resource_bar};
use uefi::boot::{self, AllocateType, MemoryType};
use uefi::proto::console::gop::{BltOp, BltPixel, GraphicsOutput};

pub struct Compositor;

/// Допоміжна функція малювання прямокутника прямо в буфер у пам'яті (0 блимання!)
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

/// Малює м'яку рамку з заокругленими кутами (1px зріз кутів для сучасного вигляду)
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
    // Тінь під вікном для об'єму
    fill_rect(buf, sw, sh, x + 4, y + 4, w, h, BltPixel::new(8, 12, 20));
    // М'яка рамка (без гострих кутів)
    fill_rect(buf, sw, sh, x + 2, y, w - 4, h, border_color);
    fill_rect(buf, sw, sh, x, y + 2, w, h - 4, border_color);
    // Внутрішній фон вікна
    fill_rect(buf, sw, sh, x + 2, y + 2, w - 4, h - 4, body_color);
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
            .map_err(|_| "Не знайдено графічний адаптер UEFI GOP")?;
        let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle)
            .map_err(|_| "Не вдалося отримати доступ до фреймбуфера")?;

        let (sw, sh) = gop.current_mode_info().resolution();
        let total_pixels = sw * sh;
        let bytes_needed = total_pixels * core::mem::size_of::<BltPixel>();
        let pages = (bytes_needed + 4095) / 4096;

        let buf_ptr = boot::allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, pages)
            .map_err(|_| "Помилка виділення буфера кадру")?;

        let buf = unsafe { core::slice::from_raw_parts_mut(buf_ptr.as_ptr() as *mut BltPixel, total_pixels) };

        // 1. Фон робочого столу (якщо обрана Головна ОС — фон набуває її м'якого фірмового відтінку!)
        let main_bg = match ws.main_desktop_os {
            Some(0) => BltPixel::new(18, 32, 58), // М'який глибокий синій Windows Desktop
            Some(1) => BltPixel::new(34, 22, 52), // М'який сливовий Linux Desktop
            Some(2) => BltPixel::new(16, 42, 34), // М'який смарагдовий Android Desktop
            _ => backdrop_color,
        };
        fill_rect(buf, sw, sh, 0, 0, sw as i32, sh as i32, main_bg);

        // Якщо якась ОС розгорнута як Головна на весь екран — малюємо її контент прямо на робочому столі
        if let Some(m_idx) = ws.main_desktop_os {
            let title = match m_idx {
                0 => "WINDOWS PE — ACTIVE DESKTOP ENVIRONMENT (DIRECTX 12 / WIN32)",
                1 => "LINUX ELF — ACTIVE DESKTOP ENVIRONMENT (POSIX / WAYLAND / VULKAN)",
                _ => "ANDROID DEX — ACTIVE DESKTOP ENVIRONMENT (ART / TOUCH NATIVE)",
            };
            // Виводимо через тимчасовий blt тексту після основного рендеру нижче
            let _ = title;
        }

        // 2. Малюємо вікна операційних систем (неактивні спочатку, активне — на передньому плані!)
         let (d0, d1, d2) = match active_idx {
            0 => (1, 2, 0),
            1 => (0, 2, 1),
            _ => (0, 1, 2),
        };


        for idx in core::iter::once(d0).chain(core::iter::once(d1)).chain(core::iter::once(d2)) {
            let win = ws.os_wins[idx];
            // Не малюємо вікно, якщо воно згорнуте або вже є головним робочим столом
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
            // М'яка шапка вікна
            fill_rect(buf, sw, sh, wx + 2, wy + 2, ww - 4, 24, BltPixel::new(32, 44, 64));
            fill_rect(buf, sw, sh, wx + 2, wy + 25, ww - 4, 2, accent);

            // 3 кнопки справа у заголовку: [_] згорнути, [[]] розтягнути, [*] головна ОС
            let bx_main = wx + ww - 22;
            let bx_max = wx + ww - 42;
            let bx_min = wx + ww - 62;
            fill_rect(buf, sw, sh, bx_min, wy + 6, 16, 14, BltPixel::new(51, 65, 85));
            fill_rect(buf, sw, sh, bx_max, wy + 6, 16, 14, BltPixel::new(51, 65, 85));
            fill_rect(buf, sw, sh, bx_main, wy + 6, 16, 14, accent);

            // Особиста нижня панель керування всередині вікна кожної ОС
            if wh > 70 {
                fill_rect(buf, sw, sh, wx + 2, wy + wh - 24, ww - 4, 22, BltPixel::new(19, 27, 41));
            }

            // Маркер зміни розміру в правому нижньому куті
            fill_rect(buf, sw, sh, wx + ww - 10, wy + wh - 10, 6, 6, accent);
        }

        // 3. Якщо відкрите плаваюче вікно утиліти (Консоль / Поради / Диски / Браузер)
        if ws.active_tool != ToolWindowKind::None {
            draw_soft_card(
                buf,
                sw,
                sh,
                ws.tool_x,
                ws.tool_y,
                440,
                220,
                BltPixel::new(19, 26, 40),
                BltPixel::new(56, 189, 248),
            );
            fill_rect(buf, sw, sh, ws.tool_x + 2, ws.tool_y + 2, 436, 24, BltPixel::new(30, 41, 59));
            // Кнопка закриття [X]
            fill_rect(buf, sw, sh, ws.tool_x + 414, ws.tool_y + 6, 18, 16, BltPixel::new(220, 38, 38));
        }

        // 4. Головна нижня панель керування (панель задач робочого столу / головної ОС)
        let bar_y = (sh as i32) - 34;
        let bar_color = match ws.main_desktop_os {
            Some(0) => BltPixel::new(23, 37, 84),
            Some(1) => BltPixel::new(46, 16, 101),
            Some(2) => BltPixel::new(6, 78, 59),
            _ => BltPixel::new(20, 28, 44),
        };
        fill_rect(buf, sw, sh, 0, bar_y, sw as i32, 34, bar_color);
        fill_rect(buf, sw, sh, 0, bar_y, sw as i32, 1, skin.accent_color);

        // 5. Контекстне меню при кліку правою кнопкою миші (RMB)
        if ws.context_menu.visible {
            draw_soft_card(
                buf,
                sw,
                sh,
                ws.context_menu.x,
                ws.context_menu.y,
                190,
                136,
                BltPixel::new(26, 36, 54),
                BltPixel::new(94, 234, 212),
            );
        }

        // 6. М'який курсор миші (біла стрілка-вказівник із темним контуром)
        fill_rect(buf, sw, sh, cursor.0, cursor.1, 11, 11, BltPixel::new(15, 23, 42));
        fill_rect(buf, sw, sh, cursor.0 + 1, cursor.1 + 1, 8, 8, BltPixel::new(248, 250, 252));

        // 7. Виводимо готовий буфер на екран ОДНИМ миттєвим викликом (0 блимання!)
        let _ = gop.blt(BltOp::BufferToVideo {
            buffer: buf,
            src: uefi::proto::console::gop::BltRegion::Full,
            dest: (0, 0),
            dims: (sw, sh),
        });

        let _ = unsafe { boot::free_pages(buf_ptr, pages) };

        // 8. Малюємо чіткий тонкий текст поверх уже готової картинки
        let white = BltPixel::new(241, 245, 249);
        let muted = BltPixel::new(148, 163, 184);
        let cyan = BltPixel::new(56, 189, 248);

        if let Some(m_idx) = ws.main_desktop_os {
            let banner = match m_idx {
                0 => "WINDOWS PE — MAIN WORKSPACE (FULLSCREEN)",
                1 => "LINUX ELF — MAIN WORKSPACE (FULLSCREEN)",
                _ => "ANDROID DEX — MAIN WORKSPACE (FULLSCREEN)",
            };
            draw_text(&mut gop, banner, 24, 18, cyan, 1);
            draw_text(&mut gop, "CLICK [HOME] ON TASKBAR TO RESTORE MULTI-WINDOW DESKTOP", 24, 36, muted, 1);
        }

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

            let target = match idx {
                0 => PhantomTarget::WindowsPE,
                1 => PhantomTarget::LinuxELF,
                _ => PhantomTarget::AndroidDEX,
            };
            let title = match idx {
                0 => "WINDOWS PE",
                1 => "LINUX ELF",
                _ => "ANDROID DEX",
            };

                        if wx >= 0 && wy >= 0 {
                draw_os_icon(&mut gop, target, (wx + 8) as usize, (wy + 6) as usize);
                draw_text(&mut gop, title, (wx + 30) as usize, (wy + 9) as usize, white, 1);

                draw_text(&mut gop, "_", (wx + ww - 57) as usize, (wy + 7) as usize, white, 1);
                draw_text(&mut gop, "+", (wx + ww - 37) as usize, (wy + 9) as usize, white, 1);
                draw_text(&mut gop, "*", (wx + ww - 17) as usize, (wy + 9) as usize, white, 1);

                if wh > 80 {
                    let sub = match idx {
                        0 => "DIRECTX 12 / WIN32 SANDBOX READY",
                        1 => "POSIX / VULKAN WAYLAND READY",
                        _ => "ANDROID ART / TOUCH LMB READY",
                    };
                    draw_text(&mut gop, sub, (wx + 12) as usize, (wy + 38) as usize, muted, 1);
                    draw_resource_bar(
                        &mut gop,
                        (wx + 12) as usize,
                        (wy + 56) as usize,
                        (ww - 24).max(20) as usize,
                        if idx == 0 { 70 } else { 25 },
                        BltPixel::new(56, 189, 248),
                    );
                }

                if wh > 70 {
                    draw_text(
                        &mut gop,
                        "[CONSOLE]  [DISKS]  [BROWSER]  [OS]",
                        (wx + 10) as usize,
                        (wy + wh - 17) as usize,
                        cyan,
                        1,
                    );
                }
            }
        }

        if ws.active_tool != ToolWindowKind::None && ws.tool_x >= 0 && ws.tool_y >= 0 {
            let tx = ws.tool_x as usize;
            let ty = ws.tool_y as usize;
            draw_text(&mut gop, "X", tx + 420, ty + 10, white, 1);
            match ws.active_tool {
                ToolWindowKind::Console => {
                    draw_text(&mut gop, "HUMSYS INTERACTIVE CONSOLE", tx + 14, ty + 10, cyan, 1);
                    draw_text(&mut gop, "COMMANDS: PLAY | WORK | LOCK | TOUR | STATUS | SAVE", tx + 14, ty + 42, muted, 1);
                    draw_text(&mut gop, status_line, tx + 14, ty + 70, white, 1);
                    draw_text(&mut gop, ">", tx + 14, ty + 110, cyan, 1);
                    draw_text(&mut gop, console_input, tx + 28, ty + 110, white, 1);
                }
                ToolWindowKind::Tips => {
                    draw_text(&mut gop, "HUMSYS OSFOROS — ALL SYSTEM TIPS & GUIDE", tx + 14, ty + 10, cyan, 1);
                    draw_text(&mut gop, "1. DRAG WINDOW TITLE TO MOVE, CORNER TO RESIZE", tx + 14, ty + 42, white, 1);
                    draw_text(&mut gop, "2. CLICK [*] ON WINDOW TO SET AS MAIN DESKTOP", tx + 14, ty + 66, white, 1);
                    draw_text(&mut gop, "3. CLICK [_] TO MINIMIZE, RESTORE FROM BOTTOM BAR", tx + 14, ty + 90, white, 1);
                    draw_text(&mut gop, "4. RIGHT CLICK (RMB) ANYWHERE FOR CONTEXT MENU", tx + 14, ty + 114, white, 1);
                    draw_text(&mut gop, "5. USE [DISKS] & [BROWSER] TO FETCH OS LIBS", tx + 14, ty + 138, white, 1);
                }
                ToolWindowKind::Disks => {
                    draw_text(&mut gop, "STORAGE & GPT PARTITIONS MANAGER", tx + 14, ty + 10, cyan, 1);
                    draw_text(&mut gop, "[DISK 0] UEFI ESP (FAT32) — BOOTX64.EFI ACTIVE", tx + 14, ty + 46, white, 1);
                    draw_text(&mut gop, "[VAULT]  /HUM_VAULT/ — SHARED WIN+LIN+AND DRIVE", tx + 14, ty + 74, white, 1);
                    draw_text(&mut gop, "[USB]    HOT-PLUG READY (PRESS F12->X TO RESCAN)", tx + 14, ty + 102, muted, 1);
                }
                ToolWindowKind::Browser => {
                    draw_text(&mut gop, "HUMSYS LIBRARY & RESOURCE BROWSER", tx + 14, ty + 10, cyan, 1);
                    draw_text(&mut gop, "[WIN32] DIRECTX 12 + DXVK + VC++ RUNTIME [READY]", tx + 14, ty + 46, white, 1);
                    draw_text(&mut gop, "[LINUX] POSIX + VULKAN + WAYLAND MESA    [READY]", tx + 14, ty + 74, white, 1);
                    draw_text(&mut gop, "[ANDR]  ANDROID ART + OPENGL ES + TOUCH  [READY]", tx + 14, ty + 102, white, 1);
                }
                ToolWindowKind::None => {}
            }
        }

        let by = (sh - 22) as usize;
        draw_text(
            &mut gop,
            "[HOME]  [DISKS]  [BROWSER]  [CONSOLE]  [TIPS]  |  [WIN]  [LIN]  [AND]",
            14,
            by,
            white,
            1,
        );

        let (hh, mm) = HardwareClock::read_hh_mm();
        let time_bytes = HardwareClock::format_time_buf(hh, mm);
        if let Ok(time_str) = core::str::from_utf8(&time_bytes) {
            if sw > 120 {
                draw_text(&mut gop, time_str, sw - 60, by, cyan, 1);
            }
        }

        if ws.context_menu.visible && ws.context_menu.x >= 0 && ws.context_menu.y >= 0 {
            let cx = (ws.context_menu.x + 12) as usize;
            let cy = (ws.context_menu.y + 10) as usize;
            draw_text(&mut gop, "OPEN CONSOLE", cx, cy, white, 1);
            draw_text(&mut gop, "OPEN DISKS", cx, cy + 24, white, 1);
            draw_text(&mut gop, "LIB BROWSER", cx, cy + 48, white, 1);
            draw_text(&mut gop, "ALL TIPS / TOUR", cx, cy + 72, white, 1);
            draw_text(&mut gop, "RESTORE ALL OS", cx, cy + 96, cyan, 1);
        }

        Ok((sw, sh))
    }
}
