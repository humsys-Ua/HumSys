#![no_std]
#![no_main]

mod graphics;
mod ipc;
mod memory;
mod scanner;

use graphics::{Compositor, PhantomWindow};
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
    info!("   HumSys Microkernel v0.3.0 запущено!            ");
    info!("   Графічний композитор + Примари ОС активні      ");
    info!("==================================================");

    // 2. Ініціалізація ізольованої пам'яті (старт з 16 МБ)
    let mut mem_manager = MemoryManager::new(0x0100_0000);

    let win_phantom = MagicScanner::identify(&[0x4D, 0x5A, 0x90, 0x00]);
    let lin_phantom = MagicScanner::identify(&[0x7F, 0x45, 0x4C, 0x46]);

    let win_mem = mem_manager
        .allocate_sandbox(win_phantom, 512, true)
        .expect("Помилка виділення пам'яті для Windows");
    let lin_mem = mem_manager
        .allocate_sandbox(lin_phantom, 128, false)
        .expect("Помилка виділення пам'яті для Linux");

    // 3. Перевірка шини Rust IPC та квотованого Швидкісного тунелю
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

    // 4. Формуємо два вікна різних ОС на спільному робочому столі HumSys
    let desktop_windows = [
        // Вікно Windows Phantom (синя рамка)
        PhantomWindow {
            owner: win_phantom,
            x: 40,
            y: 50,
            width: 340,
            height: 260,
            border_color: BltPixel::new(59, 130, 246),
        },
        // Вікно Linux Phantom (фіолетова рамка)
        PhantomWindow {
            owner: lin_phantom,
            x: 410,
            y: 50,
            width: 340,
            height: 260,
            border_color: BltPixel::new(168, 85, 247),
        },
    ];

    if win_mem.is_active && lin_mem.is_active {
        if let Ok((w, h)) = Compositor::render_desktop(&desktop_windows) {
            info!("[Graphics] Робочий стіл HumSys відмальовано ({}x{})", w, h);
        }
    }

    boot::stall(10_000_000);
    Status::SUCCESS
}

