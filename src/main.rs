#![no_std]
#![no_main]

mod ipc;
mod memory;
mod scanner;

use ipc::{HardwareCommand, IpcMessage, RouteMode, RustOrchestrator};
use log::info;
use memory::MemoryManager;
use scanner::{MagicScanner, PhantomTarget};
use uefi::prelude::*;

#[entry]
fn main() -> Status {
    // 1. Ініціалізація сервісів UEFI
    uefi::helpers::init().expect("Помилка ініціалізації UEFI сервісів");

    info!("==================================================");
    info!("   HumSys Microkernel v0.2.0 запущено!            ");
    info!("   Модулі: Scanner + Rust IPC + Memory Isolation  ");
    info!("==================================================");

    // 2. Ініціалізація менеджера пам'яті (старт з адреси 0x0100_0000 = 16 МБ)
    let mut mem_manager = MemoryManager::new(0x0100_0000);

    // 3. Сканування файлів та запуск Примар
    let win_phantom = MagicScanner::identify(&[0x4D, 0x5A, 0x90, 0x00]);
    let lin_phantom = MagicScanner::identify(&[0x7F, 0x45, 0x4C, 0x46]);

    // Виділяємо 512 МБ із прямим доступом (DMA) для гри Windows та 128 МБ для програми Linux
    let win_mem = mem_manager
        .allocate_sandbox(win_phantom, 512, true)
        .expect("Не вдалося виділити пам'ять для Windows Phantom");
    let lin_mem = mem_manager
        .allocate_sandbox(lin_phantom, 128, false)
        .expect("Не вдалося виділити пам'ять для Linux Phantom");

    info!(
        "[Memory] Windows Sandbox #{}: 512 MB (Адреса: {:#X}, DMA: {})",
        win_mem.id, win_mem.base_addr, win_mem.is_dma_allowed
    );
    info!(
        "[Memory] Linux Sandbox   #{}: 128 MB (Адреса: {:#X}, DMA: {})",
        lin_mem.id, lin_mem.base_addr, lin_mem.is_dma_allowed
    );
    info!("[Memory] Загалом ізольовано: {} MB RAM", mem_manager.allocated_mb());

    // 4. Тест безпеки: перевіряємо, чи може Linux-примара залізти в пам'ять Windows
    let intrusion_attempt = mem_manager.verify_access(lin_mem.id, win_mem.base_addr + 64);
    if !intrusion_attempt {
        info!("[Security] Заблоковано спробу доступу Linux Phantom до пам'яті Windows!");
    }

    // 5. Робота через шину Rust IPC та Швидкісний тунель
    let game_msg = IpcMessage {
        source_phantom: win_phantom,
        route: RouteMode::TurboTunnel { gpu_quota_percent: 80 },
        command: HardwareCommand::GpuRenderFrame {
            buffer_id: win_mem.id as u32,
            width: 1920,
            height: 1080,
        },
    };

    info!("[IPC -> GPU] {}", RustOrchestrator::dispatch(game_msg));

    boot::stall(10_000_000);
    Status::SUCCESS
}
