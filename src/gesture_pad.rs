#![allow(dead_code)]

use uefi::boot;
use uefi::proto::console::pointer::Pointer;

/// Швидкі жестові команди мишею/тачпадом для перемикання ОС без клавіатури
pub struct GestureNavigationEngine {
    was_right_pressed: bool,
}

impl GestureNavigationEngine {
    pub const fn new() -> Self {
        Self {
            was_right_pressed: false,
        }
    }

    /// Перевіряє клік правою кнопкою миші (або тап двома пальцями) для миттєвої зміни ОС
    pub fn poll_quick_gesture(&mut self) -> bool {
        let Ok(handle) = boot::get_handle_for_protocol::<Pointer>() else {
            return false;
        };
        let Ok(mut pointer) = boot::open_protocol_exclusive::<Pointer>(handle) else {
            return false;
        };

        if let Ok(Some(state)) = pointer.read_state() {
            // state.button[1] — це права кнопка миші (тап двома пальцями на тачпаді)
            let right_now = state.button[1];
            let triggered = !self.was_right_pressed && right_now;
            self.was_right_pressed = right_now;
            return triggered;
        }
        false
    }
}
