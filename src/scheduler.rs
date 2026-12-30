#![allow(dead_code)]

use crate::scanner::PhantomTarget;

/// Рівні пріоритету виконання задач на процесорі (CPU)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskPriority {
    SystemCore,     // Найвищий пріоритет (ядро HumSys, обробка клавіатури та графіки)
    GamingTurbo,    // Високий пріоритет (3D-ігри у Швидкісному тунелі)
    StandardApp,    // Звичайний пріоритет (браузери, редактори, утиліти)
    BackgroundSafe, // Фоновий пріоритет (служби та сервіси)
}

/// Стан потоку конкретної Примари
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Ready,   // Готовий до виконання
    Running, // Зараз займає ядро процесора
    Yielded, // Добровільно віддав квант часу (очікує відповідь від заліза)
}

/// Контекст задачі (Task Control Block) у планувальнику HumSys
#[derive(Debug, Clone, Copy)]
pub struct PhantomTask {
    pub task_id: usize,
    pub owner: PhantomTarget,
    pub priority: TaskPriority,
    pub time_slice_ms: u32, // Виділений квант часу CPU в мілісекундах
    pub total_ticks: u64,   // Лічильник відпрацьованих циклів
    pub state: TaskState,
}

/// Багатозадачний планувальник мікроядра (Round-Robin із пріоритетами)
pub struct TaskScheduler {
    tasks: [Option<PhantomTask>; 16],
    current_index: usize,
}

impl TaskScheduler {
    pub const fn new() -> Self {
        Self {
            tasks: [None; 16],
            current_index: 0,
        }
    }

    /// Реєструє нову задачу Примари та автоматично призначає їй квант часу CPU
    pub fn spawn_task(
        &mut self,
        owner: PhantomTarget,
        priority: TaskPriority,
    ) -> Result<usize, &'static str> {
        let time_slice_ms = match priority {
            TaskPriority::SystemCore => 5,
            TaskPriority::GamingTurbo => 16, // Повний кадр 60 FPS без переривань
            TaskPriority::StandardApp => 8,
            TaskPriority::BackgroundSafe => 4,
        };

        for (idx, slot) in self.tasks.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(PhantomTask {
                    task_id: idx,
                    owner,
                    priority,
                    time_slice_ms,
                    total_ticks: 0,
                    state: TaskState::Ready,
                });
                return Ok(idx);
            }
        }

        Err("Черга планувальника CPU заповнена")
    }

    /// Виконує один такт перемикання контексту між активними Примарами
    pub fn schedule_tick(&mut self) -> Option<PhantomTask> {
        let total = self.tasks.len();

        for offset in 0..total {
            let idx = (self.current_index + offset) % total;
            if let Some(Some(task)) = self.tasks.get_mut(idx) {
                if task.state != TaskState::Yielded {
                    task.state = TaskState::Running;
                    task.total_ticks += 1;
                    self.current_index = (idx + 1) % total;
                    return Some(*task);
                }
            }
        }

        None
    }

    /// Повертає загальну кількість відпрацьованих тактів усіх Примар
    pub fn total_system_ticks(&self) -> u64 {
        let mut sum = 0;
        for slot in self.tasks.iter().flatten() {
            sum += slot.total_ticks;
        }
        sum
    }
}
