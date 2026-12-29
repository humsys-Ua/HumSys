#![allow(dead_code)]

/// Типи операційних середовищ («Примар»), які підтримує HumSys
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhantomTarget {
    WindowsPE,   // Файли .exe / .dll (сигнатура MZ)
    LinuxELF,    // Виконувані файли Linux (сигнатура 0x7F 'E' 'L' 'F')
    AndroidDEX,  // Додатки Android (сигнатура 'd' 'e' 'x')
    NativeRust,  // Рідні модулі самої HumSys (сигнатура 'H' 'U' 'M')
    Unknown,     // Невідомий формат
}

/// Сканер заголовків (Magic Numbers) для миттєвого вибору Примари
pub struct MagicScanner;

impl MagicScanner {
    /// Аналізує перші байти файлу без завантаження його в пам'ять цілком
    pub fn identify(header_bytes: &[u8]) -> PhantomTarget {
        if header_bytes.len() < 4 {
            return PhantomTarget::Unknown;
        }

        match &header_bytes[0..4] {
            // Windows Executable (MZ..)
            [0x4D, 0x5A, _, _] => PhantomTarget::WindowsPE,

            // Linux / POSIX ELF (0x7F E L F)
            [0x7F, 0x45, 0x4C, 0x46] => PhantomTarget::LinuxELF,

            // Android Dalvik Executable (d e x \n)
            [0x64, 0x65, 0x78, 0x0A] => PhantomTarget::AndroidDEX,

            // Рідний бінарний модуль HumSys (H U M \0)
            [0x48, 0x55, 0x4D, 0x00] => PhantomTarget::NativeRust,

            _ => PhantomTarget::Unknown,
        }
    }

    /// Повертає текстову назву потрібної Примари для диспетчера
    pub fn phantom_name(target: PhantomTarget) -> &'static str {
        match target {
            PhantomTarget::WindowsPE => "Windows Phantom (Win32/DirectX Stub)",
            PhantomTarget::LinuxELF => "Linux Phantom (POSIX/Vulkan Stub)",
            PhantomTarget::AndroidDEX => "Android Phantom (ART Runtime Stub)",
            PhantomTarget::NativeRust => "HumSys Native Core Module",
            PhantomTarget::Unknown => "Unknown Binary Format",
        }
    }
}

