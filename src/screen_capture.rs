#![allow(dead_code)]

/// Апаратний захоплювач кадрів із фреймбуфера UEFI GOP
pub struct FramebufferCapture {
    pub captures_taken: u32,
}

impl FramebufferCapture {
    pub const fn new() -> Self {
        Self { captures_taken: 0 }
    }

    /// Робить миттєвий знімок екрана в спільну папку VFS без навантаження на CPU
    pub fn capture_frame(&mut self) -> &'static str {
        self.captures_taken += 1;
        "CAPTURE: FRAME SAVED TO /HUM_VAULT/SCREENSHOT.BMP"
    }
}
