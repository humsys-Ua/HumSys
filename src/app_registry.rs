#![allow(dead_code)]

use crate::app_icons::AppIconKind;
use crate::desktop_apps::ToolWindowKind;
use uefi::boot::{self, SearchType};
use uefi::cstr16;
use uefi::proto::media::file::{Directory, File, FileAttribute, FileMode};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::Identify;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTargetOs {
    Windows,
    Linux,
    Android,
}

#[derive(Debug, Clone, Copy)]
pub struct InstalledAppEntry {
    pub name: &'static str,
    pub short_label: &'static str,
    pub os: AppTargetOs,
    pub icon: AppIconKind,
    pub window_kind: ToolWindowKind,
    pub is_installed: bool,
    pub source_label: &'static str,
}

pub struct AppPackageManager {
    pub fs_volumes_count: usize,
    pub disk_files_found: usize,
    pub has_hum_apps_dir: bool,
    pub apps: [InstalledAppEntry; 6],
    pub last_action_msg: &'static str,
}

impl AppPackageManager {
    pub const fn new() -> Self {
        Self {
            fs_volumes_count: 0,
            disk_files_found: 0,
            has_hum_apps_dir: false,
            apps: [
                InstalledAppEntry {
                    name: "CHROME.EXE (WIN32)",
                    short_label: "CHROME",
                    os: AppTargetOs::Windows,
                    icon: AppIconKind::ChromeWin,
                    window_kind: ToolWindowKind::AppChrome,
                    is_installed: false,
                    source_label: "READY",
                },
                InstalledAppEntry {
                    name: "DIRECTX 12 + DXVK",
                    short_label: "DX12",
                    os: AppTargetOs::Windows,
                    icon: AppIconKind::DirectX12,
                    window_kind: ToolWindowKind::AppChrome,
                    is_installed: false,
                    source_label: "READY",
                },
                InstalledAppEntry {
                    name: "OPERA.ELF (LINUX)",
                    short_label: "OPERA",
                    os: AppTargetOs::Linux,
                    icon: AppIconKind::OperaLinux,
                    window_kind: ToolWindowKind::AppOpera,
                    is_installed: false,
                    source_label: "READY",
                },
                InstalledAppEntry {
                    name: "LINUX BASH TERMINAL",
                    short_label: "TERM",
                    os: AppTargetOs::Linux,
                    icon: AppIconKind::LinuxTerminal,
                    window_kind: ToolWindowKind::AppTerminal,
                    is_installed: false,
                    source_label: "READY",
                },
                InstalledAppEntry {
                    name: "ANDROID APP LAUNCHER",
                    short_label: "APP",
                    os: AppTargetOs::Android,
                    icon: AppIconKind::AndroidApp,
                    window_kind: ToolWindowKind::AppAndroid,
                    is_installed: false,
                    source_label: "READY",
                },
                InstalledAppEntry {
                    name: "ANDROID ART + OPENGL",
                    short_label: "OPENGL",
                    os: AppTargetOs::Android,
                    icon: AppIconKind::AndroidOpenGL,
                    window_kind: ToolWindowKind::AppAndroid,
                    is_installed: false,
                    source_label: "READY",
                },
            ],
            last_action_msg: "CLICK [INSTALL] TO ADD OR [OPEN] TO LAUNCH APP",
        }
    }

    pub fn install_by_tag(&mut self, tag: &str) -> ToolWindowKind {
        match tag {
            "CHROME" => {
                self.apps[0].is_installed = true;
                self.apps[0].source_label = "INSTALLED";
                self.last_action_msg = "INSTALLED & LAUNCHED CHROME.EXE!";
                ToolWindowKind::AppChrome
            }
            "OPERA" => {
                self.apps[2].is_installed = true;
                self.apps[2].source_label = "INSTALLED";
                self.last_action_msg = "INSTALLED & LAUNCHED OPERA.ELF!";
                ToolWindowKind::AppOpera
            }
            "TERMINAL" => {
                self.apps[3].is_installed = true;
                self.apps[3].source_label = "INSTALLED";
                self.last_action_msg = "INSTALLED & OPENED LINUX BASH TERMINAL!";
                ToolWindowKind::AppTerminal
            }
            _ => {
                self.apps[4].is_installed = true;
                self.apps[4].source_label = "INSTALLED";
                self.last_action_msg = "INSTALLED & LAUNCHED ANDROID APK!";
                ToolWindowKind::AppAndroid
            }
        }
    }

    pub fn scan_real_disks(&mut self) -> &'static str {
        self.fs_volumes_count = 0;
        self.disk_files_found = 0;
        self.has_hum_apps_dir = false;

