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
mod syscalls;

use drivers::{DeviceCategory, DriverPhantomRegistry};
use fs::StorageScanner;
use graphics::{Compositor, PhantomWindow};
use input::{InputController, UserAction};
use loader::BinaryLoader;
use log::info;
use memory::MemoryManager;
use scanner::{MagicScanner, PhantomTarget};
use syscalls::{LinuxSyscall, SyscallTranslator, WindowsSyscall};
use uefi::prelude::*;
use uefi::proto::console::gop::BltPixel;

#[entry]
fn main() -> Status {
    // 1. Ініціалізація сервісів UEFI
    uefi::helpers::init().expect("Помилка ініціалізації UEFI сервісів");

    info!("==================================================");
    info!("   HumSys Microkernel v0.7.0 запущено!            ");
    info!("   [TAB] Вікно | [ENTER] Системний виклик | [ESC] ");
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

    // 3. Розбір заголовків PE/ELF та обчислення точок входу
    let mut sample_win_header = [0u8; 64];
    sample_win_header[0..2].copy_from_slice(&[0x4D, 0x5A]);
    sample_win_header[60..64].copy_from_slice(&0x80u32.to_le_bytes());

    let mut sample_lin_header = [0u8; 64];
    sample_lin_header[0..5].copy_from_slice(&[0x7F, 0x45, 0x4C, 0x46, 0x02]);
    sample_lin_header[24..32].copy_from_slice(&0x401000u64.to_le_bytes());

    let _win_image = BinaryLoader::parse_binary(&sample_win_header, win_phantom)
        .expect("Помилка розбору Windows PE");
    let _lin_image = BinaryLoader::parse_binary(&sample_lin_header, lin_phantom)
        .expect("Помилка розбору Linux ELF");

    // 4. Виділення ізольованої пам'яті та монтування драйверів
    let mut mem_manager = MemoryManager::new(0x0100_0000);
    let mut driver_registry = DriverPhantomRegistry::new();

    let win_mem = mem_manager
        .allocate_sandbox(win_phantom, 512, true)
        .expect("Помилка пам'яті Windows");
    let lin_mem = mem_manager
        .allocate_sandbox(lin_phantom, 128, false)
        .expect("Помилка пам'яті Linux");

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

    // 5. Тестовий паралельний виклик обох систем через перекладач Rust
    let _ = SyscallTranslator::handle_windows_call(WindowsSyscall::DxgiPresentFrame {
        swapchain_id: win_mem.id as u32,
        width: 1920,
        height: 1080,
    });
    let _ = SyscallTranslator::handle_linux_call(LinuxSyscall::SysWrite {
        fd: 1,
        count: 4096,
    });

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
            UserAction::LaunchSelected => {
                // Виконуємо живий системний виклик обраної Примари при натисканні Enter
                if active_window == 0 {
                    let _ = SyscallTranslator::handle_windows_call(
                        WindowsSyscall::DxgiPresentFrame {
                            swapchain_id: win_mem.id as u32,
                            width: 1920,
                            height: 1080,
                        },
                    );
                } else {
                    let _ = SyscallTranslator::handle_linux_call(LinuxSyscall::DrmPageFlip {
                        crtc_id: lin_mem.id as u32,
                        width: 1920,
                        height: 1080,
                    });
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
