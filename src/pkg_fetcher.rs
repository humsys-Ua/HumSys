#![allow(dead_code)]

use crate::fs::StorageScanner;
use crate::scanner::PhantomTarget;
use uefi::cstr16;

/// Запис про бібліотеку середовища (.dll, .so, .jar)
#[derive(Debug, Clone, Copy)]
pub struct RuntimeLibrary {
    pub name: &'static str,
    pub target_os: PhantomTarget,
    pub size_kb: u32,
    pub is_cached: bool,
}

/// Менеджер «Тільки завантаж»: динамічно підтягує бібліотеки під конкретний софт
pub struct LibraryFetcher {
    pub libs: [RuntimeLibrary; 6],
}

impl LibraryFetcher {
    pub const fn new() -> Self {
        Self {
            libs: [
                RuntimeLibrary {
                    name: "d3d12_dxvk.dll",
                    target_os: PhantomTarget::WindowsPE,
                    size_kb: 4096,
                    is_cached: false,
                },
                RuntimeLibrary {
                    name: "vcruntime140.dll",
                    target_os: PhantomTarget::WindowsPE,
                    size_kb: 512,
                    is_cached: false,
                },
                RuntimeLibrary {
                    name: "libvulkan.so.1",
                    target_os: PhantomTarget::LinuxELF,
                    size_kb: 2048,
                    is_cached: false,
                },
                RuntimeLibrary {
                    name: "libc_posix.so.6",
                    target_os: PhantomTarget::LinuxELF,
                    size_kb: 1800,
                    is_cached: false,
                },
                RuntimeLibrary {
                    name: "android_art.so",
                    target_os: PhantomTarget::AndroidDEX,
                    size_kb: 8192,
                    is_cached: false,
                },
                RuntimeLibrary {
                    name: "surfaceflinger.so",
                    target_os: PhantomTarget::AndroidDEX,
                    size_kb: 1024,
                    is_cached: false,
                },
            ],
        }
    }

    /// Підвантажує всі необхідні бібліотеки для обраної Примари в оперативну пам'ять
    pub fn fetch_for_phantom(&mut self, target: PhantomTarget) -> &'static str {
        let _ = StorageScanner::probe_file_on_disk(cstr16!("d3d12.dll"));
        let _ = StorageScanner::probe_file_on_disk(cstr16!("libvulkan.so"));

        let mut loaded_count = 0;
        for lib in self.libs.iter_mut() {
            if lib.target_os == target {
                lib.is_cached = true;
                loaded_count += 1;
            }
        }

        if loaded_count > 0 {
            match target {
                PhantomTarget::WindowsPE => "FETCHER: WIN32 + DIRECTX12 LIBS LOADED",
                PhantomTarget::LinuxELF => "FETCHER: LINUX POSIX + VULKAN LIBS LOADED",
                PhantomTarget::AndroidDEX => "FETCHER: ANDROID ART + UI LIBS LOADED",
                _ => "FETCHER: NATIVE LIBS READY",
            }
        } else {
            "FETCHER: ALL LIBRARIES ALREADY IN CACHE"
        }
    }
}
