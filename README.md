# 🦎 HumSys OSforOS — Operating System for Operating Systems

![Build Status](https://github.com)
![Edition](https://shields.io)
![Modules](https://shields.io)
![Language](https://shields.io)

**HumSys OSforOS** (*Human Chameleon System — Operating System for Operating Systems*) — це ексклюзивна модульна операційна система нового покоління, написана повністю мовою **Rust** (`#![no_std]`) для прямого запуску поверх UEFI/BIOS.

**HumSys OSforOS** створена для людини: вона зустрічає власника графічним екраном завантаження, підтримує **плаваючі вікна (перетягування, зміну розміру, згортання та розгортання будь-якої ОС на весь екран як Головного робочого столу)**, використовує **подвійну буферизацію без блимання**, контекстне меню правої кнопки миші (`RMB`), окремі утиліти (*Диски*, *Браузер бібліотек*, *Консоль*, *Поради*) та поєднує середовища **Windows (PE)**, **Linux (ELF)** та **Android (DEX)** поверх єдиного мікроядра.

---

## ✨ Ключові можливості інтерфейсу та ядра

* **Графічний екран завантаження (`BootSplashScreen`):** фірмова заставка `HUMSYS OSFOROS` із плавною шкалою ініціалізації модулів ще до старту робочого столу.
* **Нульове блимання (`Offscreen Double Buffering`):** кожен кадр збирається в пам'яті та виводиться на екран одним атомарним викликом `BltOp::BufferToVideo`.
* **Вільні вікна (`Floating Windows`):**
  * Перетягування вікон за заголовок лівою кнопкою миші.
  * Зміна розміру вікна за правий нижній кут.
  * Три кнопки керування у заголовку кожного вікна: **`_`** (згорнути на панель), **`+`** (розтягнути/зменшити), **`*`** (зробити обрану ОС Головним робочим столом на весь екран).
* **Особисті та спільна панелі керування:** кожне вікно має власну нижню панель (`[CONSOLE]`, `[DISKS]`, `[BROWSER]`, `[OS]`), а внизу екрана розташована головна панель керування з ярликами та згорнутими ОС (`[HOME]`, `[DISKS]`, `[BROWSER]`, `[CONSOLE]`, `[TIPS]`, `[WIN]`, `[LIN]`, `[AND]`).
* **Контекстне меню (`RMB`):** правий клік миші у будь-якій точці екрана відкриває швидке меню доступу до Консолі, Дисків, Браузера бібліотек, Усіх порад та відновлення вікон.
* **Абсолютна точність курсора:** нативна підтримка `EFI_ABSOLUTE_POINTER_PROTOCOL` (`usb-tablet` у QEMU та тачпади ноутбуків) із резервним `SimplePointer` та автоматичним масштабуванням під будь-який дисплей (`800×600` .. `4K`).
* **Безперервна робота:** апаратний Watchdog Timer UEFI автоматично вимикається при старті, виключаючи самовільні перезавантаження.

---

## 🏗️ Архітектура мікроядра (57 модулів у `src/`)

### 🖥️ Віконний простір, Графіка та Ввід
1. **`src/main.rs`** — точка входу UEFI, вимкнення таймера перезавантаження, запуск заставки та головний цикл подій.
2. **`src/boot_splash.rs`** — графічний екран запуску `HumSys OSforOS`.
3. **`src/desktop_apps.rs`** — керування вільними вікнами, режимом Головної ОС, контекстним меню `RMB` та службовими вікнами.
4. **`src/graphics.rs`, `src/font.rs` та `src/ui_widgets.rs`** — композитор із подвійною буферизацією, витончений шрифт 8×8, іконки ОС та шкали ресурсів.
5. **`src/touch_bridge.rs` та `src/gesture_pad.rs`** — гібридний драйвер вказівника (`EFI_ABSOLUTE_POINTER_PROTOCOL` + `SimplePointer`) та жестова навігація.
6. **`src/display_scaler.rs` та `src/multi_display.rs`** — адаптивне масштабування екрана (`800×600`..`4K`) та мульти-моніторна матриця.
7. **`src/eye_comfort.rs`** — денний та нічний фільтр захисту зору (*Night Warmth Blue-Light Shield*).
8. **`src/sys_console.rs`, `src/input.rs` та `src/welcome_tour.rs`** — віконна консоль намірів, контролер клавіатури та інтерактивний гід.

### 🧠 Інтелект, Автономія та Мімікрія
9. **`src/sovereign_core.rs` та `src/chameleon.rs`** — координатор 57 модулів (`Harmony Mode`) та двигун мімікрії «Хамелеон».
10. **`src/neural_command.rs` та `src/neural_accelerator.rs`** — розпізнавач намірів людини (`PLAY`, `WORK`, `LOCK`) та локальний ШІ-співпроцесор (`NPU`).
11. **`src/ai_predictor.rs`, `src/ai_watchdog.rs` та `src/macro_engine.rs`** — предиктивний оптимізатор, фоновий балансувальник RAM/IPC та двигун макросів.
12. **`src/workspaces.rs` та `src/focus_shield.rs`** — розумні робочі сцени та щит концентрації (*Do Not Disturb*).

### ⚙️ Ядро, Безпека, Мережа та Залізо
13. **`src/scanner.rs`, `src/loader.rs`, `src/fs.rs` та `src/gpt_storage.rs`** — розпізнавання `MZ/PE`, `ELF`, `DEX`, читання дисків та парсер розділів `GPT`.
14. **`src/vm_executor.rs`, `src/ipc.rs` та `src/syscalls.rs`** — ізольований процесор `x86_64`, шина `TurboTunnel` та перекладач системних викликів.
15. **`src/memory.rs`, `src/scheduler.rs` та `src/selftest.rs`** — пісочниці RAM, планувальник пріоритетів CPU та передстартова діагностика `POST`.
16. **`src/bio_auth.rs`, `src/crypto_vault.rs`, `src/snapshot_firewall.rs`, `src/crash_guard.rs` та `src/ota_updater.rs`** — біометрія власника, крипто-сейф, брандмауер, чорна скринька та оновлення `A/B`.
17. **`src/hw_provisioner.rs`, `src/drivers.rs`, `src/pkg_fetcher.rs` та `src/plugin_bus.rs`** — детектор `CPUID`, драйвери-примари, завантажувач бібліотек та плагіни `.hmod`.
18. **`src/tcp_stack.rs`, `src/bridge_services.rs`, `src/cloud_sync.rs` та `src/vfs_bridge.rs`** — стек `TCP/IP`, мережевий комутатор, спільний буфер обміну та єдина `VFS`.
19. **`src/usb_hotplug.rs`, `src/wireless_mesh.rs`, `src/gamepad_bridge.rs` та `src/audio_mixer.rs`** — `USB Hot-Plug`, `Wi-Fi Direct / BT`, міст геймпадів та аудіомікшер.
20. **`src/power_thermal.rs`, `src/battery_health.rs`, `src/sleep_state.rs`, `src/rtc_clock.rs`, `src/hardware_beep.rs` та `src/sound_themes.rs`** — термозахист, ліміт батареї 80%, гібридний сон, годинник `CMOS RTC` та синтезатор `PIT 8254`.

---

## 💻 Запуск `HumSys OSforOS` на ПК або в QEMU

1. Зайдіть у вкладку **[Actions](https://github.com)**, відкрийте останню зелену збірку та завантажте архів **`HumSys-OSforOS-UEFI`**.
2. Розпакуйте `hum_sys.efi` та перейменуйте його на **`BOOTX64.EFI`** у папку `esp/EFI/BOOT/`.

### Запуск у QEMU (Windows 10 / 11 із підтримкою курсора та звуку):
```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -drive if=pflash,format=raw,readonly=on,file="edk2-x86_64-code.fd" -m 512M -drive format=raw,file=fat:rw:esp -usb -device usb-tablet -audiodev dsound,id=snd0 -machine pcspk-audiodev=snd0
```

### Запуск на реальному ноутбуці / ПК з USB-флешки:
1. Відформатуйте флешку у **FAT32** та створіть шлях `EFI\BOOT\BOOTX64.EFI`.
2. У BIOS вимкніть **Secure Boot** та оберіть завантаження з флешки через Boot Menu.

---
*Автори ідеї, архітектури та реалізації: **humsys-Ua** та **Orion AI Architect**.*
