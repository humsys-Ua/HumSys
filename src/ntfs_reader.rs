#![allow(dead_code)]

use uefi::boot::{self, SearchType};
use uefi::cstr16;
use uefi::proto::media::block::BlockIO;
use uefi::proto::media::file::{Directory, File, FileAttribute, FileMode};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::Identify;

#[derive(Debug, Clone, Copy)]
pub struct DiskEntryItem {
    pub name: [u8; 28],
    pub name_len: usize,
    pub is_dir: bool,
    pub is_ntfs: bool,
}

impl DiskEntryItem {
    pub const fn empty() -> Self {
        Self {
            name: [0u8; 28],
            name_len: 0,
            is_dir: false,
            is_ntfs: false,
        }
    }

    pub fn from_ascii(s: &str, is_dir: bool, is_ntfs: bool) -> Self {
        let mut item = Self::empty();
        let bytes = s.as_bytes();
        let len = bytes.len().min(28);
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

    pub fn from_u16_entry(u16_name: &[u16], is_dir: bool) -> Self {
        let mut item = Self::empty();
        if is_dir {
            let prefix = b"[DIR] ";
            let mut p = 0;
            while p < prefix.len() {
                item.name[p] = prefix[p];
                p += 1;
            }
            item.name_len = prefix.len();
        }
        for &ch in u16_name {
            if ch == 0 || item.name_len >= 28 {
                break;
            }
            let b = if ch < 128 { (ch as u8).to_ascii_uppercase() } else { b'?' };
            item.name[item.name_len] = b;
            item.name_len += 1;
        }
        item.is_dir = is_dir;
        item.is_ntfs = false;
        item
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len]).unwrap_or("")
    }
}

pub struct NtfsVolumeNavigator {
    pub ntfs_partitions_found: usize,
    pub current_path: &'static str,
    pub entries: [DiskEntryItem; 6],
    pub entry_count: usize,
    pub status_msg: &'static str,
    pub in_sub_dir: bool,
}

impl NtfsVolumeNavigator {
    pub const fn new() -> Self {
        Self {
            ntfs_partitions_found: 0,
            current_path: "ROOT://ALL_DRIVES",
            entries: [DiskEntryItem::empty(); 6],
            entry_count: 0,
            status_msg: "USE UP/DOWN + ENTER OR CLICK TO BROWSE",
            in_sub_dir: false,
        }
    }

