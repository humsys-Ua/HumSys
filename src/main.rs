#![no_std]
#![no_main]

mod drivers;
mod fs;
mod graphics;
mod input;
mod ipc;
mod loader;
mod memory;
mod scanner;

use drivers::{DeviceCategory, DriverPhantomRegistry};
use fs::StorageScanner;
use graphics::{Compositor, PhantomWindow};
use input::{InputController, UserAction};
use ipc::{HardwareCommand, IpcMessage, RouteMode, RustOrchestrator};
use loader::BinaryLoader;
use log::info;
use memory::MemoryManager;
use scanner::{MagicScanner, PhantomTarget};
use uefi::prelude::*;
use uefi::proto::console::gop::BltPixel;

#[entry]
fn main() -> Status {
    // 1. Ініціалізація сервісів UEFI
    uefi::helpers::init().expect("Помилка ініціалізації UEFI сервісів");

    info!("==================================================");
    info!("   HumSys Microkernel v0.6.0 запущено!            ");
    info!("   PE/ELF Binary Loader + Примари ОС активні      ");
    info!("==================================================");

    // 2. Перевіряємо реальні файли на диску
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

    // 3. Тестові 64-байтні заголовки для обчислення точок входу (Entry Points)
    let mut sample_win_header = [0u8; 64];
    sample_win_header[0..2].copy_from_slice(&[0x4D, 0x5A]); // MZ
    sample_win_header[60..64].copy_from_slice(&0x80u32.to_le_bytes()); // PE offset

    let mut sample_lin_header = [0u8; 64];
    sample_lin_header[0..5].copy_from_slice(&[0x7F, 0x45, 0x4C, 0x46, 0x02]); // ELF 64-bit
    sample_lin_header[24..32].copy_from_slice(&0x401000u64.to_le_bytes()); // Entry point

    let win_image = BinaryLoader::parse_binary(&sample_win_header, win_phantom)
        .expect("Помилка розбору Windows PE");
    let lin_image = BinaryLoader::parse_binary(&sample_lin_header, lin_phantom)
        .expect("Помилка розбору Linux ELF");

    // 4. Виділення ізольованої пам'яті та обчислення реальних адрес запуску
    let mut mem_manager = MemoryManager::new(0x0100_0000);
    let mut driver_registry = DriverPhantomRegistry::new();

    let win_mem = mem_manager
        .allocate_sandbox(win_phantom, 512, true)
        .expect("Помилка пам'яті Windows");
    let lin_mem = mem_manager
        .allocate_sandbox(lin_phantom, 128, false)
        .expect("Помилка пам'яті Linux");

    info!(
        "[Loader] Windows PE готова -> Старт у пісочниці за адресою: {:#X}",
        win_mem.base_addr + win_image.entry_point_offset
    );
    info!(
        "[Loader] Linux ELF  готова -> Старт у пісочниці за адресою: {:#X}",
        lin_mem.base_addr + lin_image.entry_point_offset
    );

    // 5. Монтування драйверів та налаштування шини IPC
    let _ = driver_registry.mount_driver(
        "nvlddmkm.sys (Windows GPU)",
        win_phantom,
        DeviceCategory::GpuGraphics,
        win_mem.id,
    );
    let _ = driver_registry.mount_driver(
        "iwlwifi.ko (Linux Wi-Fi)",
        lin_phantom,
        DeviceCategory::NetworkWifi,
        lin_mem.id,
    );

    let game_msg = IpcMessage {
        source_phantom: win_phantom,
        route: RouteMode::TurboTunnel { gpu_quota_percent: 80 },
        command: HardwareCommand::GpuRenderFrame {
            buffer_id: win_mem.id as u32,
            width: 1920,
            height: 1080,
        },
    };
    let _ = RustOrchestrator::dispatch(game_msg);

    // 6. Головний інтерактивний цикл ядра (Event Loop)
    let mut active_window: usize = 0;
    let mut needs_redraw = true;

    loop {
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
                    x: 40,
                    y: 50,
                    width: 340,
                    height: 260,
                    border_color: win_border,
                },
                PhantomWindow {
                    owner: lin_phantom,
                    x: 410,
                    y: 50,
                    width: 340,
                    height: 260,
                    border_color: lin_border,
                },
            ];

            let _ = Compositor::render_desktop(&desktop_windows);
            needs_redraw = false;
        }

        match InputController::poll_key() {
            UserAction::SwitchWindow => {
                active_window = if active_window == 0 { 1 } else { 0 };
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
