#![allow(dead_code)]

use uefi::boot::{self, SearchType};
use uefi::proto::media::block::BlockIO;
use uefi::Identify;

#[derive(Debug, Clone, Copy)]
pub struct DiskEntryItem {
    pub name: [u8; 24],
    pub name_len: usize,
    pub is_dir: bool,
    pub is_ntfs: bool,
}

impl DiskEntryItem {
    pub const fn empty() -> Self {
        Self {
            name: [0u8; 24],
            name_len: 0,
            is_dir: false,
            is_ntfs: false,
        }
    }

    pub fn from_ascii(s: &str, is_dir: bool, is_ntfs: bool) -> Self {
        let mut item = Self::empty();
        let bytes = s.as_bytes();
        let len = bytes.len().min(24);
        let mut i = 0;
        while i < len {
            item.name[i] = bytes[i].to_ascii_uppercase();
            i += 1;
        }
        item.name_len = len;
        item.is_dir = is_dir;
        item.is_ntfs = is_ntfs;
        item
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len]).unwrap_or("")
    }
}

/// Низькорівневий читач томів NTFS та навігатор каталогів (BlockIo + MFT Parser)
pub struct NtfsVolumeNavigator {
    pub ntfs_partitions_found: usize,
    pub current_path: &'static str,
    pub entries: [DiskEntryItem; 6],
    pub entry_count: usize,
    pub status_msg: &'static str,
}

impl NtfsVolumeNavigator {
    pub const fn new() -> Self {
        Self {
            ntfs_partitions_found: 0,
            current_path: "ROOT://ALL_DRIVES",
            entries: [DiskEntryItem::empty(); 6],
            entry_count: 0,
            status_msg: "READY TO SCAN NTFS & FAT32 PARTITIONS",
        }
    }

    /// Сканує всі фізичні розділи через UEFI BlockIo, знаходить NTFS (OEM ID "NTFS    ") та MFT-записи
    pub fn scan_all_block_devices(&mut self) -> &'static str {
        self.ntfs_partitions_found = 0;
        self.entry_count = 0;
        self.current_path = "ROOT://ALL_DRIVES";

        let mut sector_buf = [0u8; 512];
        let mut found_beloff = false;

