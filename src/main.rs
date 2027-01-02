#![no_std]
#![no_main]

mod ai_predictor;
mod ai_watchdog;
mod app_dock;
mod app_icons;
mod app_registry;
mod audio_mixer;
mod battery_health;
mod bio_auth;
mod boot_splash;
mod bridge_services;
mod chameleon;
mod cloud_sync;
mod crash_guard;
mod crypto_vault;
mod desktop_apps;
mod display_scaler;
mod drivers;
mod eye_comfort;
mod focus_shield;
mod font;
mod fs;
mod gamepad_bridge;
mod gesture_pad;
mod gpt_storage;
mod graphics;
mod hardware_beep;
mod hw_provisioner;
mod input;
mod ipc;
mod loader;
mod macro_engine;
mod memory;
mod modern_gfx;
mod multi_display;
mod neural_accelerator;
mod neural_command;
mod ntfs_reader;
mod ota_updater;
mod pkg_fetcher;
mod plugin_bus;
mod power_thermal;
mod rtc_clock;
mod scanner;
mod scheduler;
mod screen_capture;
mod selftest;
mod sleep_state;
mod snapshot_firewall;
mod sound_themes;
mod sovereign_core;
mod sys_console;
mod syscalls;
mod tcp_stack;
mod telemetry_hud;
mod touch_bridge;
mod ui_widgets;
mod usb_hotplug;
mod vfs_bridge;
mod vm_executor;
mod welcome_tour;
mod window_manager;
mod wireless_mesh;
mod workspaces;

use ai_predictor::AiWorkloadPredictor;
use ai_watchdog::AutonomousWatchdog;
use app_dock::UnifiedAppDock;
use app_registry::{AppPackageManager, AppTargetOs};
use audio_mixer::RustAudioMixer;
use battery_health::SmartBatteryGuard;
use bio_auth::HumanBioAuth;
use boot_splash::BootSplashScreen;
use bridge_services::{CrossOsClipboard, NetTrafficClass, VirtualNetSwitch};
use chameleon::ChameleonEngine;
use cloud_sync::ProfileMigrationBridge;
use crypto_vault::CryptoMemoryVault;
use desktop_apps::{ToolWindowKind, WindowWorkspaceState};
use display_scaler::AdaptiveDisplayScaler;
use drivers::DriverPhantomRegistry;
use eye_comfort::EyeComfortEngine;
use focus_shield::DeepFocusShield;
use fs::StorageScanner;
use gamepad_bridge::UniversalGamepadBridge;
use gpt_storage::GptPartitionScanner;
use graphics::Compositor;
use hardware_beep::HardwareAcousticSignaler;
use hw_provisioner::HardwareProvisioner;
use input::{InputController, UserAction};
use loader::BinaryLoader;
use macro_engine::{AutomationMacro, UserMacroEngine};
use memory::MemoryManager;
use multi_display::MultiDisplayController;
use neural_accelerator::LocalNeuralEngine;
use neural_command::HumanIntent;
use ntfs_reader::NtfsVolumeNavigator;
use ota_updater::AtomicOtaUpdater;
use pkg_fetcher::LibraryFetcher;
use plugin_bus::PluginExtensionBus;
use power_thermal::PowerThermalController;
use scanner::{MagicScanner, PhantomTarget};
use scheduler::{TaskPriority, TaskScheduler};
use screen_capture::FramebufferCapture;
use selftest::KernelSelfTest;
use sleep_state::SleepHibernationEngine;
use snapshot_firewall::SecuritySnapshotEngine;
use sound_themes::AcousticThemePlayer;
use sovereign_core::SovereignMasterCore;
use sys_console::SystemConsole;
use syscalls::{AndroidSyscall, LinuxSyscall, SyscallTranslator, WindowsSyscall};
use tcp_stack::RustNetStack;
use telemetry_hud::TelemetryHud;
use touch_bridge::MouseToTouchBridge;
use uefi::prelude::*;
use usb_hotplug::UsbHotplugMonitor;
use vfs_bridge::UnifiedVfsBridge;
use vm_executor::SandboxExecutor;
use wireless_mesh::WirelessMeshController;
use workspaces::SmartWorkspaceManager;

