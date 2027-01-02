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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolWindowKind {
    None,
    Console,
    Tips,
    Disks,
    Browser,
    AppChrome,
    AppOpera,
    AppTerminal,
    AppAndroid,
}

#[derive(Debug, Clone, Copy)]
pub struct ToolWindowInstance {
    pub kind: ToolWindowKind,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub selected_row: usize,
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

    // Повноцінний багатовіконний стек для утиліт і програм (до 6 вікон одночасно!)
    pub tool_wins: [Option<ToolWindowInstance>; 6],
    pub focused_tool: Option<usize>,
    pub dragging_tool: Option<usize>,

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
            tool_wins: [None; 6],
            focused_tool: None,
            dragging_tool: None,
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
        self.initialized = true;
    }

    /// Відкриває нове вікно поруч з іншими (каскадом) або фокусує вже відкрите!
    pub fn open_or_focus_tool(&mut self, kind: ToolWindowKind) {
        if kind == ToolWindowKind::None {
            return;
        }
        // 1. Якщо таке вікно вже відкрите — просто переносимо фокус на нього
        let mut i = 0;
        while i < 6 {
            if let Some(win) = self.tool_wins[i] {
                if win.kind == kind {
                    self.focused_tool = Some(i);
                    return;
                }
            }
            i += 1;
        }
        // 2. Шукаємо вільний слот і відкриваємо каскадом зі зміщенням +34px
        let mut slot = 0;
        while slot < 6 {
            if self.tool_wins[slot].is_none() {
                let offset = (slot as i32) * 34;
                self.tool_wins[slot] = Some(ToolWindowInstance {
                    kind,
                    x: 90 + offset,
                    y: 65 + offset,
                    w: 460,
                    h: 256,
                    selected_row: 0,
                });
                self.focused_tool = Some(slot);
                return;
            }
            slot += 1;
        }
        // Якщо всі 6 слотів зайняті — оновлюємо 0-й слот
        self.tool_wins[0] = Some(ToolWindowInstance {
            kind,
            x: 110,
            y: 80,
            w: 460,
            h: 256,
            selected_row: 0,
        });
        self.focused_tool = Some(0);
    }

    pub fn close_tool(&mut self, slot: usize) {
        if slot < 6 {
            self.tool_wins[slot] = None;
            if self.focused_tool == Some(slot) {
                self.focused_tool = None;
                let mut i = 0;
                while i < 6 {
                    if self.tool_wins[i].is_some() {
                        self.focused_tool = Some(i);
                    }
                    i += 1;
                }
            }
        }
    }

    pub fn top_tool_kind(&self) -> ToolWindowKind {
        if let Some(slot) = self.focused_tool {
            if let Some(win) = self.tool_wins[slot] {
                return win.kind;
            }
        }
        ToolWindowKind::None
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
