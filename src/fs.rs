#![allow(dead_code)]

use crate::scanner::{MagicScanner, PhantomTarget};
use uefi::boot;
use uefi::proto::media::file::{File, FileAttribute, FileMode};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::CStr16;

/// Файловий менеджер ядра HumSys, який зчитує заголовки реальних файлів із диска
pub struct StorageScanner;

impl StorageScanner {
    /// Відкриває кореневий розділ завантажувального диска і сканує реальний файл за його іменем
    pub fn probe_file_on_disk(filename: &CStr16) -> PhantomTarget {
        let Ok(fs_handle) = boot::get_handle_for_protocol::<SimpleFileSystem>() else {
            return PhantomTarget::Unknown;
        };

        let Ok(mut sfs) = boot::open_protocol_exclusive::<SimpleFileSystem>(fs_handle) else {
            return PhantomTarget::Unknown;
        };

        let Ok(mut root_dir) = sfs.open_volume() else {
            return PhantomTarget::Unknown;
        };

        // Відкриваємо файл тільки для читання
        let Ok(file_handle) = root_dir.open(filename, FileMode::Read, FileAttribute::empty()) else {
            return PhantomTarget::Unknown;
        };

        let Some(mut regular_file) = file_handle.into_regular_file() else {
            return PhantomTarget::Unknown;
        };

        // Зчитуємо лише перші 4 байти файлу (Magic Numbers) без завантаження всього файлу в RAM
        let mut header_buf = [0u8; 4];
        if let Ok(bytes_read) = regular_file.read(&mut header_buf) {
            if bytes_read == 4 {
                return MagicScanner::identify(&header_buf);
            }
        }

        PhantomTarget::Unknown
    }
}