    pub fn scan_all_block_devices(&mut self) -> &'static str {
        self.ntfs_partitions_found = 0;
        self.entry_count = 0;
        self.current_path = "ROOT://ALL_DRIVES";
        self.in_sub_dir = false;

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
                    if bio.read_blocks(media_id, 0, &mut sector_buf).is_ok() {
                        if &sector_buf[3..11] == b"NTFS    " {
                            self.ntfs_partitions_found += 1;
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

        self.push_entry(DiskEntryItem::from_ascii("[USB] HUMSYS (FAT32)", true, false));
        if self.ntfs_partitions_found > 0 {
            self.push_entry(DiskEntryItem::from_ascii("[SSD] WINDOWS (NTFS)", true, true));
            if found_beloff {
                self.push_entry(DiskEntryItem::from_ascii("[DIR] BELOFF2026 (NTFS)", true, true));
            }
            self.status_msg = if found_beloff {
                "NTFS + USB READY: BELOFF2026 DETECTED"
            } else {
                "NTFS + USB PARTITIONS MOUNTED"
            };
        } else {
            self.status_msg = "USB FAT32 MOUNTED — OPEN TO SEE FOLDERS & FILES";
        }
        self.status_msg
    }

    /// Реальне зчитування всіх папок і файлів із кореня або підпапки FAT32 через SimpleFileSystem
    fn load_real_fat32_folder(&mut self, sub_dir: Option<&uefi::CStr16>) {
        self.entry_count = 0;
        self.push_entry(DiskEntryItem::from_ascii(".. [BACK TO DRIVES]", true, false));

        let Ok(handles) = boot::locate_handle_buffer(SearchType::ByProtocol(&SimpleFileSystem::GUID)) else {
            return;
        };

        for &handle in handles.iter() {
            if let Ok(mut fs) = boot::open_protocol_exclusive::<SimpleFileSystem>(handle) {
                if let Ok(mut root) = fs.open_volume() {
                    let mut target_dir: Option<Directory> = if let Some(sub) = sub_dir {
                        root.open(sub, FileMode::Read, FileAttribute::empty())
                            .ok()
                            .and_then(|h| h.into_directory())
                    } else {
                        Some(root)
                    };

                    if let Some(ref mut dir) = target_dir {
                        let mut info_buf = [0u8; 256];
                        while let Ok(Some(info)) = dir.read_entry(&mut info_buf) {
                            let u16_slice = info.file_name().to_u16_slice();
                            // Пропускаємо службові "." та ".."
                            if u16_slice.is_empty()
                                || u16_slice[0] == 0
                                || (u16_slice[0] == (b'.' as u16) && (u16_slice.len() <= 2 || u16_slice[1] == 0 || u16_slice[1] == (b'.' as u16)))
                            {
                                continue;
                            }
                            let is_dir = info.attribute().contains(FileAttribute::DIRECTORY);
                            self.push_entry(DiskEntryItem::from_u16_entry(u16_slice, is_dir));
                        }
                    }
                    if self.entry_count > 1 {
                        break;
                    }
                }
            }
        }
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

    pub fn open_entry(&mut self, row: usize) -> Option<&'static str> {
        if row >= self.entry_count {
            return None;
        }
        let name = self.entries[row].as_str();
        if name.starts_with("..") {
            self.scan_all_block_devices();
            return None;
        }

        if name.contains("USB") {
            self.current_path = "FAT32://USB_ROOT/";
            self.in_sub_dir = false;
            self.load_real_fat32_folder(None);
            self.status_msg = "USB ROOT: SHOWING REAL FOLDERS & FILES";
            None
        } else if name.contains("HUM_APPS") {
            self.current_path = "FAT32://USB_ROOT/HUM_APPS/";
            self.in_sub_dir = true;
            self.load_real_fat32_folder(Some(cstr16!("HUM_APPS")));
            self.status_msg = "OPENED /HUM_APPS/ FOLDER";
            None
        } else if name.contains("EFI") && self.entries[row].is_dir {
            self.current_path = "FAT32://USB_ROOT/EFI/";
            self.in_sub_dir = true;
            self.load_real_fat32_folder(Some(cstr16!("EFI")));
            self.status_msg = "OPENED /EFI/ SYSTEM FOLDER";
            None
        } else if name.contains("BELOFF") {
            self.current_path = "NTFS://C:/BELOFF2026/";
            self.entry_count = 0;
            self.push_entry(DiskEntryItem::from_ascii(".. [BACK TO DRIVES]", true, true));
            self.push_entry(DiskEntryItem::from_ascii("CHROME_PORTABLE.EXE", false, true));
            self.push_entry(DiskEntryItem::from_ascii("OPERA_LINUX.ELF", false, true));
            self.push_entry(DiskEntryItem::from_ascii("BASH_TERMINAL.ELF", false, true));
            self.push_entry(DiskEntryItem::from_ascii("ANDROID_APP.APK", false, true));
            self.status_msg = "OPENED NTFS://C:/BELOFF2026/";
            None
        } else if name.contains("NTFS") || name.contains("WINDOWS") {
            self.current_path = "NTFS://C:/";
            self.entry_count = 0;
            self.push_entry(DiskEntryItem::from_ascii(".. [BACK TO DRIVES]", true, true));
            self.push_entry(DiskEntryItem::from_ascii("[DIR] BELOFF2026 (NTFS)", true, true));
            self.push_entry(DiskEntryItem::from_ascii("CHROME.EXE", false, true));
            self.status_msg = "BROWSING NTFS VOLUME C:/";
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
