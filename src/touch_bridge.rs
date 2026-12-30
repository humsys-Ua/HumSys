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
mod touch_bridge;

use drivers::{DeviceCategory, DriverPhantomRegistry};
use fs::StorageScanner;
use graphics::{Compositor, PhantomWindow};
use input::{InputController, UserAction};
use loader::BinaryLoader;
use memory::MemoryManager;
use scanner::{MagicScanner, PhantomTarget};
use scheduler::{TaskPriority, TaskScheduler};
use syscalls::{AndroidSyscall, LinuxSyscall, SyscallTranslator, WindowsSyscall};
use touch_bridge::{AndroidTouchEvent, MouseToTouchBridge};
use uefi::prelude::*;
use uefi::proto::console::gop::BltPixel;

#[entry]
fn main() -> Status {
    uefi::helpers::init().expect("Помилка ініціалізації UEFI сервісів");

    // 1. Сканування файлів на диску або активація вбудованих профілів (Win + Linux + Android)
    let disk_win = StorageScanner::probe_file_on_disk(cstr16!("game.exe"));
    let disk_lin = StorageScanner::probe_file_on_disk(cstr16!("app.elf"));
    let disk_and = StorageScanner::probe_file_on_disk(cstr16!("app.dex"));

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

    let and_phantom = if disk_and != PhantomTarget::Unknown {
        disk_and
    } else {
        MagicScanner::identify(&[0x64, 0x65, 0x78, 0x0A])
    };

    // 2. Розбір заголовків усіх трьох платформ
    let mut sample_win_header = [0u8; 64];
    sample_win_header[0..2].copy_from_slice(&[0x4D, 0x5A]);
    sample_win_header[60..64].copy_from_slice(&0x80u32.to_le_bytes());

    let mut sample_lin_header = [0u8; 64];
    sample_lin_header[0..5].copy_from_slice(&[0x7F, 0x45, 0x4C, 0x46, 0x02]);
    sample_lin_header[24..32].copy_from_slice(&0x401000u64.to_le_bytes());

    let sample_and_header = [0x64u8; 64];

    let _ = BinaryLoader::parse_binary(&sample_win_header, win_phantom);
    let _ = BinaryLoader::parse_binary(&sample_lin_header, lin_phantom);
    let _ = BinaryLoader::parse_binary(&sample_and_header, and_phantom);

    // 3. Виділення ізольованої пам'яті та монтування драйверів
    let mut mem_manager = MemoryManager::new(0x0100_0000);
    let mut driver_registry = DriverPhantomRegistry::new();

    let win_mem = mem_manager.allocate_sandbox(win_phantom, 512, true).unwrap();
    let lin_mem = mem_manager.allocate_sandbox(lin_phantom, 128, false).unwrap();
    let and_mem = mem_manager.allocate_sandbox(and_phantom, 256, false).unwrap();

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
    let _ = driver_registry.mount_driver(
        "android.hardware.input",
        and_phantom,
        DeviceCategory::AudioInput,
        and_mem.id,
    );

    // 4. Реєстрація всіх трьох Примар у планувальнику CPU
    let mut cpu_scheduler = TaskScheduler::new();
    let _ = cpu_scheduler.spawn_task(PhantomTarget::NativeRust, TaskPriority::SystemCore);
    let _ = cpu_scheduler.spawn_task(win_phantom, TaskPriority::GamingTurbo);
    let _ = cpu_scheduler.spawn_task(lin_phantom, TaskPriority::StandardApp);
    let _ = cpu_scheduler.spawn_task(and_phantom, TaskPriority::StandardApp);

    // 5. Ініціалізація мосту Миша -> Тачскрін Android та координат вікон
    let mut touch_bridge = MouseToTouchBridge::new(560, 150);
    let mut active_window: usize = 0;
    let mut needs_redraw = true;
    let mut status_text = "V1.0 READY - [TAB] SWITCH  [LMB IN ANDROID] TOUCH/SWIPE";

    let android_win_rect = (520usize, 55usize, 240usize, 260usize);

    loop {
        let _ = cpu_scheduler.schedule_tick();

        if let Some(touch_event) = touch_bridge.poll_touch(800, 600) {
            needs_redraw = true;
            match touch_event {
                AndroidTouchEvent::TouchDown { x, y } => {
                    if let Some((lx, ly)) = MouseToTouchBridge::map_to_window(
                        x,
                        y,
                        android_win_rect.0,
                        android_win_rect.1,
                        android_win_rect.2,
                        android_win_rect.3,
                    ) {
                        active_window = 2;
                        let _ = SyscallTranslator::handle_android_call(
                            AndroidSyscall::InjectTouchDown {
                                local_x: lx,
                                local_y: ly,
                            },
                        );
                        status_text = "ANDROID TOUCH: FINGER DOWN (LMB CLICK)";
                    }
                }
                AndroidTouchEvent::TouchMove { x, y } => {
                    if let Some((lx, ly)) = MouseToTouchBridge::map_to_window(
                        x,
                        y,
                        android_win_rect.0,
                        android_win_rect.1,
                        android_win_rect.2,
                        android_win_rect.3,
                    ) {
                        let _ = SyscallTranslator::handle_android_call(
                            AndroidSyscall::InjectTouchSwipe {
                                local_x: lx,
                                local_y: ly,
                            },
                        );
                        status_text = "ANDROID TOUCH: FINGER SWIPE (LMB DRAG)";
                    }
                }
                AndroidTouchEvent::TouchUp { x, y } => {
                    if let Some((lx, ly)) = MouseToTouchBridge::map_to_window(
                        x,
                        y,
                        android_win_rect.0,
                        android_win_rect.1,
                        android_win_rect.2,
                        android_win_rect.3,
                    ) {
                        let _ = SyscallTranslator::handle_android_call(
                            AndroidSyscall::InjectTouchUp {
                                local_x: lx,
                                local_y: ly,
                            },
                        );
                        status_text = "ANDROID TOUCH: FINGER RELEASED";
                    }
                }
                AndroidTouchEvent::Hover { .. } => {}
            }
        }

        if needs_redraw {
            let orange = BltPixel::new(249, 115, 22);
            let win_border = if active_window == 0 {
                orange
            } else {
                BltPixel::new(59, 130, 246)
            };
            let lin_border = if active_window == 1 {
                orange
            } else {
                BltPixel::new(168, 85, 247)
            };
            let and_border = if active_window == 2 {
                orange
            } else {
                BltPixel::new(34, 197, 94)
            };

            let desktop_windows = [
                PhantomWindow {
                    owner: win_phantom,
                    title: "WINDOWS PE",
                    x: 20,
                    y: 55,
                    width: 240,
                    height: 260,
                    border_color: win_border,
                },
                PhantomWindow {
                    owner: lin_phantom,
                    title: "LINUX ELF",
                    x: 270,
                    y: 55,
                    width: 240,
                    height: 260,
                    border_color: lin_border,
                },
                PhantomWindow {
                    owner: and_phantom,
                    title: "ANDROID DEX",
                    x: android_win_rect.0,
                    y: android_win_rect.1,
                    width: android_win_rect.2,
                    height: android_win_rect.3,
                    border_color: and_border,
                },
            ];

            let _ = Compositor::render_desktop(
                &desktop_windows,
                status_text,
                (touch_bridge.cursor_x as usize, touch_bridge.cursor_y as usize),
            );
            needs_redraw = false;
        }

                match InputController::poll_key() {
            UserAction::SwitchWindow => {
                active_window = (active_window + 1) % 3;
                status_text = match active_window {
                    0 => "FOCUS: WINDOWS PE (512MB RAM)",
                    1 => "FOCUS: LINUX ELF (128MB RAM)",
                    _ => "FOCUS: ANDROID DEX (256MB RAM - TOUCH ACTIVE)",
                };
                needs_redraw = true;
            }
            UserAction::LaunchSelected => {
                match active_window {
                    0 => {
                        let _ = SyscallTranslator::handle_windows_call(
                            WindowsSyscall::DxgiPresentFrame {
                                swapchain_id: win_mem.id as u32,
                                width: 1920,
                                height: 1080,
                            },
                        );
                        status_text = "EXEC: WIN32 DXGI -> TURBO TUNNEL OK";
                    }
                    1 => {
                        let _ = SyscallTranslator::handle_linux_call(LinuxSyscall::DrmPageFlip {
                            crtc_id: lin_mem.id as u32,
                            width: 1920,
                            height: 1080,
                        });
                        status_text = "EXEC: POSIX DRM -> SAFE RUST BUS OK";
                    }
                    _ => {
                        let _ = SyscallTranslator::handle_android_call(
                            AndroidSyscall::InjectTouchDown {
                                local_x: 120,
                                local_y: 130,
                            },
                        );
                        status_text = "EXEC: ANDROID TAP (120, 130) INJECTED";
                    }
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
