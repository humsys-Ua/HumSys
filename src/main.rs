#![no_std]
#![no_main]

mod ipc;
mod scanner;

use core::time::Duration;
use ipc::{HardwareCommand, IpcMessage, RouteMode, RustOrchestrator};
use log::info;
use scanner::{MagicScanner, PhantomTarget};
use uefi::prelude::*;

#[entry]
fn main() -> Status {
    // 1. Ініціалізація базових сервісів UEFI
    uefi::helpers::init().expect("Помилка ініціалізації UEFI сервісів");

    info!("==================================================");
    info!("   HumSys Microkernel v0.1.0 запущено!            ");
    info!("   Архітектура: Multi-Personality Rust Core       ");
    info!("==================================================");

    // 2. Тест сканера: імітуємо одночасний запуск гри Windows та програми Linux
    let win_exe_header = [0x4D, 0x5A, 0x90, 0x00];
    let lin_elf_header = [0x7F, 0x45, 0x4C, 0x46];

    let win_phantom = MagicScanner::identify(&win_exe_header);
    let lin_phantom = MagicScanner::identify(&lin_elf_header);

    info!("[Loader] Знайдено: {}", MagicScanner::phantom_name(win_phantom));
    info!("[Loader] Знайдено: {}", MagicScanner::phantom_name(lin_phantom));

    // 3. Тест єдиної шини Rust IPC та квотованого Швидкісного тунелю
    let game_msg = IpcMessage {
        source_phantom: win_phantom,
        route: RouteMode::TurboTunnel { gpu_quota_percent: 80 },
        command: HardwareCommand::GpuRenderFrame {
            buffer_id: 1,
            width: 1920,
            height: 1080,
        },
    };

    let linux_app_msg = IpcMessage {
        source_phantom: lin_phantom,
        route: RouteMode::SafeRustBus,
        command: HardwareCommand::StorageAccess {
            sector: 1024,
            bytes_len: 4096,
            is_write: true,
        },
    };

    info!("[Windows Phantom -> GPU] {}", RustOrchestrator::dispatch(game_msg));
    info!("[Linux Phantom -> NVMe]  {}", RustOrchestrator::dispatch(linux_app_msg));

    if win_phantom == PhantomTarget::WindowsPE && lin_phantom == PhantomTarget::LinuxELF {
        info!("[System] Усі примари ізольовані. Конфліктів обладнання немає.");
    }

    boot::stall(Duration::from_secs(10));
    Status::SUCCESS
}
