#![allow(dead_code)]

use crate::scanner::PhantomTarget;

/// Метадані розібраного виконуваного файлу, готові до завантаження в пісочницю
#[derive(Debug, Clone, Copy)]
pub struct ExecutableImage {
    pub target_os: PhantomTarget,
    pub is_64bit: bool,
    pub entry_point_offset: u64,
    pub required_memory_kb: u64,
}

/// Завантажувач бінарних форматів (PE для Windows, ELF для Linux)
pub struct BinaryLoader;

impl BinaryLoader {
    /// Розбирає заголовок файлу (мінімум перші 64 байти) та витягує точку входу
    pub fn parse_binary(header: &[u8], target: PhantomTarget) -> Result<ExecutableImage, &'static str> {
        if header.len() < 64 {
            return Err("Файл занадто малий для коректного заголовка");
        }

        match target {
            PhantomTarget::LinuxELF => Self::parse_elf64(header),
            PhantomTarget::WindowsPE => Self::parse_pe_stub(header),
            PhantomTarget::AndroidDEX => Ok(ExecutableImage {
                target_os: PhantomTarget::AndroidDEX,
                is_64bit: true,
                entry_point_offset: 0x0000_0070,
                required_memory_kb: 65536, // 64 МБ для віртуальної машини ART
            }),
            _ => Err("Формат не підтримується для прямого завантаження"),
        }
    }

    /// Розбір справжнього 64-бітного заголовка Linux ELF (Executable and Linkable Format)
    fn parse_elf64(header: &[u8]) -> Result<ExecutableImage, &'static str> {
        // Байт 4 у заголовку ELF вказує розрядність: 1 = 32-bit, 2 = 64-bit
        let elf_class = header[4];
        if elf_class != 2 {
            return Err("Підтримуються лише 64-бітні (x86_64) ELF файли");
        }

        // У 64-бітному ELF адреса точки входу (e_entry) лежить у байтах 24..32 (Little Endian)
        let entry_bytes: [u8; 8] = header[24..32]
            .try_into()
            .map_err(|_| "Помилка читання точки входу ELF")?;
        let entry_point = u64::from_le_bytes(entry_bytes);

        Ok(ExecutableImage {
            target_os: PhantomTarget::LinuxELF,
            is_64bit: true,
            entry_point_offset: entry_point,
            required_memory_kb: 16384, // 16 МБ базовий резерв
        })
    }

    /// Розбір заголовка Windows PE (DOS MZ Header -> вказівник на PE-заголовок)
    fn parse_pe_stub(header: &[u8]) -> Result<ExecutableImage, &'static str> {
        // У форматі Windows MZ байти 60..64 (0x3C) зберігають зміщення до заголовка "PE\0\0"
        let pe_offset_bytes: [u8; 4] = header[60..64]
            .try_into()
            .map_err(|_| "Помилка читання зміщення PE")?;
        let pe_offset = u32::from_le_bytes(pe_offset_bytes) as u64;

        Ok(ExecutableImage {
            target_os: PhantomTarget::WindowsPE,
            is_64bit: true,
            entry_point_offset: pe_offset + 0x28, // Стандартне зміщення AddressOfEntryPoint
            required_memory_kb: 131072,          // 128 МБ базовий резерв для Win32/DirectX
        })
    }
}