#[entry]
fn main() -> Status {
    uefi::helpers::init().expect("UEFI init failed");
    let _ = boot::set_watchdog_timer(0, 0x10000, None);
    BootSplashScreen::show_boot_sequence();

    let mut provisioner = HardwareProvisioner::scan_hardware();
    let beeper = HardwareAcousticSignaler::new();
    let mut gpt = GptPartitionScanner::new();
    let _ = gpt.scan_lba1_header(b"EFI PART\0\0\0\0");

    let win_p = match StorageScanner::probe_file_on_disk(cstr16!("game.exe")) {
        PhantomTarget::Unknown => MagicScanner::identify(&[0x4D, 0x5A, 0x90, 0x00]),
        t => t,
    };
    let lin_p = match StorageScanner::probe_file_on_disk(cstr16!("app.elf")) {
        PhantomTarget::Unknown => MagicScanner::identify(&[0x7F, 0x45, 0x4C, 0x46]),
        t => t,
    };
    let and_p = match StorageScanner::probe_file_on_disk(cstr16!("app.dex")) {
        PhantomTarget::Unknown => MagicScanner::identify(&[0x64, 0x65, 0x78, 0x0A]),
        t => t,
    };

    let _ = BinaryLoader::parse_binary(&[0u8; 64], and_p);

    let mut mem = MemoryManager::new(0x0100_0000);
    let mut drv = DriverPhantomRegistry::new();
    let win_m = mem.allocate_sandbox(win_p, 512, true).unwrap();
    let lin_m = mem.allocate_sandbox(lin_p, 128, false).unwrap();
    let and_m = mem.allocate_sandbox(and_p, 256, false).unwrap();
    let _ = provisioner.install_all_drivers(&mut drv, win_m.id, lin_m.id, and_m.id);

    let mut fetcher = LibraryFetcher::new();
    let _ = fetcher.fetch_for_phantom(win_p);
    let _ = fetcher.fetch_for_phantom(lin_p);
    let _ = fetcher.fetch_for_phantom(and_p);

    let mut dock = UnifiedAppDock::new();
    let mut pkg_mgr = AppPackageManager::new();
    let _ = pkg_mgr.scan_real_disks();
    let mut ntfs_nav = NtfsVolumeNavigator::new();
    let _ = ntfs_nav.scan_all_block_devices();

    let mut ws = WindowWorkspaceState::new();
    let vfs = UnifiedVfsBridge::new();
    let mut watchdog = AutonomousWatchdog::new();
    let mut migration = ProfileMigrationBridge::new();
    let mut plugins = PluginExtensionBus::new();
    let mut hud = TelemetryHud::new();
    let mut crypto_vault = CryptoMemoryVault::new();
    let mut gamepad = UniversalGamepadBridge::new();
    let mut ai_boost = AiWorkloadPredictor::new();
    let mut capture = FramebufferCapture::new();
    let mut workspaces = SmartWorkspaceManager::new();
    let mut net_stack = RustNetStack::new();
    let mut displays = MultiDisplayController::new();
    let mut bio_auth = HumanBioAuth::new();
    let mut macros = UserMacroEngine::new();
    let mut usb_mon = UsbHotplugMonitor::new();
    let mut sleep_mgr = SleepHibernationEngine::new();
    let mut wireless = WirelessMeshController::new();
    let mut battery = SmartBatteryGuard::new();
    let mut eye_care = EyeComfortEngine::new();
    let mut npu = LocalNeuralEngine::new();
    let mut focus_shield = DeepFocusShield::new();
    let mut ota = AtomicOtaUpdater::new();
    let mut sovereign = SovereignMasterCore::new();

    let mut cpu = TaskScheduler::new();
    let _ = cpu.spawn_task(PhantomTarget::NativeRust, TaskPriority::SystemCore);
    let _ = cpu.spawn_task(win_p, TaskPriority::GamingTurbo);
    let _ = cpu.spawn_task(lin_p, TaskPriority::StandardApp);
    let _ = cpu.spawn_task(and_p, TaskPriority::StandardApp);

    let mut win_vm = SandboxExecutor::new_context(win_p, win_m.base_addr + 0x1000);
    let mut lin_vm = SandboxExecutor::new_context(lin_p, lin_m.base_addr + 0x1000);
    let mut and_vm = SandboxExecutor::new_context(and_p, and_m.base_addr + 0x1000);

    let mut vswitch = VirtualNetSwitch::new();
    let _ = vswitch.attach_phantom(win_p, NetTrafficClass::LowLatencyGaming);
    let _ = vswitch.attach_phantom(lin_p, NetTrafficClass::BulkDownload);
    let _ = vswitch.attach_phantom(and_p, NetTrafficClass::InteractiveWeb);

    let mut mixer = RustAudioMixer::new();
    let _ = mixer.register_stream(win_p, 85, 48000);
    let _ = mixer.register_stream(lin_p, 60, 44100);
    let _ = mixer.register_stream(and_p, 90, 48000);

    let mut power = PowerThermalController::new();
    let _ = power.update_thermal(58);
    let mut vault = SecuritySnapshotEngine::new();
    let _ = vault.inspect_policy(win_p, true);

    let post = KernelSelfTest::run_boot_post(&mem, &vault, win_m.id, lin_m.base_addr);
    if post.total_passed == 2 {
        AcousticThemePlayer::play_boot_melody(&beeper);
    }

    let mut console = SystemConsole::new();
    let mut clipboard = CrossOsClipboard::new();
    let mut touch = MouseToTouchBridge::new(400, 260);
    let mut scaler = AdaptiveDisplayScaler::new();
    let mut input_ctrl = InputController::new();

    let mut active: usize = 0;
    let mut redraw = true;
    let mut status = "HUMSYS OSFOROS — MULTI-WINDOW READY";

    loop {
        let _ = cpu.schedule_tick();
        if let Some(opt_msg) = watchdog.pulse() {
            status = opt_msg;
            redraw = true;
        }

        let sw = scaler.width as i32;
        let sh = scaler.height as i32;
        ws.ensure_layout(sw, sh);

        let ptr = touch.poll_pointer(sw, sh);
        if ptr.moved || ptr.left_just_pressed || ptr.left_just_released || ptr.right_just_pressed {
            redraw = true;
        }

        if ptr.right_just_pressed {
            ws.context_menu.visible = true;
            ws.context_menu.x = ptr.x.min(sw - 198);
            ws.context_menu.y = ptr.y.min(sh - 175);
        }

        // Перетягування або зміна розміру вікон ОС чи службових вікон
        if ptr.left_down {
            if let Some(t_slot) = ws.dragging_tool {
                if let Some(ref mut twin) = ws.tool_wins[t_slot] {
                    twin.x = (ptr.x - ws.drag_offset_x).clamp(0, sw - 120);
                    twin.y = (ptr.y - ws.drag_offset_y).clamp(0, sh - 80);
                }
            } else if let Some(d_idx) = ws.dragging_os {
                ws.os_wins[d_idx].x = (ptr.x - ws.drag_offset_x).clamp(0, sw - 120);
                ws.os_wins[d_idx].y = (ptr.y - ws.drag_offset_y).clamp(0, sh - 80);
            } else if let Some(r_idx) = ws.resizing_os {
                ws.os_wins[r_idx].w = (ptr.x - ws.os_wins[r_idx].x + 6).max(200);
                ws.os_wins[r_idx].h = (ptr.y - ws.os_wins[r_idx].y + 6).max(120);
            }
        }

        if ptr.left_just_released {
            ws.dragging_tool = None;
            ws.dragging_os = None;
            ws.resizing_os = None;
        }

        if ptr.left_just_pressed {
            let mut handled = false;

            // 1. Клік у контекстному меню RMB
            if ws.context_menu.visible {
                let cx = ws.context_menu.x;
                let cy = ws.context_menu.y;
                if ptr.x >= cx && ptr.x <= cx + 194 && ptr.y >= cy && ptr.y <= cy + 138 {
                    let item = (ptr.y - cy) / 24;
                    match item {
                        0 => ws.open_or_focus_tool(ToolWindowKind::Console),
                        1 => ws.open_or_focus_tool(ToolWindowKind::Disks),
                        2 => ws.open_or_focus_tool(ToolWindowKind::Browser),
                        3 => ws.open_or_focus_tool(ToolWindowKind::Tips),
                        _ => {
                            ws.main_desktop_os = None;
                            for i in 0..3 {
                                ws.os_wins[i].is_minimized = false;
                                ws.os_wins[i].is_maximized = false;
                            }
                        }
                    }
                    handled = true;
                }
                ws.context_menu.visible = false;
            }

            // 2. Клік по відкритих багатовіконних утилітах/програмах (спочатку активне вікно у фокусі, потім інші)
            if !handled {
                let mut check_order = [99usize; 6];
                let mut count = 0usize;
                if let Some(f) = ws.focused_tool {
                    check_order[count] = f;
                    count += 1;
                }
                for s in 0..6 {
                    if ws.focused_tool != Some(s) && ws.tool_wins[s].is_some() {
                        check_order[count] = s;
                        count += 1;
                    }
                }

                for k in 0..count {
                    let slot = check_order[k];
                    if let Some(mut twin) = ws.tool_wins[slot] {
                        if ptr.x >= twin.x && ptr.x <= twin.x + twin.w && ptr.y >= twin.y && ptr.y <= twin.y + twin.h {
                            ws.focused_tool = Some(slot);
                            handled = true;

                            // Кнопка закриття [X]
                            if ptr.x >= twin.x + twin.w - 28 && ptr.y <= twin.y + 26 {
                                ws.close_tool(slot);
                                break;
                            }
                            // Перетягування вікна за заголовок
                            if ptr.y <= twin.y + 26 {
                                ws.dragging_tool = Some(slot);
                                ws.drag_offset_x = ptr.x - twin.x;
                                ws.drag_offset_y = ptr.y - twin.y;
                                break;
                            }

                            if twin.kind == ToolWindowKind::Disks {
                                if ptr.x >= twin.x + 14 && ptr.x <= twin.x + 210 && ptr.y >= twin.y + 185 && ptr.y <= twin.y + 215 {
                                    status = ntfs_nav.scan_all_block_devices();
                                    let _ = pkg_mgr.scan_real_disks();
                                } else if ptr.y >= twin.y + 34 && ptr.y <= twin.y + 180 {
                                    let row = ((ptr.y - (twin.y + 34)) / 24) as usize;
                                    if row < ntfs_nav.entry_count {
                                        twin.selected_row = row;
                                        ws.tool_wins[slot] = Some(twin);
                                        if let Some(app_tag) = ntfs_nav.open_entry(row) {
                                            let new_kind = pkg_mgr.install_by_tag(app_tag);
                                            ws.open_or_focus_tool(new_kind);
                                            status = pkg_mgr.last_action_msg;
                                        } else {
                                            if let Some(ref mut w_upd) = ws.tool_wins[slot] {
                                                w_upd.selected_row = 0;
                                            }
                                            status = ntfs_nav.status_msg;
                                        }
                                    }
                                }
                            } else if twin.kind == ToolWindowKind::Browser
                                && ptr.y >= twin.y + 34
                                && ptr.y <= twin.y + 195
                            {
                                let row = ((ptr.y - (twin.y + 34)) / 26) as usize;
                                if row < 6 {
                                    twin.selected_row = row;
                                    ws.tool_wins[slot] = Some(twin);
                                    if let Some(win_kind) = pkg_mgr.handle_row_click(row) {
                                        ws.open_or_focus_tool(win_kind);
                                    }
                                    status = pkg_mgr.last_action_msg;
                                }
                            }
                            break;
                        }
                    }
                }
            }

            // 3. Клік по головній нижній панелі керування
            if !handled && ptr.y >= sh - 34 {
                handled = true;
                if ptr.x < 65 {
                    ws.main_desktop_os = None;
                    status = "DESKTOP: HUMSYS MULTI-OS WORKSPACE";
                } else if ptr.x < 135 {
                    ws.open_or_focus_tool(ToolWindowKind::Disks);
                } else if ptr.x < 215 {
                    ws.open_or_focus_tool(ToolWindowKind::Browser);
                } else if ptr.x < 295 {
                    ws.open_or_focus_tool(ToolWindowKind::Console);
                } else if ptr.x < 355 {
                    ws.open_or_focus_tool(ToolWindowKind::Tips);
                } else if ptr.x < 425 {
                    ws.os_wins[0].is_minimized = !ws.os_wins[0].is_minimized;
                    active = 0;
                } else if ptr.x < 480 {
                    ws.os_wins[1].is_minimized = !ws.os_wins[1].is_minimized;
                    active = 1;
                } else if ptr.x < 540 {
                    ws.os_wins[2].is_minimized = !ws.os_wins[2].is_minimized;
                    active = 2;
                }
            }

            // 4. Клік по іконках програм на робочому столі Головної ОС
            if !handled && ws.main_desktop_os.is_some() && ptr.y >= 20 && ptr.y <= 88 && ptr.x >= 24 {
                if let Some(m_idx) = ws.main_desktop_os {
                    let target_os = match m_idx {
                        0 => AppTargetOs::Windows,
                        1 => AppTargetOs::Linux,
                        _ => AppTargetOs::Android,
                    };
                    let slot = ((ptr.x - 24) / 78) as usize;
                    let mut count = 0usize;
                    for i in 0..6 {
                        let app = pkg_mgr.apps[i];
                        if app.os == target_os && app.is_installed {
                            if count == slot {
                                ws.open_or_focus_tool(app.window_kind);
                                status = app.name;
                                handled = true;
                                break;
                            }
                            count += 1;
                        }
                    }
                }
            }

            // 5. Клік по вікнах ОС
            if !handled {
                let (o0, o1, o2) = match active {
                    0 => (0, 1, 2),
                    1 => (1, 0, 2),
                    _ => (2, 1, 0),
                };
                for idx in core::iter::once(o0).chain(core::iter::once(o1)).chain(core::iter::once(o2)) {
                    let w_state = ws.os_wins[idx];
                    if w_state.is_minimized || ws.main_desktop_os == Some(idx) {
                        continue;
                    }
                    let (wx, wy, ww, wh) = if w_state.is_maximized {
                        (8, 8, sw - 16, sh - 52)
                    } else {
                        (w_state.x, w_state.y, w_state.w, w_state.h)
                    };

                    if ptr.x >= wx && ptr.x <= wx + ww && ptr.y >= wy && ptr.y <= wy + wh {
                        active = idx;
                        if ptr.y <= wy + 26 {
                            if ptr.x >= wx + ww - 24 {
                                status = ws.toggle_main_desktop(idx);
                            } else if ptr.x >= wx + ww - 44 {
                                ws.os_wins[idx].is_maximized = !ws.os_wins[idx].is_maximized;
                            } else if ptr.x >= wx + ww - 64 {
                                ws.os_wins[idx].is_minimized = true;
                            } else if !ws.os_wins[idx].is_maximized {
                                ws.dragging_os = Some(idx);
                                ws.drag_offset_x = ptr.x - wx;
                                ws.drag_offset_y = ptr.y - wy;
                            }
                        } else if ptr.x >= wx + ww - 16 && ptr.y >= wy + wh - 16 && !ws.os_wins[idx].is_maximized {
                            ws.resizing_os = Some(idx);
                        } else if ptr.y >= wy + wh - 24 {
                            let rel_x = ptr.x - wx;
                            if rel_x < 85 {
                                ws.open_or_focus_tool(ToolWindowKind::Console);
                            } else if rel_x < 155 {
                                ws.open_or_focus_tool(ToolWindowKind::Disks);
                            } else if rel_x < 230 {
                                ws.open_or_focus_tool(ToolWindowKind::Browser);
                            } else {
                                status = ws.toggle_main_desktop(idx);
                            }
                        } else if ptr.y >= wy + 34 && ptr.y <= wy + 96 {
                            let target_os = match idx {
                                0 => AppTargetOs::Windows,
                                1 => AppTargetOs::Linux,
                                _ => AppTargetOs::Android,
                            };
                            let icon_slot = ((ptr.x - (wx + 12)).max(0) / 68) as usize;
                            let mut c_idx = 0usize;
                            for i in 0..6 {
                                let app = pkg_mgr.apps[i];
                                if app.os == target_os && app.is_installed {
                                    if c_idx == icon_slot {
                                        ws.open_or_focus_tool(app.window_kind);
                                        status = app.name;
                                        break;
                                    }
                                    c_idx += 1;
                                }
                            }
                        }
                        break;
                    }
                }
            }
        }

        if redraw {
            let active_target = match active { 0 => win_p, 1 => lin_p, _ => and_p };
            let skin = ChameleonEngine::adapt_to_target(active_target);
            if let Ok((rw, rh)) = Compositor::render_desktop(
                &ws,
                &pkg_mgr,
                &ntfs_nav,
                active,
                console.current_input(),
                status,
                (ptr.x, ptr.y),
                skin,
                eye_care.desktop_backdrop(),
            ) {
                scaler.sync_resolution(rw, rh);
            }
            redraw = false;
        }
        match input_ctrl.poll_key() {
            UserAction::ListUp => {
                if let Some(slot) = ws.focused_tool {
                    if let Some(ref mut twin) = ws.tool_wins[slot] {
                        if twin.selected_row > 0 {
                            twin.selected_row -= 1;
                            redraw = true;
                        }
                    }
                }
            }
            UserAction::ListDown => {
                if let Some(slot) = ws.focused_tool {
                    if let Some(ref mut twin) = ws.tool_wins[slot] {
                        let max_rows = match twin.kind {
                            ToolWindowKind::Disks => ntfs_nav.entry_count,
                            ToolWindowKind::Browser => 6,
                            _ => 0,
                        };
                        if twin.selected_row + 1 < max_rows {
                            twin.selected_row += 1;
                            redraw = true;
                        }
                    }
                }
            }
            UserAction::ToggleSystemOverlay => {
                console.clear();
                status = if input_ctrl.system_command_mode {
                    "HOST [F12]: [0]HARMONY [3]SHIELD [4]OTA [1]EYE [2]NPU"
                } else {
                    "CONSOLE READY: TYPE PLAY / WORK / LOCK / TOUR"
                };
                redraw = true;
            }
            UserAction::AppTextChar(ch) => {
                if ws.top_tool_kind() != ToolWindowKind::AppTerminal {
                    ws.open_or_focus_tool(ToolWindowKind::Console);
                }
                console.push_char(ch);
                redraw = true;
            }
            UserAction::SwitchWindow => {
                console.clear();
                active = (active + 1) % 3;
                ws.os_wins[active].is_minimized = false;
                let target = match active { 0 => win_p, 1 => lin_p, _ => and_p };
                AcousticThemePlayer::play_os_feedback(&beeper, target);
                status = vswitch.route_packet(target);
                redraw = true;
            }
            UserAction::EngageSovereignHarmony => {
                status = sovereign.engage_harmony();
                redraw = true;
            }
            UserAction::ToggleFocusShield => {
                status = focus_shield.toggle_shield();
                redraw = true;
            }
            UserAction::VerifyOtaSlot => {
                status = ota.verify_and_stage_slot();
                redraw = true;
            }
            UserAction::ToggleEyeComfort => {
                status = eye_care.toggle_mode();
                redraw = true;
            }
            UserAction::ToggleNeuralNpu => {
                status = npu.toggle_npu();
                redraw = true;
            }
            UserAction::ToggleWirelessMesh => {
                status = wireless.toggle_wireless_bridge();
                redraw = true;
            }
            UserAction::ToggleBatteryLimit => {
                status = battery.toggle_conservation_mode();
                redraw = true;
            }
            UserAction::ToggleHybridSleep => {
                status = sleep_mgr.toggle_sleep();
                redraw = true;
            }
            UserAction::ScanUsbHotplug => {
                status = usb_mon.scan_bus();
                redraw = true;
            }
            UserAction::RunAutomationMacro => {
                status = macros.trigger_next_macro();
                match macros.active_macro {
                    AutomationMacro::StreamAndPlay => {
                        active = 0;
                        ws.main_desktop_os = Some(0);
                        let _ = capture.capture_frame();
                    }
                    AutomationMacro::DeepFocusCoding => {
                        active = 1;
                        ws.main_desktop_os = Some(1);
                        let _ = mixer.toggle_mute(win_p);
                    }
                    AutomationMacro::MorningBriefing => {
                        hud.is_visible = true;
                        let _ = migration.pack_portable_state();
                    }
                }
                redraw = true;
            }
            UserAction::CycleDisplayTopology => {
                status = displays.cycle_topology();
                redraw = true;
            }
            UserAction::VerifyHumanBio => {
                beeper.emit_chime(1174);
                status = bio_auth.verify_human_presence();
                redraw = true;
            }
            UserAction::ProbeNetworkStack => {
                status = net_stack.probe_network_health();
                redraw = true;
            }
            UserAction::CaptureScreenshot => {
                beeper.emit_chime(1046);
                status = capture.capture_frame();
                redraw = true;
            }
            UserAction::CycleWorkspace => {
                status = workspaces.cycle_scene();
                redraw = true;
            }
            UserAction::SyncGamepadBridge => {
                let target = match active { 0 => win_p, 1 => lin_p, _ => and_p };
                status = gamepad.sync_with_os(target);
                redraw = true;
            }
            UserAction::TriggerAiBoost => {
                let target = match active { 0 => win_p, 1 => lin_p, _ => and_p };
                status = ai_boost.predict_next_boost(target, ws.main_desktop_os.is_some());
                redraw = true;
            }
            UserAction::ToggleCryptoSeal => {
                status = crypto_vault.toggle_seal();
                redraw = true;
            }
            UserAction::CycleKernelPlugin => {
                status = plugins.cycle_plugin();
                redraw = true;
            }
            UserAction::ToggleTelemetryHud => {
                status = hud.toggle();
                redraw = true;
            }
            UserAction::ToggleWindowLayout => {
                status = ws.toggle_main_desktop(active);
                redraw = true;
            }
            UserAction::InspectVfsPath => {
                let target = match active { 0 => win_p, 1 => lin_p, _ => and_p };
                status = vfs.resolve_virtual_path(target);
                redraw = true;
            }
            UserAction::SyncPortableProfile => {
                status = migration.pack_portable_state();
                redraw = true;
            }
            UserAction::FetchLibraries => {
                let target = match active { 0 => win_p, 1 => lin_p, _ => and_p };
                status = fetcher.fetch_for_phantom(target);
                redraw = true;
            }
            UserAction::CycleDockApp => {
                status = dock.cycle_app();
                active = dock.selected_idx;
                redraw = true;
            }
            UserAction::InstallDrivers => {
                status = provisioner.install_all_drivers(&mut drv, win_m.id, lin_m.id, and_m.id);
                redraw = true;
            }
            UserAction::CrossCopyPaste => {
                let src = match active { 0 => win_p, 1 => lin_p, _ => and_p };
                clipboard.copy_from_phantom(src, b"HUMSYS_SHARED_TOKEN");
                let (data, _) = clipboard.paste_to_phantom();
                if !data.is_empty() {
                    status = "CLIPBOARD: DATA SYNCED ACROSS ALL OS PHANTOMS";
                }
                redraw = true;
            }
            UserAction::ToggleMute => {
                let target = match active { 0 => win_p, 1 => lin_p, _ => and_p };
                status = mixer.toggle_mute(target);
                redraw = true;
            }
            UserAction::CyclePowerMode => {
                status = power.cycle_profile();
                redraw = true;
            }
            UserAction::SaveSnapshot => {
                let (target, addr) = match active {
                    0 => (win_p, win_m.base_addr),
                    1 => (lin_p, lin_m.base_addr),
                    _ => (and_p, and_m.base_addr),
                };
                status = vault.save_snapshot(active, target, addr, power.allowed_gpu_cap_percent);
                redraw = true;
            }
            UserAction::LaunchSelected => {
                let top_kind = ws.top_tool_kind();
                if console.current_input().is_empty() && (top_kind == ToolWindowKind::Disks || top_kind == ToolWindowKind::Browser) {
                    if let Some(slot) = ws.focused_tool {
                        if let Some(twin) = ws.tool_wins[slot] {
                            if top_kind == ToolWindowKind::Disks {
                                if let Some(app_tag) = ntfs_nav.open_entry(twin.selected_row) {
                                    let new_kind = pkg_mgr.install_by_tag(app_tag);
                                    ws.open_or_focus_tool(new_kind);
                                    status = pkg_mgr.last_action_msg;
                                } else {
                                    if let Some(ref mut w_upd) = ws.tool_wins[slot] {
                                        w_upd.selected_row = 0;
                                    }
                                    status = ntfs_nav.status_msg;
                                }
                            } else if let Some(win_kind) = pkg_mgr.handle_row_click(twin.selected_row) {
                                ws.open_or_focus_tool(win_kind);
                                status = pkg_mgr.last_action_msg;
                            } else {
                                status = pkg_mgr.last_action_msg;
                            }
                        }
                    }
                } else if let Some((cmd_out, intent, open_tool)) = console.execute_if_not_empty(power.profile) {
                    status = cmd_out;
                    if let Some(tool) = open_tool {
                        ws.open_or_focus_tool(tool);
                    }
                    match intent {
                        HumanIntent::ActivateGamingRig => {
                            active = 0;
                            ws.main_desktop_os = Some(0);
                            let _ = gamepad.sync_with_os(win_p);
                            beeper.emit_chime(1318);
                        }
                        HumanIntent::ActivateWorkSpace => {
                            ws.main_desktop_os = None;
                            clipboard.copy_from_phantom(win_p, b"WORK_SYNC");
                        }
                        HumanIntent::ActivateVaultLock => {
                            if !crypto_vault.is_sealed {
                                let _ = crypto_vault.toggle_seal();
                            }
                        }
                        HumanIntent::None => {}
                    }
                } else {
                    let sample_code = [0x90, 0xB8, 0xBB, 0x01, 0x0F, 0xC3];
                    match active {
                        0 => {
                            let _ = SyscallTranslator::handle_windows_call(WindowsSyscall::DxgiPresentFrame { swapchain_id: 0, width: 1920, height: 1080 });
                            status = SandboxExecutor::execute_burst(&mut win_vm, &sample_code);
                        }
                        1 => {
                            let _ = SyscallTranslator::handle_linux_call(LinuxSyscall::DrmPageFlip { crtc_id: 1, width: 1920, height: 1080 });
                            status = SandboxExecutor::execute_burst(&mut lin_vm, &sample_code);
                        }
                        _ => {
                            let _ = SyscallTranslator::handle_android_call(AndroidSyscall::InjectTouchDown { local_x: 120, local_y: 130 });
                            status = SandboxExecutor::execute_burst(&mut and_vm, &sample_code);
                        }
                    }
                }
                redraw = true;
            }
            UserAction::ExitSystem => break,
            _ => {}
        }
        boot::stall(15_000);
    }
    Status::SUCCESS
}
