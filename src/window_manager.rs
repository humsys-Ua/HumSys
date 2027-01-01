#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    SplitTrio,
    FocusTheater,
}

pub struct DynamicWindowManager {
    pub mode: LayoutMode,
}

impl DynamicWindowManager {
    pub const fn new() -> Self {
        Self {
            mode: LayoutMode::SplitTrio,
        }
    }
}
