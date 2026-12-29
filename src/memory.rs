#![allow(dead_code)]

use crate::scanner::PhantomTarget;

/// Максимальна кількість одночасно активних ізольованих сегментів пам'яті
const MAX_SANDBOX_REGIONS: usize = 16;

/// Опис одного герметичного сегмента пам'яті для конкретної Примари
#[derive(Debug, Clone, Copy)]
pub struct MemorySandbox {
    pub id: usize,
    pub owner: PhantomTarget,
    pub base_addr: u64,
    pub size_bytes: u64,
    pub is_dma_allowed: bool, // Дозвіл на прямий доступ до обладнання (для Швидкісного тунелю)
    pub is_active: bool,
}

/// Менеджер пам'яті мікроядра HumSys
pub struct MemoryManager {
    regions: [Option<MemorySandbox>; MAX_SANDBOX_REGIONS],
    next_free_addr: u64,
    total_allocated: u64,
}

impl MemoryManager {
    /// Ініціалізує менеджер пам'яті, починаючи з безпечної базової адреси (наприклад, 16 МБ)
    pub const fn new(start_addr: u64) -> Self {
        Self {
            regions: [None; MAX_SANDBOX_REGIONS],
            next_free_addr: start_addr,
            total_allocated: 0,
        }
    }

    /// Виділяє нову ізольовану пісочницю пам'яті для Примари
    pub fn allocate_sandbox(
        &mut self,
        owner: PhantomTarget,
        size_mb: u64,
        allow_dma: bool,
    ) -> Result<MemorySandbox, &'static str> {
        let size_bytes = size_mb * 1024 * 1024;

        for (index, slot) in self.regions.iter_mut().enumerate() {
            if slot.is_none() {
                let sandbox = MemorySandbox {
                    id: index,
                    owner,
                    base_addr: self.next_free_addr,
                    size_bytes,
                    is_dma_allowed: allow_dma,
                    is_active: true,
                };

                *slot = Some(sandbox);
                self.next_free_addr += size_bytes;
                self.total_allocated += size_bytes;

                return Ok(sandbox);
            }
        }

        Err("Перевищено ліміт активних Примар у пам'яті!")
    }

    /// Перевіряє, чи має Примара право звернутися за конкретною адресою пам'яті (захист від зламів і збоїв)
    pub fn verify_access(&self, sandbox_id: usize, target_addr: u64) -> bool {
        if let Some(Some(sb)) = self.regions.get(sandbox_id) {
            if sb.is_active {
                let end_addr = sb.base_addr + sb.size_bytes;
                return target_addr >= sb.base_addr && target_addr < end_addr;
            }
        }
        false
    }

    /// Повертає загальний обсяг виділеної пам'яті в мегабайтах
    pub fn allocated_mb(&self) -> u64 {
        self.total_allocated / (1024 * 1024)
    }
}
