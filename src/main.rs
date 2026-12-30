#![no_std]
#![no_main]

mod drivers;
mod graphics;
mod ipc;
mod memory;
mod scanner;

use drivers::{DeviceCategory, DriverPhantomRegistry};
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
    info!("   HumSys Microkernel v0.4.0 запущено!            ");
    info!("   Driver Phantoms + Self-Healing Core активні    ");
    info!("==================================================");

    // 2. Ініціалізація пам'яті та реєстру примар драйверів
    let mut mem_manager = MemoryManager::new(0x0100_0000);
    let mut driver_registry = DriverPhantomRegistry::new();

    let win_phantom = MagicScanner::identify(&[0x4D, 0x5A, 0x90, 0x00]);
    let lin_phantom = MagicScanner::identify(&[0x7F, 0x45, 0x4C, 0x46]);

    let win_mem = mem_manager
        .allocate_sandbox(win_phantom, 512, true)
        .expect("Помилка виділення пам'яті для Windows");
    let lin_mem = mem_manager
        .allocate_sandbox(lin_phantom, 128, false)
        .expect("Помилка виділення пам'яті для Linux");

    // 3. Монтування драйверів різних ОС у герметичні Примари
    let gpu_slot = driver_registry
        .mount_driver("nvlddmkm.sys (Windows GPU)", win_phantom, DeviceCategory::GpuGraphics, win_mem.id)
        .expect("Помилка монтування GPU драйвера");

    let _wifi_slot = driver_registry
        .mount_driver("iwlwifi.ko (Linux Wi-Fi)", lin_phantom, DeviceCategory::NetworkWifi, lin_mem.id)
        .expect("Помилка монтування Wi-Fi драйвера");

    info!("[Drivers] Змонтовано примари драйверів Windows GPU та Linux Wi-Fi.");

    // 4. Перевірка механізму самолікування (імітація збою драйвера відеокарти)
    let recovery_status = driver_registry.recover_driver(gpu_slot);
    info!("[Self-Heal] {}", recovery_status);

    // 5. Запуск Швидкісного тунелю через шину Rust IPC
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

    // 6. Відмальовування робочого столу HumSys
    let desktop_windows = [
        PhantomWindow {
            owner: win_phantom,
            x: 40,
            y: 50,
            width: 340,
            height: 260,
            border_color: BltPixel::new(59, 130, 246),
        },
        PhantomWindow {
            owner: lin_phantom,
            x: 410,
            y: 50,
            width: 340,
            height: 260,
            border_color: BltPixel::new(168, 85, 247),
        },
    ];

    if let Ok((w, h)) = Compositor::render_desktop(&desktop_windows) {
        info!("[Graphics] Робочий стіл HumSys активний ({}x{})", w, h);
    }

    boot::stall(10_000_000);
    Status::SUCCESS
}
