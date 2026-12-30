#![allow(dead_code)]

use uefi::boot;
use uefi::proto::console::pointer::Pointer;

/// Типи сенсорних подій, які розуміє Android Phantom (Linux Input / Android MotionEvent)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AndroidTouchEvent {
    TouchDown { x: i32, y: i32 }, // Ліва кнопка натиснута (палець торкнувся екрана)
    TouchMove { x: i32, y: i32 }, // Рух миші при затиснутій лівій кнопці (свайп / ведення)
    TouchUp { x: i32, y: i32 },   // Ліву кнопку відпущено (палець піднято)
    Hover { x: i32, y: i32 },     // Просте переміщення курсора без натискання
}

/// Драйвер-міст, що перетворює фізичну мишу у віртуальний тачскрін для Android
pub struct MouseToTouchBridge {
    pub cursor_x: i32,
    pub cursor_y: i32,
    was_left_pressed: bool,
}

impl MouseToTouchBridge {
    pub const fn new(start_x: i32, start_y: i32) -> Self {
        Self {
            cursor_x: start_x,
            cursor_y: start_y,
            was_left_pressed: false,
        }
    }

    /// Опитує мишу через UEFI Pointer і формує подію дотику
    pub fn poll_touch(&mut self, max_w: i32, max_h: i32) -> Option<AndroidTouchEvent> {
        let handle = boot::get_handle_for_protocol::<Pointer>().ok()?;
        let mut pointer = boot::open_protocol_exclusive::<Pointer>(handle).ok()?;

        let state = pointer.read_state().ok()??;

        // Оновлюємо координати курсора з урахуванням меж екрана
        let dx = state.relative_movement[0] / 4096;
        let dy = state.relative_movement[1] / 4096;

        self.cursor_x = (self.cursor_x + dx).clamp(0, max_w - 8);
        self.cursor_y = (self.cursor_y + dy).clamp(0, max_h - 8);

        // state.button[0] — це ліва кнопка миші в uefi 0.32
        let is_pressed = state.button[0];

        let event = match (self.was_left_pressed, is_pressed) {
            (false, true) => Some(AndroidTouchEvent::TouchDown {
                x: self.cursor_x,
                y: self.cursor_y,
            }),
            (true, true) => {
                if dx != 0 || dy != 0 {
                    Some(AndroidTouchEvent::TouchMove {
                        x: self.cursor_x,
                        y: self.cursor_y,
                    })
                } else {
                    None
                }
            }
            (true, false) => Some(AndroidTouchEvent::TouchUp {
                x: self.cursor_x,
                y: self.cursor_y,
            }),
            (false, false) => {
                if dx != 0 || dy != 0 {
                    Some(AndroidTouchEvent::Hover {
                        x: self.cursor_x,
                        y: self.cursor_y,
                    })
                } else {
                    None
                }
            }
        };

        self.was_left_pressed = is_pressed;
        event
    }

    /// Переводить глобальні координати екрана у локальні координати всередині вікна Android
    pub fn map_to_window(
        global_x: i32,
        global_y: i32,
        win_x: usize,
        win_y: usize,
        win_w: usize,
        win_h: usize,
    ) -> Option<(u16, u16)> {
        let wx = win_x as i32;
        let wy = win_y as i32;
        let ww = win_w as i32;
        let wh = win_h as i32;

        if global_x >= wx && global_x < wx + ww && global_y >= wy && global_y < wy + wh {
            Some(((global_x - wx) as u16, (global_y - wy) as u16))
        } else {
            None
        }
    }
}
