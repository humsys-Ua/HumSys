#![allow(dead_code)]

use crate::ipc::{HardwareCommand, IpcMessage, RouteMode, RustOrchestrator};
use crate::scanner::PhantomTarget;

/// Системні виклики, які генерують програми Windows (NT / Win32 API)
#[derive(Debug, Clone, Copy)]
pub enum WindowsSyscall {
    NtWriteFile { handle: u32, length: u32 },
    DxgiPresentFrame { swapchain_id: u32, width: u16, height: u16 },
}

/// Системні виклики, які генерують програми Linux (POSIX ABI)
#[derive(Debug, Clone, Copy)]
pub enum LinuxSyscall {
    SysWrite { fd: u32, count: u32 },
    DrmPageFlip { crtc_id: u32, width: u16, height: u16 },
}

/// Модуль перекладу системних викликів різних ОС у єдиний протокол Rust
pub struct SyscallTranslator;

impl SyscallTranslator {
    /// Перехоплює запит від програми Windows і перекладає його для Rust-ядра
    pub fn handle_windows_call(call: WindowsSyscall) -> &'static str {
        let ipc_msg = match call {
            WindowsSyscall::NtWriteFile { handle, length } => IpcMessage {
                source_phantom: PhantomTarget::WindowsPE,
                route: RouteMode::SafeRustBus,
                command: HardwareCommand::StorageAccess {
                    sector: handle as u64,
                    bytes_len: length,
                    is_write: true,
                },
            },
            WindowsSyscall::DxgiPresentFrame {
                swapchain_id,
                width,
                height,
            } => IpcMessage {
                source_phantom: PhantomTarget::WindowsPE,
                route: RouteMode::TurboTunnel {
                    gpu_quota_percent: 80,
                },
                command: HardwareCommand::GpuRenderFrame {
                    buffer_id: swapchain_id,
                    width,
                    height,
                },
            },
        };

        RustOrchestrator::dispatch(ipc_msg)
    }

    /// Перехоплює запит від програми Linux і перекладає його для Rust-ядра
    pub fn handle_linux_call(call: LinuxSyscall) -> &'static str {
        let ipc_msg = match call {
            LinuxSyscall::SysWrite { fd, count } => IpcMessage {
                source_phantom: PhantomTarget::LinuxELF,
                route: RouteMode::SafeRustBus,
                command: HardwareCommand::StorageAccess {
                    sector: fd as u64,
                    bytes_len: count,
                    is_write: true,
                },
            },
            LinuxSyscall::DrmPageFlip {
                crtc_id,
                width,
                height,
            } => IpcMessage {
                source_phantom: PhantomTarget::LinuxELF,
                route: RouteMode::TurboTunnel {
                    gpu_quota_percent: 20, // Залишок 20% GPU для паралельної роботи Linux
                },
                command: HardwareCommand::GpuRenderFrame {
                    buffer_id: crtc_id,
                    width,
                    height,
                },
            },
        };

        RustOrchestrator::dispatch(ipc_msg)
    }
}