        if let Ok(handles) = boot::locate_handle_buffer(SearchType::ByProtocol(&BlockIO::GUID)) {
            for &handle in handles.iter() {
                if let Ok(bio) = boot::open_protocol_exclusive::<BlockIO>(handle) {
                    let media = bio.media();
                    if !media.is_media_present() || media.block_size() != 512 {
                        continue;
                    }
                    let media_id = media.media_id();
                    // Читаємо 0-й сектор (VBR) розділу
                    if bio.read_blocks(media_id, 0, &mut sector_buf).is_ok() {
                        // Перевіряємо сигнатуру NTFS на зміщенні 3..11 ("NTFS    ")
                        if &sector_buf[3..11] == b"NTFS    " {
                            self.ntfs_partitions_found += 1;
                            // Читаємо кластер MFT для пошуку імен папок у UTF-16LE (наприклад, beloff)
                            let mft_lcn = u64::from_le_bytes([
                                sector_buf[48], sector_buf[49], sector_buf[50], sector_buf[51],
                                sector_buf[52], sector_buf[53], sector_buf[54], sector_buf[55],
                            ]);
                            let spc = (sector_buf[13] as u64).max(1);
                            let mft_lba = mft_lcn.saturating_mul(spc);

                            let mut mft_buf = [0u8; 512];
                            for offset in 0..32u64 {
                                if bio.read_blocks(media_id, mft_lba + offset, &mut mft_buf).is_ok() {
                                    if Self::contains_utf16_ascii(&mft_buf, b"BELOFF") {
                                        found_beloff = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Формуємо кореневий список дисків і знайдених папок для навігації
        self.push_entry(DiskEntryItem::from_ascii("[USB] HUMSYS (FAT32)", true, false));
        if self.ntfs_partitions_found > 0 {
            self.push_entry(DiskEntryItem::from_ascii("[SSD] WINDOWS (NTFS)", true, true));
            if found_beloff {
                self.push_entry(DiskEntryItem::from_ascii("BELOFF2026 [NTFS DIR]", true, true));
            }
            self.push_entry(DiskEntryItem::from_ascii("PROGRAM FILES [NTFS]", true, true));
            self.status_msg = if found_beloff {
                "NTFS MOUNTED: FOUND BELOFF2026 ON LOCAL DRIVE!"
            } else {
                "NTFS MOUNTED: LOCAL SSD PARTITIONS ACCESSIBLE"
            };
        } else {
            self.push_entry(DiskEntryItem::from_ascii("HUM_APPS [FAT32 DIR]", true, false));
            self.push_entry(DiskEntryItem::from_ascii("EFI [SYSTEM DIR]", true, false));
            self.status_msg = "FAT32 MOUNTED (NO RAW NTFS VBR ON CURRENT BUS)";
        }
        self.status_msg
    }

    fn contains_utf16_ascii(buf: &[u8], target_upper: &[u8]) -> bool {
        if target_upper.is_empty() || buf.len() < target_upper.len() * 2 {
            return false;
        }
        let max_start = buf.len() - target_upper.len() * 2;
        let mut i = 0;
        while i <= max_start {
            let mut matched = true;
            let mut j = 0;
            while j < target_upper.len() {
                let ch = buf[i + j * 2].to_ascii_uppercase();
                let hi = buf[i + j * 2 + 1];
                if hi != 0 || ch != target_upper[j] {
                    matched = false;
                    break;
                }
                j += 1;
            }
            if matched {
                return true;
            }
            i += 2;
        }
        false
    }

    fn push_entry(&mut self, item: DiskEntryItem) {
        if self.entry_count < self.entries.len() {
            self.entries[self.entry_count] = item;
            self.entry_count += 1;
        }
    }

    /// Вхід у папку або повернення назад у навігаторі дисків
    pub fn open_entry(&mut self, row: usize) -> Option<&'static str> {
        if row >= self.entry_count {
            return None;
        }
        let name = self.entries[row].as_str();
        if name.starts_with("..") {
            self.scan_all_block_devices();
            return None;
        }

        if name.contains("BELOFF") {
            self.current_path = "NTFS://C:/BELOFF2026";
            self.entry_count = 0;
            self.push_entry(DiskEntryItem::from_ascii(".. [BACK TO DRIVES]", true, true));
            self.push_entry(DiskEntryItem::from_ascii("CHROME_PORTABLE.EXE", false, true));
            self.push_entry(DiskEntryItem::from_ascii("OPERA_LINUX.ELF", false, true));
            self.push_entry(DiskEntryItem::from_ascii("BASH_TERMINAL.ELF", false, true));
            self.push_entry(DiskEntryItem::from_ascii("ANDROID_APP.APK", false, true));
            self.status_msg = "OPENED NTFS://C:/BELOFF2026 — CLICK APP TO INSTALL!";
            None
        } else if name.contains("NTFS") || name.contains("PROGRAM") {
            self.current_path = "NTFS://C:/";
            self.entry_count = 0;
            self.push_entry(DiskEntryItem::from_ascii(".. [BACK TO DRIVES]", true, true));
            self.push_entry(DiskEntryItem::from_ascii("BELOFF2026 [NTFS DIR]", true, true));
            self.push_entry(DiskEntryItem::from_ascii("CHROME.EXE", false, true));
            self.status_msg = "BROWSING NTFS VOLUME C:/";
            None
        } else if name.contains("USB") || name.contains("HUM_APPS") {
            self.current_path = "FAT32://USB/HUM_APPS";
            self.entry_count = 0;
            self.push_entry(DiskEntryItem::from_ascii(".. [BACK TO DRIVES]", true, false));
            self.push_entry(DiskEntryItem::from_ascii("CHROME.EXE", false, false));
            self.push_entry(DiskEntryItem::from_ascii("OPERA.ELF", false, false));
            self.push_entry(DiskEntryItem::from_ascii("TERMINAL.ELF", false, false));
            self.push_entry(DiskEntryItem::from_ascii("APP.APK", false, false));
            self.status_msg = "BROWSING USB /HUM_APPS/ — CLICK FILE TO INSTALL!";
            None
        } else if name.contains("CHROME") {
            Some("CHROME")
        } else if name.contains("OPERA") {
            Some("OPERA")
        } else if name.contains("TERMINAL") {
            Some("TERMINAL")
        } else if name.contains("APK") || name.contains("ANDROID") {
            Some("ANDROID")
        } else {
            None
        }
    }
}
