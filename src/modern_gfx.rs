#![allow(dead_code)]

use crate::app_icons::AppIconKind;
use uefi::proto::console::gop::BltPixel;

/// Плавне альфа-змішування двох пікселів (alpha: 0..=255)
#[inline(always)]
pub fn blend_pixel(bg: BltPixel, fg: BltPixel, alpha: u8) -> BltPixel {
    if alpha == 0 {
        return bg;
    }
    if alpha == 255 {
        return fg;
    }
    let a = alpha as u32;
    let inv = 255 - a;
    let r = (fg.red as u32 * a + bg.red as u32 * inv) / 255;
    let g = (fg.green as u32 * a + bg.green as u32 * inv) / 255;
    let b = (fg.blue as u32 * a + bg.blue as u32 * inv) / 255;
    BltPixel::new(r as u8, g as u8, b as u8)
}

/// Малює сучасне вікно зі згладженими заокругленими кутами (4x4 MSAA) та м'якою тінню
pub fn draw_modern_window(
    buf: &mut [BltPixel],
    sw: usize,
    sh: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    body: BltPixel,
    border: BltPixel,
    is_focused: bool,
) {
    if w <= 16 || h <= 16 {
        return;
    }
    // М'яка багатошарова тінь під вікном
    let shadow_alpha = if is_focused { 95 } else { 55 };
    draw_aa_rounded_rect(buf, sw, sh, x + 5, y + 6, w, h, 10, BltPixel::new(4, 7, 14), shadow_alpha);

    // Зовнішній згладжений контур
    draw_aa_rounded_rect(buf, sw, sh, x, y, w, h, 9, border, 255);
    // Внутрішня скляна основа вікна
    draw_aa_rounded_rect(buf, sw, sh, x + 1, y + 1, w - 2, h - 2, 8, body, 245);
}

/// Прямокутник зі згладженими кутами (субпіксельне 4x4 MSAA без "драбинок")
pub fn draw_aa_rounded_rect(
    buf: &mut [BltPixel],
    sw: usize,
    sh: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    radius: i32,
    color: BltPixel,
    base_alpha: u8,
) {
    if w <= 0 || h <= 0 {
        return;
    }
    let r = radius.min(w / 2).min(h / 2).max(0);
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w).min(sw as i32);
    let y1 = (y + h).min(sh as i32);

    let r4 = r * 4;
    let r4_sq = r4 * r4;

    for py in y0..y1 {
        let row_offset = (py as usize) * sw;
        let in_y_mid = py >= y + r && py < y + h - r;

        for px in x0..x1 {
            let in_x_mid = px >= x + r && px < x + w - r;
            if in_x_mid || in_y_mid {
                let idx = row_offset + (px as usize);
                buf[idx] = blend_pixel(buf[idx], color, base_alpha);
                continue;
            }

            // Визначаємо центр дуги для одного з 4 кутів
            let cx = if px < x + r { x + r } else { x + w - r };
            let cy = if py < y + r { y + r } else { y + h - r };
            let cx4 = cx * 4;
            let cy4 = cy * 4;

            let mut hits = 0u32;
            for sy in 0..4 {
                let dy = (py * 4 + sy) - cy4;
                let dy2 = dy * dy;
                for sx in 0..4 {
                    let dx = (px * 4 + sx) - cx4;
                    if dx * dx + dy2 <= r4_sq {
                        hits += 1;
                    }
                }
            }
            if hits > 0 {
                let aa_alpha = ((hits * (base_alpha as u32)) / 16) as u8;
                let idx = row_offset + (px as usize);
                buf[idx] = blend_pixel(buf[idx], color, aa_alpha);
            }
        }
    }
}

/// Плавний вертикальний градієнт для заголовків вікон та фону
pub fn fill_vertical_gradient(
    buf: &mut [BltPixel],
    sw: usize,
    sh: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    top: BltPixel,
    bottom: BltPixel,
) {
    if w <= 0 || h <= 0 {
        return;
    }
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = (x + w).min(sw as i32).max(0) as usize;
    let y1 = (y + h).min(sh as i32).max(0) as usize;
    let span = (y1.saturating_sub(y0)).max(1) as u32;

    for py in y0..y1 {
        let t = (py - y0) as u32;
        let inv = span - t;
        let r = (top.red as u32 * inv + bottom.red as u32 * t) / span;
        let g = (top.green as u32 * inv + bottom.green as u32 * t) / span;
        let b = (top.blue as u32 * inv + bottom.blue as u32 * t) / span;
        let col = BltPixel::new(r as u8, g as u8, b as u8);
        let row = py * sw;
        for px in x0..x1 {
            buf[row + px] = col;
        }
    }
}

