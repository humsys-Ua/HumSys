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

/// Системні виклики, які генерують додатки Android (ART / InputReader)
#[derive(Debug, Clone, Copy)]
pub enum AndroidSyscall {
    InjectTouchDown { local_x: u16, local_y: u16 },
    InjectTouchSwipe { local_x: u16, local_y: u16 },
    InjectTouchUp { local_x: u16, local_y: u16 },
}

/// Модуль перекладу системних викликів різних ОС у єдиний протокол Rust
pub struct SyscallTranslator;

impl SyscallTranslator {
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
                    gpu_quota_percent: 70,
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
                    gpu_quota_percent: 15,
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

    pub fn handle_android_call(call: AndroidSyscall) -> &'static str {
        let ipc_msg = match call {
            AndroidSyscall::InjectTouchDown { local_x, local_y }
            | AndroidSyscall::InjectTouchSwipe { local_x, local_y }
            | AndroidSyscall::InjectTouchUp { local_x, local_y } => IpcMessage {
                source_phantom: PhantomTarget::AndroidDEX,
                route: RouteMode::SafeRustBus,
                command: HardwareCommand::GpuRenderFrame {
                    buffer_id: 3,
                    width: local_x,
                    height: local_y,
                },
            },
        };

        RustOrchestrator::dispatch(ipc_msg)
    }
}
