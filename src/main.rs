#![no_std]
#![no_main]

mod scanner;

use log::info;
use scanner::{MagicScanner, PhantomTarget};
use uefi::prelude::*;

#[entry]
fn main() -> Status {
    // 1. Ініціалізація базових сервісів UEFI (консоль, пам'ять, таймери)
    uefi::helpers::init().expect("Помилка ініціалізації UEFI сервісів");

    info!("==========================================");
    info!("   HumSys Microkernel v0.1.0 запущено!    ");
    info!("   Архітектура: Multi-Personality Rust    ");
    info!("==========================================");

    // 2. Тестова перевірка розумного сканера файлів (симуляція запуску програм)
    let fake_windows_exe = [0x4D, 0x5A, 0x90, 0x00]; // Заголовок .exe
    let fake_linux_bin   = [0x7F, 0x45, 0x4C, 0x46]; // Заголовок ELF

    let win_target = MagicScanner::identify(&fake_windows_exe);
    info!(
        "[Loader] Виявлено файл -> Активація: {}",
        MagicScanner::phantom_name(win_target)
    );

    let lin_target = MagicScanner::identify(&fake_linux_bin);
    info!(
        "[Loader] Виявлено файл -> Активація: {}",
        MagicScanner::phantom_name(lin_target)
    );

    if win_target == PhantomTarget::WindowsPE && lin_target == PhantomTarget::LinuxELF {
        info!("[Orchestrator] Примари готові до підключення до Rust IPC шини.");
    }

    // Утримуємо ядро активним
    boot::stall(10_000_000); // Пауза 10 секунд для перегляду логів на екрані
    Status::SUCCESS
}