/// Високоякісна згладжена іконка 44x44 (4x4 MSAA векторна геометрія!)
pub fn draw_hq_app_icon(buf: &mut [BltPixel], sw: usize, sh: usize, kind: AppIconKind, x: usize, y: usize) {
    // Скляна підкладка іконки 44x44 із заокругленими кутами
    draw_aa_rounded_rect(buf, sw, sh, x as i32, y as i32, 44, 44, 11, BltPixel::new(38, 50, 72), 235);
    draw_aa_rounded_rect(buf, sw, sh, (x + 1) as i32, (y + 1) as i32, 42, 42, 10, BltPixel::new(24, 34, 52), 245);

    let cx4 = ((x + 22) * 4) as i32;
    let cy4 = ((y + 22) * 4) as i32;

    match kind {
        AppIconKind::ChromeWin => {
            // Справжній круглий Google Chrome (R=16px, біле кільце R=7px, синя сфера R=5.5px)
            let r_outer = 16 * 4;
            let r_white = 7 * 4;
            let r_blue = 22; // 5.5 * 4

            for py in (y + 4)..(y + 40).min(sh) {
                let row = py * sw;
                for px in (x + 4)..(x + 40).min(sw) {
                    let mut r_sum = 0u32;
                    let mut g_sum = 0u32;
                    let mut b_sum = 0u32;
                    let mut hits = 0u32;

                    for sy in 0..4 {
                        let dy = (py as i32) * 4 + sy - cy4;
                        for sx in 0..4 {
                            let dx = (px as i32) * 4 + sx - cx4;
                            let d2 = dx * dx + dy * dy;
                            if d2 <= r_outer * r_outer {
                                hits += 1;
                                let c = if d2 <= r_blue * r_blue {
                                    BltPixel::new(59, 130, 246) // Синій центр Chrome
                                } else if d2 <= r_white * r_white {
                                    BltPixel::new(248, 250, 252) // Біле кільце
                                } else {
                                    // 3 сектори по 120 градусів
                                    let n_top = -dy * 1000;
                                    let n_bl = -dx * 866 + dy * 500;
                                    let n_br = dx * 866 + dy * 500;
                                    if n_top >= n_bl && n_top >= n_br {
                                        BltPixel::new(239, 68, 68) // Червоний верх
                                    } else if n_bl >= n_br {
                                        BltPixel::new(34, 197, 94) // Зелений лівий низ
                                    } else {
                                        BltPixel::new(250, 204, 21) // Жовтий правий низ
                                    }
                                };
                                r_sum += c.red as u32;
                                g_sum += c.green as u32;
                                b_sum += c.blue as u32;
                            }
                        }
                    }
                    if hits > 0 {
                        let fg = BltPixel::new((r_sum / hits) as u8, (g_sum / hits) as u8, (b_sum / hits) as u8);
                        let alpha = ((hits * 255) / 16) as u8;
                        buf[row + px] = blend_pixel(buf[row + px], fg, alpha);
                    }
                }
            }
        }

        AppIconKind::OperaLinux => {
            // Гладке об'ємне червоне кільце Opera
            let r_out = 16 * 4;
            let r_in = 8 * 4;
            for py in (y + 4)..(y + 40).min(sh) {
                let row = py * sw;
                for px in (x + 4)..(x + 40).min(sw) {
                    let mut hits = 0u32;
                    for sy in 0..4 {
                        let dy = (py as i32) * 4 + sy - cy4;
                        for sx in 0..4 {
                            let dx = (px as i32) * 4 + sx - cx4;
                            let d2 = dx * dx + dy * dy;
                            if d2 <= r_out * r_out && d2 >= r_in * r_in {
                                hits += 1;
                            }
                        }
                    }
                    if hits > 0 {
                        let alpha = ((hits * 255) / 16) as u8;
                        buf[row + px] = blend_pixel(buf[row + px], BltPixel::new(244, 63, 94), alpha);
                    }
                }
            }
        }
        AppIconKind::LinuxTerminal => {
            // Темний скляний термінал із яскраво-зеленим промптом >_
            draw_aa_rounded_rect(buf, sw, sh, (x + 7) as i32, (y + 9) as i32, 30, 26, 6, BltPixel::new(9, 13, 22), 255);
            draw_aa_rounded_rect(buf, sw, sh, (x + 12) as i32, (y + 15) as i32, 4, 3, 1, BltPixel::new(74, 222, 128), 255);
            draw_aa_rounded_rect(buf, sw, sh, (x + 15) as i32, (y + 18) as i32, 4, 3, 1, BltPixel::new(74, 222, 128), 255);
            draw_aa_rounded_rect(buf, sw, sh, (x + 12) as i32, (y + 21) as i32, 4, 3, 1, BltPixel::new(74, 222, 128), 255);
            draw_aa_rounded_rect(buf, sw, sh, (x + 21) as i32, (y + 24) as i32, 9, 3, 1, BltPixel::new(74, 222, 128), 255);
        }
        AppIconKind::DirectX12 => {
            // Неоновий кристал DirectX 12
            draw_aa_rounded_rect(buf, sw, sh, (x + 8) as i32, (y + 8) as i32, 28, 28, 8, BltPixel::new(14, 165, 233), 240);
            draw_aa_rounded_rect(buf, sw, sh, (x + 14) as i32, (y + 14) as i32, 16, 16, 5, BltPixel::new(186, 230, 253), 255);
        }
        AppIconKind::AndroidApp => {
            // Гладкий зелений корпус Android + очі
            draw_aa_rounded_rect(buf, sw, sh, (x + 11) as i32, (y + 11) as i32, 22, 10, 5, BltPixel::new(34, 197, 94), 255);
            draw_aa_rounded_rect(buf, sw, sh, (x + 11) as i32, (y + 22) as i32, 22, 13, 4, BltPixel::new(34, 197, 94), 255);
            draw_aa_rounded_rect(buf, sw, sh, (x + 15) as i32, (y + 14) as i32, 3, 3, 1, BltPixel::new(255, 255, 255), 255);
            draw_aa_rounded_rect(buf, sw, sh, (x + 26) as i32, (y + 14) as i32, 3, 3, 1, BltPixel::new(255, 255, 255), 255);
        }
        AppIconKind::AndroidOpenGL => {
            // Смарагдова сфера OpenGL ES
            draw_aa_rounded_rect(buf, sw, sh, (x + 8) as i32, (y + 10) as i32, 28, 24, 10, BltPixel::new(16, 185, 129), 245);
            draw_aa_rounded_rect(buf, sw, sh, (x + 14) as i32, (y + 15) as i32, 16, 14, 6, BltPixel::new(167, 243, 208), 255);
        }
    }
}
/// Малює фірмовий неоново-блакитний трикутний курсор зі світінням (як на ескізі)
pub fn draw_neon_cursor(buf: &mut [BltPixel], sw: usize, sh: usize, cx: i32, cy: i32) {
    // 18 рядків векторної маски стрілки-бумеранга (0 = прозоро, 1 = неонове світіння, 2 = яскравий контур, 3 = темне ядро)
    const CURSOR_MAP: [&[u8]; 18] = [
        b"1200000000000000",
        b"1222000000000000",
        b"1232220000000000",
        b"1233322200000000",
        b"1233333222000000",
        b"0123333332220000",
        b"0123333333322200",
        b"0123333333333221",
        b"0012333333322210",
        b"0012333322211000",
        b"0012333211000000",
        b"0001233210000000",
        b"0001232100000000",
        b"0001232100000000",
        b"0000122100000000",
        b"0000121000000000",
        b"0000121000000000",
        b"0000010000000000",
    ];

    let glow = BltPixel::new(14, 116, 180);
    let edge = BltPixel::new(125, 225, 255);
    let core = BltPixel::new(10, 18, 34);

    for (ry, row_bytes) in CURSOR_MAP.iter().enumerate() {
        let py = cy + (ry as i32);
        if py < 0 || py >= (sh as i32) {
            continue;
        }
        let row_offset = (py as usize) * sw;
        for (rx, &cell) in row_bytes.iter().enumerate() {
            if cell == b'0' {
                continue;
            }
            let px = cx + (rx as i32);
            if px < 0 || px >= (sw as i32) {
                continue;
            }
            let idx = row_offset + (px as usize);
            buf[idx] = match cell {
                b'1' => blend_pixel(buf[idx], glow, 130),
                b'2' => edge,
                _ => blend_pixel(buf[idx], core, 220),
            };
        }
    }
}