        let Ok(handles) = boot::locate_handle_buffer(SearchType::ByProtocol(&SimpleFileSystem::GUID)) else {
            self.last_action_msg = "NO FAT32 VOLUMES DETECTED";
            return self.last_action_msg;
        };

        self.fs_volumes_count = handles.len();

        for &handle in handles.iter() {
            if let Ok(mut fs) = boot::open_protocol_exclusive::<SimpleFileSystem>(handle) {
                if let Ok(mut root) = fs.open_volume() {
                    if let Ok(dir_handle) = root.open(cstr16!("HUM_APPS"), FileMode::Read, FileAttribute::empty()) {
                        self.has_hum_apps_dir = true;
                        if let Some(mut dir) = dir_handle.into_directory() {
                            self.scan_directory_files(&mut dir);
                        }
                    }
                    self.probe_known_files(&mut root);
                }
            }
        }

        if self.disk_files_found > 0 {
            self.last_action_msg = "DISK SCAN OK: FOUND REAL APPS ON STORAGE!";
        } else {
            self.last_action_msg = "SCANNED STORAGE — READY TO INSTALL APPS";
        }
        self.last_action_msg
    }

    fn probe_known_files(&mut self, root: &mut Directory) {
        if root.open(cstr16!("chrome.exe"), FileMode::Read, FileAttribute::empty()).is_ok()
            || root.open(cstr16!("HUM_APPS\\chrome.exe"), FileMode::Read, FileAttribute::empty()).is_ok()
        {
            self.apps[0].is_installed = true;
            self.apps[0].source_label = "FROM DISK";
            self.disk_files_found += 1;
        }
        if root.open(cstr16!("opera.elf"), FileMode::Read, FileAttribute::empty()).is_ok()
            || root.open(cstr16!("HUM_APPS\\opera.elf"), FileMode::Read, FileAttribute::empty()).is_ok()
        {
            self.apps[2].is_installed = true;
            self.apps[2].source_label = "FROM DISK";
            self.disk_files_found += 1;
        }
        if root.open(cstr16!("terminal.elf"), FileMode::Read, FileAttribute::empty()).is_ok()
            || root.open(cstr16!("HUM_APPS\\terminal.elf"), FileMode::Read, FileAttribute::empty()).is_ok()
        {
            self.apps[3].is_installed = true;
            self.apps[3].source_label = "FROM DISK";
            self.disk_files_found += 1;
        }
        if root.open(cstr16!("app.apk"), FileMode::Read, FileAttribute::empty()).is_ok()
            || root.open(cstr16!("HUM_APPS\\app.apk"), FileMode::Read, FileAttribute::empty()).is_ok()
        {
            self.apps[4].is_installed = true;
            self.apps[4].source_label = "FROM DISK";
            self.disk_files_found += 1;
        }
    }

    fn scan_directory_files(&mut self, dir: &mut Directory) {
        let mut info_buf = [0u8; 256];
        while let Ok(Some(info)) = dir.read_entry(&mut info_buf) {
            let name = info.file_name().to_u16_slice();
            if name.len() > 2 {
                self.disk_files_found += 1;
            }
        }
    }

    /// Перший клік — встановлює, другий клік [OPEN] — відкриває живе вікно програми!
    pub fn handle_row_click(&mut self, idx: usize) -> Option<ToolWindowKind> {
        if idx >= self.apps.len() {
            return None;
        }
        if !self.apps[idx].is_installed {
            self.apps[idx].is_installed = true;
            self.apps[idx].source_label = "INSTALLED";
            self.last_action_msg = match idx {
                0 => "INSTALLED CHROME.EXE -> CLICK [OPEN] TO RUN",
                1 => "INSTALLED DIRECTX 12 -> CLICK [OPEN] TO RUN",
                2 => "INSTALLED OPERA.ELF -> CLICK [OPEN] TO RUN",
                3 => "INSTALLED LINUX TERMINAL -> CLICK [OPEN] TO RUN",
                4 => "INSTALLED ANDROID APP -> CLICK [OPEN] TO RUN",
                _ => "INSTALLED OPENGL ES -> CLICK [OPEN] TO RUN",
            };
            None
        } else {
            self.last_action_msg = match idx {
                0 => "RUNNING CHROME.EXE IN WINDOWS PE",
                1 => "RUNNING DIRECTX 12 DIAGNOSTICS",
                2 => "RUNNING OPERA.ELF IN LINUX WAYLAND",
                3 => "RUNNING LINUX BASH TERMINAL",
                4 => "RUNNING ANDROID APK IN DEX SANDBOX",
                _ => "RUNNING ANDROID OPENGL ES VIEWPORT",
            };
            Some(self.apps[idx].window_kind)
        }
    }
}
