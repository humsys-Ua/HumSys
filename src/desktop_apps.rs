#![allow(dead_code)]

#[derive(Debug, Clone, Copy)]
pub struct OsWindowState {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub is_minimized: bool,
    pub is_maximized: bool,
}

/// Усі вікна, які можна відкривати поверх робочого столу (включно з реальними програмами!)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolWindowKind {
    None,
    Console,
    Tips,
    Disks,
    Browser,
    AppChrome,      // Живе вікно Google Chrome (Windows PE)
    AppOpera,       // Живе вікно Opera Browser (Linux ELF)
    AppTerminal,    // Живий Linux Bash Terminal (Linux ELF)
    AppAndroid,     // Живе вікно Android APK Runtime (Android DEX)
}

#[derive(Debug, Clone, Copy)]
pub struct ContextMenuState {
    pub visible: bool,
    pub x: i32,
    pub y: i32,
}

pub struct WindowWorkspaceState {
    pub os_wins: [OsWindowState; 3],
    pub main_desktop_os: Option<usize>,
    pub dragging_os: Option<usize>,
    pub resizing_os: Option<usize>,
    pub drag_offset_x: i32,
    pub drag_offset_y: i32,
    pub active_tool: ToolWindowKind,
    pub tool_x: i32,
    pub tool_y: i32,
    pub context_menu: ContextMenuState,
    pub initialized: bool,
}

impl WindowWorkspaceState {
    pub const fn new() -> Self {
        Self {
            os_wins: [
                OsWindowState { x: 24, y: 24, w: 340, h: 250, is_minimized: false, is_maximized: false },
                OsWindowState { x: 384, y: 24, w: 340, h: 250, is_minimized: false, is_maximized: false },
                OsWindowState { x: 200, y: 290, w: 360, h: 240, is_minimized: false, is_maximized: false },
            ],
            main_desktop_os: None,
            dragging_os: None,
            resizing_os: None,
            drag_offset_x: 0,
            drag_offset_y: 0,
            active_tool: ToolWindowKind::None,
            tool_x: 160,
            tool_y: 100,
            context_menu: ContextMenuState { visible: false, x: 0, y: 0 },
            initialized: false,
        }
    }

    pub fn ensure_layout(&mut self, sw: i32, sh: i32) {
        if self.initialized || sw < 640 || sh < 480 {
            return;
        }
        let col_w = (sw - 64) / 3;
        let win_h = (sh - 110).min(340);
        self.os_wins[0] = OsWindowState { x: 16, y: 20, w: col_w, h: win_h, is_minimized: false, is_maximized: false };
        self.os_wins[1] = OsWindowState { x: 32 + col_w, y: 20, w: col_w, h: win_h, is_minimized: false, is_maximized: false };
        self.os_wins[2] = OsWindowState { x: 48 + col_w * 2, y: 20, w: col_w, h: win_h, is_minimized: false, is_maximized: false };
        self.tool_x = (sw - 460) / 2;
        self.tool_y = (sh - 250) / 2;
        self.initialized = true;
    }

    pub fn toggle_main_desktop(&mut self, idx: usize) -> &'static str {
        if self.main_desktop_os == Some(idx) {
            self.main_desktop_os = None;
            "DESKTOP: UNIFIED HUMSYS MODE"
        } else {
            self.main_desktop_os = Some(idx);
            self.os_wins[idx].is_minimized = false;
            match idx {
                0 => "MAIN DESKTOP: WINDOWS PE",
                1 => "MAIN DESKTOP: LINUX ELF",
                _ => "MAIN DESKTOP: ANDROID DEX",
            }
        }
    }
}
