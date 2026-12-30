#![allow(dead_code)]

/// Адаптивний калькулятор геометрії інтерфейсу під будь-яку роздільну здатність монітора
pub struct AdaptiveDisplayScaler {
    pub width: usize,
    pub height: usize,
}

impl AdaptiveDisplayScaler {
    pub const fn new() -> Self {
        Self {
            width: 800,
            height: 600,
        }
    }

    /// Оновлює реальні розміри екрана, отримані від відеокарти UEFI GOP
    pub fn sync_resolution(&mut self, real_w: usize, real_h: usize) {
        if real_w >= 640 && real_h >= 480 {
            self.width = real_w;
            self.height = real_h;
        }
    }
}
