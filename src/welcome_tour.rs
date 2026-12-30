#![allow(dead_code)]

/// Персональний асистент привітання та швидкого старту людини
pub struct HumanWelcomeAssistant;

impl HumanWelcomeAssistant {
    /// Повертає підказку швидкого старту для користувача
    pub fn get_quick_tip(step: usize) -> &'static str {
        match step % 3 {
            0 => "WELCOME TO HUMSYS V20: HUMAN CHAMELEON SYSTEM!",
            1 => "TIP: USE ARROWS OR [RMB] TO SWITCH WIN / LIN / AND",
            _ => "TIP: TYPE 'PLAY', 'WORK' OR 'LOCK' + ENTER IN CONSOLE",
        }
    }
}
