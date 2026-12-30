#![allow(dead_code)]

use crate::memory::MemoryManager;
use crate::snapshot_firewall::SecuritySnapshotEngine;

/// Результат передстартової самодіагностики ядра (Power-On Self-Test)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostDiagnosticsResult {
    pub memory_isolation_ok: bool,
    pub firewall_policy_ok: bool,
    pub total_passed: u8,
}

/// Модуль самодіагностики HumSys при завантаженні з BIOS/UEFI
pub struct KernelSelfTest;

impl KernelSelfTest {
    /// Перевіряє герметичність пісочниць пам'яті та правила брандмауера перед стартом UI
    pub fn run_boot_post(
        mem: &MemoryManager,
        vault: &SecuritySnapshotEngine,
        win_sb_id: usize,
        lin_sb_addr: u64,
    ) -> PostDiagnosticsResult {
        // 1. Тест ізоляції: Windows-пісочниця НЕ повинна мати доступ до адреси Linux
        let mem_ok = !mem.verify_access(win_sb_id, lin_sb_addr);

        // 2. Тест брандмауера: невідомий бінарник має бути заблокований
        let fw_ok = !vault.inspect_policy(crate::scanner::PhantomTarget::Unknown, false);

        let mut passed = 0;
        if mem_ok {
            passed += 1;
        }
        if fw_ok {
            passed += 1;
        }

        PostDiagnosticsResult {
            memory_isolation_ok: mem_ok,
            firewall_policy_ok: fw_ok,
            total_passed: passed,
        }
    }
}
