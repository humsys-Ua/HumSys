#![no_std]
#![no_main]

mod drivers;
mod font;
mod fs;
mod graphics;
mod input;
mod ipc;
mod loader;
mod memory;
mod scanner;
mod scheduler;
mod syscalls;

use drivers::{DeviceCategory, DriverPhantomRegistry};
use fs::StorageScanner;
use graphics::{Compositor, PhantomWindow};
use input::{InputController, UserAction};
use loader::BinaryLoader;
use memory::MemoryManager;
use scanner::{MagicScanner, PhantomTarget};
use scheduler::{TaskPriority, TaskScheduler};
use syscalls::{LinuxSyscall, SyscallTranslator, WindowsSyscall};
use uefi::prelude::*;
use uefi::proto::console::gop::BltPixel;

#[entry]
fn main() -> Status {
    uefi::helpers::init().expect("Помилка ініціалізації UEFI сервісів");

    // 1. Сканування реальних файлів на диску або використання вбудованих сигнатур
    let disk_win = StorageScanner::probe_file_on_disk(cstr16!("game.exe"));
    let disk_lin = StorageScanner::probe_file_on_disk(cstr16!("app.elf"));

    let win_phantom = if disk_win != PhantomTarget::Unknown {
        disk_win
    } else {
        MagicScanner::identify(&[0x4D, 0x5A, 0x90, 0x00])
    };

    let lin_phantom = if disk_lin != PhantomTarget::Unknown {
        disk_lin
    } else {
        MagicScanner::identify(&[0x7F, 0x45, 0x4C, 0x46])
    };

    // 2. Розбір заголовків PE/ELF
    let mut sample_win_header = [0u8; 64];
    sample_win_header[0..2].copy_from_slice(&[0x4D, 0x5A]);
    sample_win_header[60..64].copy_from_slice(&0x80u32.to_le_bytes());

    let mut sample_lin_header = [0u8; 64];
    sample_lin_header[0..5].copy_from_slice(&[0x7F, 0x45, 0x4C, 0x46, 0x02]);
    sample_lin_header[24..32].copy_from_slice(&0x401000u64.to_le_bytes());

    let _ = BinaryLoader::parse_binary(&sample_win_header, win_phantom);
    let _ = BinaryLoader::parse_binary(&sample_lin_header, lin_phantom);

    // 3. Виділення ізольованої пам'яті та монтування драйверів
    let mut mem_manager = MemoryManager::new(0x0100_0000);
    let mut driver_registry = DriverPhantomRegistry::new();

    let win_mem = mem_manager.allocate_sandbox(win_phantom, 512, true).unwrap();
    let lin_mem = mem_manager.allocate_sandbox(lin_phantom, 128, false).unwrap();

    let _ = driver_registry.mount_driver(
        "nvlddmkm.sys",
        win_phantom,
        DeviceCategory::GpuGraphics,
        win_mem.id,
    );
    let _ = driver_registry.mount_driver(
        "iwlwifi.ko",
        lin_phantom,
        DeviceCategory::NetworkWifi,
        lin_mem.id,
    );

    // 4. Ініціалізація планувальника процесора CPU (v0.9.0)
    let mut cpu_scheduler = TaskScheduler::new();
    let _ = cpu_scheduler.spawn_task(PhantomTarget::NativeRust, TaskPriority::SystemCore);
    let _ = cpu_scheduler.spawn_task(win_phantom, TaskPriority::GamingTurbo);
    let _ = cpu_scheduler.spawn_task(lin_phantom, TaskPriority::StandardApp);

    // 5. Головний інтерактивний цикл ядра (Event Loop)
    let mut active_window: usize = 0;
    let mut needs_redraw = true;
    let mut status_text = "V0.9 CPU SCHEDULER READY - [TAB] WINDOW [ENTER] RUN";

    loop {
        // Планувальник CPU виділяє квант часу наступній Примарі в черзі
        let _active_task = cpu_scheduler.schedule_tick();

        if needs_redraw {
            let win_border = if active_window == 0 {
                BltPixel::new(249, 115, 22)
            } else {
                BltPixel::new(59, 130, 246)
            };

            let lin_border = if active_window == 1 {
                BltPixel::new(249, 115, 22)
            } else {
                BltPixel::new(168, 85, 247)
            };

            let desktop_windows = [
                PhantomWindow {
                    owner: win_phantom,
                    title: "WINDOWS PE",
                    x: 40,
                    y: 55,
                    width: 340,
                    height: 260,
                    border_color: win_border,
                },
                PhantomWindow {
                    owner: lin_phantom,
                    title: "LINUX ELF",
                    x: 410,
                    y: 55,
                    width: 340,
                    height: 260,
                    border_color: lin_border,
                },
            ];

            let _ = Compositor::render_desktop(&desktop_windows, status_text);
            needs_redraw = false;
        }

        match InputController::poll_key() {
            UserAction::SwitchWindow => {
                active_window = if active_window == 0 { 1 } else { 0 };
                status_text = if active_window == 0 {
                    "CPU FOCUS: WINDOWS (16MS TURBO SLICE)"
                } else {
                    "CPU FOCUS: LINUX (8MS STANDARD SLICE)"
                };
                needs_redraw = true;
            }
            UserAction::LaunchSelected => {
                if active_window == 0 {
                    let _ = SyscallTranslator::handle_windows_call(
                        WindowsSyscall::DxgiPresentFrame {
                            swapchain_id: win_mem.id as u32,
                            width: 1920,
                            height: 1080,
                        },
                    );
                    status_text = "EXEC: WIN32 DXGI FRAME -> TURBO TUNNEL OK";
                } else {
                    let _ = SyscallTranslator::handle_linux_call(LinuxSyscall::DrmPageFlip {
                        crtc_id: lin_mem.id as u32,
                        width: 1920,
                        height: 1080,
                    });
                    status_text = "EXEC: POSIX DRM FLIP -> SAFE RUST BUS OK";
                }
                needs_redraw = true;
            }
            UserAction::ExitSystem => {
                break;
            }
            _ => {}
        }

        boot::stall(20_000);
    }

    Status::SUCCESS
}
