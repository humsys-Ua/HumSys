#![allow(dead_code)]

use crate::scanner::PhantomTarget;

/// Максимальний розмір даних у спільному буфері обміну між ОС (4 КБ)
const CLIPBOARD_MAX_BYTES: usize = 4096;

/// Крос-системний буфер обміну ядра Rust (Windows <-> Linux <-> Android)
pub struct CrossOsClipboard {
    buffer: [u8; CLIPBOARD_MAX_BYTES],
    data_len: usize,
    source_os: PhantomTarget,
}

impl CrossOsClipboard {
    pub const fn new() -> Self {
        Self {
            buffer: [0u8; CLIPBOARD_MAX_BYTES],
            data_len: 0,
            source_os: PhantomTarget::NativeRust,
        }
    }

    /// Копіює дані з будь-якої Примари у захищений буфер ядра
    pub fn copy_from_phantom(&mut self, source: PhantomTarget, data: &[u8]) -> bool {
        let len = data.len().min(CLIPBOARD_MAX_BYTES);
        self.buffer[..len].copy_from_slice(&data[..len]);
        self.data_len = len;
        self.source_os = source;
        true
    }

    /// Передає збережені дані іншій Примарі при вставці
    pub fn paste_to_phantom(&self) -> (&[u8], PhantomTarget) {
        (&self.buffer[..self.data_len], self.source_os)
    }
}

/// Пріоритет мережевих пакетів (QoS) для віртуального комутатора
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetTrafficClass {
    LowLatencyGaming, // Максимальний пріоритет (мінімальний пінг для онлайн-ігор)
    InteractiveWeb,   // Звичайний пріоритет (браузери, месенджери Android/Linux)
    BulkDownload,     // Фоновий пріоритет (завантаження великих файлів)
}

/// Віртуальний мережевий інтерфейс конкретної Примари
#[derive(Debug, Clone, Copy)]
pub struct VirtualNic {
    pub owner: PhantomTarget,
    pub virtual_ip_last_octet: u8, // Наприклад, 10.0.0.10, 10.0.0.11, 10.0.0.12
    pub qos_class: NetTrafficClass,
    pub packets_sent: u64,
}

/// Віртуальний мережевий комутатор (vSwitch) на рівні мікроядра Rust
pub struct VirtualNetSwitch {
    interfaces: [Option<VirtualNic>; 8],
}

impl VirtualNetSwitch {
    pub const fn new() -> Self {
        Self {
            interfaces: [None; 8],
        }
    }

    /// Підключає Примару до віртуальної мережі та видає їй ізольований локальний IP
    pub fn attach_phantom(
        &mut self,
        owner: PhantomTarget,
        qos_class: NetTrafficClass,
    ) -> Result<u8, &'static str> {
        for (idx, slot) in self.interfaces.iter_mut().enumerate() {
            if slot.is_none() {
                let ip_octet = 10 + (idx as u8);
                *slot = Some(VirtualNic {
                    owner,
                    virtual_ip_last_octet: ip_octet,
                    qos_class,
                    packets_sent: 0,
                });
                return Ok(ip_octet);
            }
        }
        Err("Усі порти віртуального комутатора зайняті")
    }

    /// Маршрутизує вихідний мережевий пакет від Примари до фізичної Wi-Fi/Ethernet карти
    pub fn route_packet(&mut self, owner: PhantomTarget) -> &'static str {
        for nic in self.interfaces.iter_mut().flatten() {
            if nic.owner == owner {
                nic.packets_sent += 1;
                return match nic.qos_class {
                    NetTrafficClass::LowLatencyGaming => "NET [GAMING QOS]: FAST-PATH UDP PACKET SENT",
                    NetTrafficClass::InteractiveWeb => "NET [STANDARD]: TCP/TLS PACKET ROUTED",
                    NetTrafficClass::BulkDownload => "NET [BACKGROUND]: THROTTLED PACKET SENT",
                };
            }
        }
        "NET ERROR: UNKNOWN INTERFACE"
    }
}
