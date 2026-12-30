#![no_std]
#![no_main]

mod drivers;
mod fs;
mod graphics;
mod input;
mod ipc;
mod memory;
mod scanner;

use drivers::{DeviceCategory, DriverPhantomRegistry};
use fs::StorageScanner;
use graphics::{Compositor, PhantomWindow};
use input::{InputController, UserAction};
use ipc::{HardwareCommand, IpcMessage, RouteMode, RustOrchestrator};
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
    info!("   HumSys Microkernel v0.5.0 запущено!            ");
    info!("   Файлова система UEFI + Клавіатура активні      ");
    info!("==================================================");

    // 2. Перевіряємо реальні файли на завантажувальному диску (флешці/SSD)
    let disk_win = StorageScanner::probe_file_on_disk(cstr16!("game.exe"));
    let disk_lin = StorageScanner::probe_file_on_disk(cstr16!("app.elf"));

    // Якщо файли знайдено на диску — беремо їхні реальні сигнатури, інакше — вбудовані профілі
    let win_phantom = if disk_win != PhantomTarget::Unknown {
        info!("[Storage] На диску знайдено реальний Windows файл: game.exe");
        disk_win
    } else {
        MagicScanner::identify(&[0x4D, 0x5A, 0x90, 0x00])
    };

    let lin_phantom = if disk_lin != PhantomTarget::Unknown {
        info!("[Storage] На диску знайдено реальний Linux файл: app.elf");
        disk_lin
    } else {
        MagicScanner::identify(&[0x7F, 0x45, 0x4C, 0x46])
    };

    // 3. Ініціалізація ізольованої пам'яті та реєстру примар драйверів
    let mut mem_manager = MemoryManager::new(0x0100_0000);
    let mut driver_registry = DriverPhantomRegistry::new();

    let win_mem = mem_manager
        .allocate_sandbox(win_phantom, 512, true)
        .expect("Помилка виділення пам'яті для Windows");
    let lin_mem = mem_manager
        .allocate_sandbox(lin_phantom, 128, false)
        .expect("Помилка виділення пам'яті для Linux");

    // 4. Монтування драйверів у герметичні Примари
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

    // 5. Активація Швидкісного тунелю через Rust IPC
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
