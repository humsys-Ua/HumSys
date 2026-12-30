#![allow(dead_code)]

use uefi::runtime;

/// Апаратний годинник реального часу (CMOS / UEFI Runtime Clock)
pub struct HardwareClock;

impl HardwareClock {
    /// Зчитує поточні годину та хвилину з мікросхеми годинника материнської плати
    pub fn read_hh_mm() -> (u8, u8) {
        if let Ok(time) = runtime::get_time() {
            (time.hour(), time.minute())
        } else {
            (12, 0)
        }
    }

    /// Форматує годину у компактний 5-символьний буфер "HH:MM" без виділення пам'яті в купі
    pub fn format_time_buf(hour: u8, minute: u8) -> [u8; 5] {
        let h1 = b'0' + (hour / 10) % 10;
        let h2 = b'0' + (hour % 10);
        let m1 = b'0' + (minute / 10) % 10;
        let m2 = b'0' + (minute % 10);
        [h1, h2, b':', m1, m2]
    }
}
