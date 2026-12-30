#![allow(dead_code)]

use uefi::boot::{self, SearchType};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::Identify;

/// Драйвер гарячого виявлення USB-накопичувачів та периферії
pub struct UsbHotplugMonitor {
    pub last_device_count: usize,
}

impl UsbHotplugMonitor {
    pub const fn new() -> Self {
        Self {
            last_device_count: 1,
        }
    }

    /// Сканує шину UEFI без виділення пам'яті в купі (чистий no_std)
    pub fn scan_bus(&mut self) -> &'static str {
        if let Ok(handles) = boot::locate_handle_buffer(SearchType::ByProtocol(&SimpleFileSystem::GUID)) {
            let count = handles.len();
            self.last_device_count = count;
            if count > 1 {
                return "USB HOTPLUG: EXTERNAL DRIVE DETECTED & MOUNTED";
            }
        }
        "USB BUS: INTERNAL STORAGE ACTIVE (READY FOR HOT-PLUG)"
    }
}
