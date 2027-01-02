#![allow(dead_code)]

use uefi::proto::console::gop::BltPixel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppIconKind {
    ChromeWin,
    DirectX12,
    OperaLinux,
    LinuxTerminal,
    AndroidApp,
    AndroidOpenGL,
}

fn put_box(buf: &mut [BltPixel], sw: usize, sh: usize, x: usize, y: usize, w: usize, h: usize, c: BltPixel) {
    let x1 = (x + w).min(sw);
    let y1 = (y + h).min(sh);
    for py in y..y1 {
        let row = py * sw;
        for px in x..x1 {
            buf[row + px] = c;
        }
    }
}

/// Малює 28x28 графічну іконку-плитку програми у буфер кадру
pub fn draw_app_tile(buf: &mut [BltPixel], sw: usize, sh: usize, kind: AppIconKind, x: usize, y: usize) {
    // М'яка підкладка-плитка 28x28
    put_box(buf, sw, sh, x + 2, y, 24, 28, BltPixel::new(30, 41, 59));
    put_box(buf, sw, sh, x, y + 2, 28, 24, BltPixel::new(30, 41, 59));

    match kind {
        AppIconKind::ChromeWin => {
            // Фірмові кольори Google Chrome: червоний верх, зелений лівий низ, жовтий правий низ, синій центр
            put_box(buf, sw, sh, x + 6, y + 4, 16, 6, BltPixel::new(234, 67, 53));
            put_box(buf, sw, sh, x + 4, y + 10, 7, 13, BltPixel::new(52, 168, 83));
            put_box(buf, sw, sh, x + 17, y + 10, 7, 13, BltPixel::new(251, 188, 5));
            put_box(buf, sw, sh, x + 9, y + 9, 10, 10, BltPixel::new(255, 255, 255));
            put_box(buf, sw, sh, x + 11, y + 11, 6, 6, BltPixel::new(66, 133, 244));
        }
        AppIconKind::DirectX12 => {
            // Синьо-бірюзовий кристал DirectX 12
            put_box(buf, sw, sh, x + 5, y + 5, 18, 18, BltPixel::new(14, 116, 144));
            put_box(buf, sw, sh, x + 8, y + 8, 12, 12, BltPixel::new(56, 189, 248));
            put_box(buf, sw, sh, x + 11, y + 11, 6, 6, BltPixel::new(255, 255, 255));
        }
        AppIconKind::OperaLinux => {
            // Червоне кільце Opera
            put_box(buf, sw, sh, x + 6, y + 4, 16, 20, BltPixel::new(239, 68, 68));
            put_box(buf, sw, sh, x + 10, y + 8, 8, 12, BltPixel::new(30, 41, 59));
        }
        AppIconKind::LinuxTerminal => {
            // Чорний термінал із зеленим символом >_
            put_box(buf, sw, sh, x + 4, y + 5, 20, 18, BltPixel::new(10, 14, 23));
            put_box(buf, sw, sh, x + 7, y + 9, 3, 2, BltPixel::new(74, 222, 128));
            put_box(buf, sw, sh, x + 10, y + 11, 3, 2, BltPixel::new(74, 222, 128));
            put_box(buf, sw, sh, x + 7, y + 13, 3, 2, BltPixel::new(74, 222, 128));
            put_box(buf, sw, sh, x + 14, y + 15, 6, 2, BltPixel::new(74, 222, 128));
        }
        AppIconKind::AndroidApp => {
            // Зелений значок Android
            put_box(buf, sw, sh, x + 7, y + 6, 14, 6, BltPixel::new(34, 197, 94));
            put_box(buf, sw, sh, x + 9, y + 8, 2, 2, BltPixel::new(255, 255, 255));
            put_box(buf, sw, sh, x + 17, y + 8, 2, 2, BltPixel::new(255, 255, 255));
            put_box(buf, sw, sh, x + 7, y + 13, 14, 10, BltPixel::new(34, 197, 94));
        }
        AppIconKind::AndroidOpenGL => {
            // Смарагдовий графічний шейдер OpenGL ES
            put_box(buf, sw, sh, x + 5, y + 6, 18, 16, BltPixel::new(16, 185, 129));
            put_box(buf, sw, sh, x + 9, y + 10, 10, 8, BltPixel::new(167, 243, 208));
        }
    }
}
