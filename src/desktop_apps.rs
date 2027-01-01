#![allow(dead_code)]

/// Стан кожного вікна операційної системи (вільні координати та режими)
#[derive(Debug, Clone, Copy)]
pub struct OsWindowState {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub is_minimized: bool,
    pub is_maximized: bool,
}

/// Яке службове вікно зараз відкрите поверх робочого столу
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolWindowKind {
    None,
    Console, // Окреме вікно консолі
    Tips,    // Вікно зі списком усіх порад
    Disks,   // Менеджер дисків і розділів
    Browser, // Браузер завантаження бібліотек і ресурсів
}

/// Стан контекстного меню правої кнопки миші (RMB)
#[derive(Debug, Clone, Copy)]
pub struct ContextMenuState {
    pub visible: bool,
    pub x: i32,
    pub y: i32,
}

pub struct WindowWorkspaceState {
    pub os_wins: [OsWindowState; 3],
    pub main_desktop_os: Option<usize>, // Яка ОС зараз розгорнута як головний робочий стіл
    pub dragging_os: Option<usize>,     // Яке вікно зараз тягнуть мишею за заголовок
    pub resizing_os: Option<usize>,     // Якому вікну зараз змінюють розмір за кут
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
            tool_x: 180,
            tool_y: 120,
            context_menu: ContextMenuState { visible: false, x: 0, y: 0 },
            initialized: false,
        }
    }

    /// Початково адаптує стартові вікна під роздільну здатність екрана
    pub fn ensure_layout(&mut self, sw: i32, sh: i32) {
        if self.initialized || sw < 640 || sh < 480 {
            return;
        }
        let col_w = (sw - 64) / 3;
        let win_h = (sh - 110).min(340);
        self.os_wins[0] = OsWindowState { x: 16, y: 20, w: col_w, h: win_h, is_minimized: false, is_maximized: false };
        self.os_wins[1] = OsWindowState { x: 32 + col_w, y: 20, w: col_w, h: win_h, is_minimized: false, is_maximized: false };
        self.os_wins[2] = OsWindowState { x: 48 + col_w * 2, y: 20, w: col_w, h: win_h, is_minimized: false, is_maximized: false };
        self.tool_x = (sw - 420) / 2;
        self.tool_y = (sh - 240) / 2;
        self.initialized = true;
    }

    /// Робить обрану ОС головним робочим столом на весь екран (а інші залишаються плаваючими поверх)
    pub fn toggle_main_desktop(&mut self, idx: usize) -> &'static str {
        if self.main_desktop_os == Some(idx) {
            self.main_desktop_os = None;
            "DESKTOP: UNIFIED HUMSYS MODE"
        } else {
            self.main_desktop_os = Some(idx);
            self.os_wins[idx].is_minimized = false;
            match idx {
                0 => "MAIN DESKTOP: WINDOWS PE FULLSCREEN",
                1 => "MAIN DESKTOP: LINUX ELF FULLSCREEN",
                _ => "MAIN DESKTOP: ANDROID DEX FULLSCREEN",
            }
        }
    }
}
