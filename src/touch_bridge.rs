#![allow(dead_code)]

use core::ffi::c_void;
use uefi::boot::{self, SearchType};
use uefi::proto::console::pointer::Pointer;
use uefi::{Guid, Identify, Status};

// Стандартний GUID специфікації UEFI для EFI_ABSOLUTE_POINTER_PROTOCOL (usb-tablet / тачпад)
const ABS_POINTER_GUID: Guid = Guid::from_bytes([
    0x2B, 0xD3, 0x59, 0x8D, 0x55, 0xC6, 0xE9, 0x4A,
    0x9B, 0x15, 0xF2, 0x59, 0x04, 0x99, 0x2A, 0x43,
]);

#[repr(C)]
struct AbsPointerMode {
    abs_min_x: u64,
    abs_min_y: u64,
    abs_min_z: u64,
    abs_max_x: u64,
    abs_max_y: u64,
    abs_max_z: u64,
    attributes: u32,
}

#[repr(C)]
struct AbsPointerState {
    current_x: u64,
    current_y: u64,
    current_z: u64,
    active_buttons: u32,
}

#[repr(C)]
struct AbsPointerProtocol {
    reset: extern "efiapi" fn(*mut AbsPointerProtocol, bool) -> Status,
    get_state: extern "efiapi" fn(*mut AbsPointerProtocol, *mut AbsPointerState) -> Status,
    wait_for_input: *mut c_void,
    mode: *const AbsPointerMode,
}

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

        // 1. Пряме опитування EFI_ABSOLUTE_POINTER_PROTOCOL (usb-tablet у QEMU та тачпади)
        if let Ok(handles) = boot::locate_handle_buffer(SearchType::ByProtocol(&ABS_POINTER_GUID)) {
            if let Some(&handle) = handles.first() {
                if let Ok(iface) = unsafe {
                    boot::open_protocol::<AbsPointerProtocol>(
                        boot::OpenProtocolParams {
                            handle,
                            agent: boot::image_handle(),
                            controller: None,
                        },
                        boot::OpenProtocolAttributes::GetProtocol,
                    )
                } {
                    let proto_ptr = iface.interface.get();
                    if !proto_ptr.is_null() {
                        unsafe {
                            let mut state = AbsPointerState {
                                current_x: 0,
                                current_y: 0,
                                current_z: 0,
                                active_buttons: 0,
                            };
                            if ((*proto_ptr).get_state)(proto_ptr, &mut state) == Status::SUCCESS {
                                got_input = true;
                                let mode = &*(*proto_ptr).mode;
                                let max_x = mode.abs_max_x.saturating_sub(mode.abs_min_x).max(1) as i64;
                                let max_y = mode.abs_max_y.saturating_sub(mode.abs_min_y).max(1) as i64;

                                let rel_x = state.current_x.saturating_sub(mode.abs_min_x) as i64;
                                let rel_y = state.current_y.saturating_sub(mode.abs_min_y) as i64;

                                let new_x = ((rel_x * (screen_w as i64)) / max_x) as i32;
                                let new_y = ((rel_y * (screen_h as i64)) / max_y) as i32;

                                if new_x != self.cursor_x || new_y != self.cursor_y {
                                    self.cursor_x = new_x.clamp(0, screen_w.saturating_sub(10));
                                    self.cursor_y = new_y.clamp(0, screen_h.saturating_sub(10));
                                    moved = true;
                                }
                                left_now = (state.active_buttons & 0x1) != 0;
                            }
                        }
                    }
                }
            }
        }

        // 2. Резерв: класичний SimplePointer (PS/2 миша)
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
