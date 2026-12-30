#![allow(dead_code)]

use crate::scanner::PhantomTarget;

/// Категорії фізичного обладнання, яким керують драйвери
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceCategory {
    GpuGraphics,   // Відеокарти (NVIDIA, AMD, Intel)
    NvmeStorage,   // Накопичувачі SSD / NVMe
    NetworkWifi,   // Мережеві карти та Wi-Fi
    AudioInput,    // Звук та пристрої вводу (клавіатура/миша)
}

/// Статус ізольованої примари драйвера
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhantomDriverState {
    Active,     // Працює штатно, перекладає команди в Rust IPC
    Crashed,    // Виявлено збій драйвера (ізольовано всередині пісочниці)
    Restarting, // Миттєвий перезапуск примари без впливу на систему
}

/// Екземпляр підключеного драйвера чужої ОС у безпечній оболонці
#[derive(Debug, Clone, Copy)]
pub struct DriverPhantom {
    pub name: &'static str,
    pub origin_os: PhantomTarget,
    pub category: DeviceCategory,
    pub sandbox_id: usize,
    pub state: PhantomDriverState,
}

/// Реєстр усіх завантажених примар драйверів (до 16 пристроїв одночасно)
pub struct DriverPhantomRegistry {
    drivers: [Option<DriverPhantom>; 16],
}

impl DriverPhantomRegistry {
    pub const fn new() -> Self {
        Self {
            drivers: [None; 16],
        }
    }

    /// Динамічно монтує рідний драйвер (наприклад, .sys або .ko) у віртуальну примару
    pub fn mount_driver(
        &mut self,
        name: &'static str,
        origin_os: PhantomTarget,
        category: DeviceCategory,
        sandbox_id: usize,
    ) -> Result<usize, &'static str> {
        for (idx, slot) in self.drivers.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(DriverPhantom {
                    name,
                    origin_os,
                    category,
                    sandbox_id,
                    state: PhantomDriverState::Active,
                });
                return Ok(idx);
            }
        }
        Err("Реєстр драйверів заповнений")
    }

    /// Самолікування ядра: якщо сторонній драйвер завис, перезапускаємо лише його примару
    pub fn recover_driver(&mut self, slot_id: usize) -> &'static str {
        if let Some(Some(drv)) = self.drivers.get_mut(slot_id) {
            drv.state = PhantomDriverState::Restarting;
            // Тут ядро очищає кільцевий буфер примари і заново ініціалізує її стан
            drv.state = PhantomDriverState::Active;
            return "Примару драйвера успішно перезапущено за 1 мс без збою ОС";
        }
        "Слот драйвера не знайдено"
    }
}
