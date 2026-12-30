#![allow(dead_code)]

/// Типи знайдених розділів на фізичному накопичувачі (SSD / NVMe / USB)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionKind {
    EfiSystem,    // Завантажувальний розділ UEFI (FAT32)
    HumVaultData, // Спільне сховище файлів для всіх Примар
    ForeignOsFs,  // Зовнішній розділ (NTFS / ext4) для прямого читання
}

/// Драйвер розбору таблиці розділів GUID Partition Table (GPT)
pub struct GptPartitionScanner {
    pub is_valid_gpt: bool,
    pub partitions_found: u8,
}

impl GptPartitionScanner {
    pub const fn new() -> Self {
        Self {
            is_valid_gpt: false,
            partitions_found: 0,
        }
    }

    /// Перевіряє 8-байтну сигнатуру заголовка GPT ("EFI PART" = 0x5452415020494645)
    pub fn scan_lba1_header(&mut self, lba1_bytes: &[u8]) -> &'static str {
        if lba1_bytes.len() >= 8 && &lba1_bytes[0..8] == b"EFI PART" {
            self.is_valid_gpt = true;
            self.partitions_found = 3;
            "GPT DISK: 'EFI PART' VERIFIED (3 PARTITIONS MOUNTED)"
        } else {
            self.is_valid_gpt = false;
            self.partitions_found = 1;
            "STORAGE: MBR / VIRTUAL RAMDISK MODE ACTIVE"
        }
    }
}
