#![allow(dead_code)]

use core::ffi::c_void;
use uefi::boot::{self, SearchType};
use uefi::proto::console::pointer::Pointer;
use uefi::proto::unsafe_protocol;
use uefi::{Guid, Status};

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
#[unsafe_protocol(ABS_POINTER_GUID)]
struct AbsPointerProtocol {
    reset: extern "efiapi" fn(*mut AbsPointerProtocol, bool) -> Status,
    get_state: extern "efiapi" fn(*mut AbsPointerProtocol, *mut AbsPointerState) -> Status,
    wait_for_input: *mut c_void,
    mode: *const AbsPointerMode,
}

#[derive(Debug, Clone, Copy)]
pub struct PointerFrame {
    pub x: i32,
    pub y: i32,
    pub moved: bool,
    pub left_down: bool,
    pub left_just_pressed: bool,
    pub left_just_released: bool,
    pub right_just_pressed: bool,
}

pub struct MouseToTouchBridge {
    pub cursor_x: i32,
    pub cursor_y: i32,
    was_left: bool,
    was_right: bool,
    usb_connected: bool,
}

impl MouseToTouchBridge {
    pub const fn new(start_x: i32, start_y: i32) -> Self {
        Self {
            cursor_x: start_x,
            cursor_y: start_y,
            was_left: false,
            was_right: false,
            usb_connected: false,
        }
    }

    pub fn poll_pointer(&mut self, screen_w: i32, screen_h: i32) -> PointerFrame {
        // Примусово ініціалізуємо всі USB HID пристрої при першому опитуванні
        if !self.usb_connected {
            if let Ok(all_handles) = boot::locate_handle_buffer(SearchType::AllHandles) {
                for &h in all_handles.iter() {
                    let _ = boot::connect_controller(h, None, None, true);
                }
            }
            self.usb_connected = true;
        }

        let mut moved = false;
        let mut left_now = self.was_left;
        let mut right_now = self.was_right;
        let mut got_abs = false;

        // 1. Перебираємо УСІ протоколи AbsolutePointer (знайде саме usb-tablet у QEMU)
        if let Ok(handles) = boot::locate_handle_buffer(SearchType::ByProtocol(&ABS_POINTER_GUID)) {
            for &handle in handles.iter() {
                if let Ok(mut iface) = unsafe {
                    boot::open_protocol::<AbsPointerProtocol>(
                        boot::OpenProtocolParams {
                            handle,
                            agent: boot::image_handle(),
                            controller: None,
                        },
                        boot::OpenProtocolAttributes::GetProtocol,
                    )
                } {
                    let proto_ptr: *mut AbsPointerProtocol = &mut *iface;
                    unsafe {
                        let mut state = AbsPointerState {
                            current_x: 0,
                            current_y: 0,
                            current_z: 0,
                            active_buttons: 0,
                        };
                        if ((*proto_ptr).get_state)(proto_ptr, &mut state) == Status::SUCCESS {
                            let mode = &*(*proto_ptr).mode;
                            if mode.abs_max_x > mode.abs_min_x && mode.abs_max_y > mode.abs_min_y {
                                got_abs = true;
                                let max_x = (mode.abs_max_x - mode.abs_min_x) as i64;
                                let max_y = (mode.abs_max_y - mode.abs_min_y) as i64;

                                let rel_x = state.current_x.saturating_sub(mode.abs_min_x) as i64;
                                let rel_y = state.current_y.saturating_sub(mode.abs_min_y) as i64;

                                let new_x = ((rel_x * (screen_w as i64)) / max_x) as i32;
                                let new_y = ((rel_y * (screen_h as i64)) / max_y) as i32;

                                if new_x != self.cursor_x || new_y != self.cursor_y {
                                    self.cursor_x = new_x.clamp(0, screen_w.saturating_sub(8));
                                    self.cursor_y = new_y.clamp(0, screen_h.saturating_sub(8));
                                    moved = true;
                                }
                                left_now = (state.active_buttons & 0x1) != 0;
                                right_now = (state.active_buttons & 0x2) != 0;
                                break;
                            }
                        }
                    }
                }
            }
        }

        // 2. Резерв: перебираємо УСІ SimplePointer (PS/2 миша)
        if !got_abs {
            if let Ok(handles) = boot::locate_handle_buffer(SearchType::ByProtocol(&<Pointer as uefi::Identify>::GUID)) {
                for &handle in handles.iter() {
                    if let Ok(mut pointer) = boot::open_protocol_exclusive::<Pointer>(handle) {
                        if let Ok(Some(state)) = pointer.read_state() {
                            let dx = (state.relative_movement[0] / 4096) as i32;
                            let dy = (state.relative_movement[1] / 4096) as i32;
                            if dx != 0 || dy != 0 {
                                self.cursor_x = (self.cursor_x + dx).clamp(0, screen_w.saturating_sub(8));
                                self.cursor_y = (self.cursor_y + dy).clamp(0, screen_h.saturating_sub(8));
                                moved = true;
                            }
                            left_now = state.button[0];
                            right_now = state.button[1];
                            break;
                        }
                    }
                }
            }
        }

        let frame = PointerFrame {
            x: self.cursor_x,
            y: self.cursor_y,
            moved,
            left_down: left_now,
            left_just_pressed: !self.was_left && left_now,
            left_just_released: self.was_left && !left_now,
            right_just_pressed: !self.was_right && right_now,
        };

        self.was_left = left_now;
        self.was_right = right_now;
        frame
    }
}
