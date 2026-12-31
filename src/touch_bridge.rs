#![allow(dead_code)]

use uefi::boot;
use uefi::proto::console::pointer::{AbsolutePointer, Pointer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AndroidTouchEvent {
    TouchDown { x: usize, y: usize },
    TouchMove { x: usize, y: usize },
    TouchUp { x: usize, y: usize },
    Hover { x: usize, y: usize },
}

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

    pub fn poll_touch(&mut self, screen_w: i32, screen_h: i32) -> Option<AndroidTouchEvent> {
        let mut moved = false;
        let mut left_now = self.was_left_pressed;
        let mut got_input = false;

        // 1. Пріоритет: сучасний протокол AbsolutePointer (usb-tablet у QEMU та тачпади ноутбуків)
        if let Ok(abs_handle) = boot::get_handle_for_protocol::<AbsolutePointer>() {
            if let Ok(mut abs_ptr) = boot::open_protocol_exclusive::<AbsolutePointer>(abs_handle) {
                let mode = *abs_ptr.mode();
                if let Ok(Some(state)) = abs_ptr.read_state() {
                    got_input = true;
                    let max_x = (mode.absolute_max_x.saturating_sub(mode.absolute_min_x)).max(1) as i64;
                    let max_y = (mode.absolute_max_y.saturating_sub(mode.absolute_min_y)).max(1) as i64;

                    let rel_x = state.current_x.saturating_sub(mode.absolute_min_x) as i64;
                    let rel_y = state.current_y.saturating_sub(mode.absolute_min_y) as i64;

                    let new_x = ((rel_x * (screen_w as i64)) / max_x) as i32;
                    let new_y = ((rel_y * (screen_h as i64)) / max_y) as i32;

                    if new_x != self.cursor_x || new_y != self.cursor_y {
                        self.cursor_x = new_x.clamp(0, screen_w.saturating_sub(10));
                        self.cursor_y = new_y.clamp(0, screen_h.saturating_sub(10));
                        moved = true;
                    }
                    // Біт 0 (0x1) у active_buttons — це ліва кнопка миші / дотик
                    left_now = (state.active_buttons & 0x1) != 0;
                }
            }
        }

        // 2. Резерв: класичний відносний протокол SimplePointer (PS/2 миша)
        if !got_input {
            if let Ok(handle) = boot::get_handle_for_protocol::<Pointer>() {
                if let Ok(mut pointer) = boot::open_protocol_exclusive::<Pointer>(handle) {
                    if let Ok(Some(state)) = pointer.read_state() {
                        got_input = true;
                        let dx = (state.relative_movement[0] / 4096) as i32;
                        let dy = (state.relative_movement[1] / 4096) as i32;
                        if dx != 0 || dy != 0 {
                            self.cursor_x = (self.cursor_x + dx).clamp(0, screen_w.saturating_sub(10));
                            self.cursor_y = (self.cursor_y + dy).clamp(0, screen_h.saturating_sub(10));
                            moved = true;
                        }
                        left_now = state.button[0];
                    }
                }
            }
        }

        if !got_input {
            return None;
        }

        let x = self.cursor_x as usize;
        let y = self.cursor_y as usize;

        let event = match (self.was_left_pressed, left_now, moved) {
            (false, true, _) => Some(AndroidTouchEvent::TouchDown { x, y }),
            (true, true, true) => Some(AndroidTouchEvent::TouchMove { x, y }),
            (true, false, _) => Some(AndroidTouchEvent::TouchUp { x, y }),
            (false, false, true) => Some(AndroidTouchEvent::Hover { x, y }),
            _ => None,
        };

        self.was_left_pressed = left_now;
        event
    }

    pub fn map_to_window(
        global_x: usize,
        global_y: usize,
        win_x: usize,
        win_y: usize,
        win_w: usize,
        win_h: usize,
    ) -> Option<(u16, u16)> {
        if global_x >= win_x
            && global_x < win_x + win_w
            && global_y >= win_y + 28
            && global_y < win_y + win_h
        {
            let local_x = (global_x - win_x) as u16;
            let local_y = (global_y - (win_y + 28)) as u16;
            Some((local_x, local_y))
        } else {
            None
        }
    }
}
