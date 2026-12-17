use core::{
    mem::{MaybeUninit, size_of, size_of_val, zeroed},
    ptr::null,
    sync::atomic::{AtomicU32, Ordering},
};

use crate::{Action, AppError, LEFT_UP, RIGHT_UP, icon, startup, tray_action, win::*};

pub struct Window(Handle);

const TRAY: u32 = 0x8001;
const ACTION: u32 = TRAY + 1;
const MENU_ACTION: u32 = ACTION + 1;
const WM_COMMAND: u32 = 0x111;
const NAME: Str = c"No-Sleep".as_ptr();
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

impl Window {
    pub fn open() -> Result<Option<Self>, AppError> {
        // SAFETY: The name is static and terminated. The mutex lives until process exit.
        let mutex = unsafe { CreateMutexA(0, 0, c"Local\\No-Sleep.Tray".as_ptr()) };
        if mutex == 0 {
            return Err(AppError::Instance);
        }
        if GetLastError() == 183 {
            return Ok(None);
        }

        if SetProcessDpiAwarenessContext(-4) == 0 {
            return Err(AppError::Dpi);
        }
        // SAFETY: Null selects this executable. The message name is a static C string.
        let (instance, taskbar) = unsafe {
            (
                GetModuleHandleA(null()),
                RegisterWindowMessageA(c"TaskbarCreated".as_ptr()),
            )
        };
        if instance == 0 || taskbar == 0 {
            return Err(AppError::Window);
        }
        TASKBAR_CREATED.store(taskbar, Ordering::Relaxed);

        let class = WindowClass {
            style: 0,
            proc: window_proc,
            extra: [0; 2],
            instance,
            icon: 0,
            cursor: 0,
            background: 0,
            menu: null(),
            name: NAME,
        };
        // SAFETY: The callback and class name have static lifetimes. No creation parameter is required.
        let hwnd = unsafe {
            if RegisterClassA(&class) == 0 {
                return Err(AppError::Window);
            }
            CreateWindowExA(0, NAME, NAME, 0, 0, 0, 0, 0, 0, 0, instance, 0)
        };
        if hwnd == 0 {
            return Err(AppError::Window);
        }

        // SAFETY: This thread owns hwnd. Explorer needs these two messages even when launched elevated.
        let is_allowed = unsafe {
            ChangeWindowMessageFilterEx(hwnd, TRAY, 1, 0) != 0 && ChangeWindowMessageFilterEx(hwnd, taskbar, 1, 0) != 0
        };
        is_allowed.then_some(Some(Self(hwnd))).ok_or(AppError::Window)
    }

    pub fn next_action(&self) -> Result<Action, AppError> {
        // SAFETY: MSG contains only integers and is filled by GetMessageA before dispatch.
        let mut msg: Message = unsafe { zeroed() };
        loop {
            // SAFETY: The writable MSG lives through retrieval and dispatch on this thread.
            match unsafe { GetMessageA(&mut msg, 0, 0, 0) } {
                -1 => return Err(AppError::Messages),
                0 if msg.wparam == 0 => return Ok(Action::Exit),
                0 => return Err(AppError::Messages),
                _ if msg.id == MENU_ACTION && msg.hwnd == self.0 => return Ok(menu_action(msg.lparam)),
                _ if msg.id == ACTION && msg.hwnd == self.0 => return Ok(tray_action(msg.lparam)),
                _ => {
                    // SAFETY: Only unmodified messages retrieved from this thread are dispatched.
                    unsafe {
                        DispatchMessageA(&msg);
                    }
                }
            }
        }
    }

    pub fn show_icon(&self, language: Language, is_active: bool, should_restore: bool) -> Result<(), AppError> {
        let mut data = self.notification();
        data.flags = 7;
        data.callback = TRAY;
        data.icon = create_icon(is_active)?;
        let tip: &[u8] = match (language, is_active) {
            (Language::Indonesian, true) => b"No-Sleep aktif",
            (Language::Indonesian, false) => b"No-Sleep nonaktif",
            (Language::English, true) => b"No-Sleep is on",
            (Language::English, false) => b"No-Sleep is off",
        };
        for (dest, byte) in data.tip.iter_mut().zip(tip) {
            *dest = *byte;
        }

        let (first, retry) = if should_restore {
            (NIM_ADD, NIM_MODIFY)
        } else {
            (NIM_MODIFY, NIM_ADD)
        };
        // SAFETY: Shell copies the icon synchronously. The owned HICON is released exactly once.
        let is_success = unsafe {
            let is_shown = Shell_NotifyIconA(first, &data) != 0 || Shell_NotifyIconA(retry, &data) != 0;
            DestroyIcon(data.icon) != 0 && is_shown
        };
        is_success.then_some(()).ok_or(AppError::Icon)
    }

    pub fn remove_icon(&self) -> bool {
        // SAFETY: Deletion uses only the initialized window and icon identifiers.
        unsafe { Shell_NotifyIconA(NIM_DELETE, &self.notification()) != 0 }
    }

    pub fn menu(&self, language: Language, is_active: bool) -> Result<(), AppError> {
        let startup_flags = match startup::is_enabled() {
            Ok(true) => 8,
            Ok(false) => 0,
            Err(error) => {
                language.report(error);
                1
            }
        };
        let (label, startup, switch, exit) = match language {
            Language::Indonesian => (
                if is_active {
                    c"Matikan No-Sleep"
                } else {
                    c"Hidupkan No-Sleep"
                },
                c"Jalankan otomatis ketika startup",
                c"Switch to English",
                c"Keluar",
            ),
            Language::English => (
                if is_active {
                    c"Turn off No-Sleep"
                } else {
                    c"Turn on No-Sleep"
                },
                c"Start with Windows",
                c"Ganti ke Bahasa Indonesia",
                c"Exit",
            ),
        };
        let menu = CreatePopupMenu();
        if menu == 0 {
            return Err(AppError::Menu);
        }

        let mut point = Point { x: 0, y: 0 };
        // SAFETY: Menu labels are NUL-terminated static strings and point is a writable POINT.
        let is_ready = unsafe {
            AppendMenuA(menu, 0, 1, label.as_ptr()) != 0
                && AppendMenuA(menu, startup_flags, 2, startup.as_ptr()) != 0
                && AppendMenuA(menu, 0, 4, switch.as_ptr()) != 0
                && AppendMenuA(menu, 0, 3, exit.as_ptr()) != 0
                && GetCursorPos(&mut point) != 0
                && SetForegroundWindow(self.0) != 0
        };
        let result = if is_ready {
            // SAFETY: Both handles belong to this thread and remain live until the popup closes.
            let is_displayed = unsafe { TrackPopupMenu(menu, 0x2, point.x, point.y, 0, self.0, 0) };
            post(self.0, 0, 0);
            // SAFETY: Shell reads the initialized icon identifier synchronously.
            let focus_released = GetForegroundWindow() != self.0
                || unsafe { Shell_NotifyIconA(NIM_SETFOCUS, &self.notification()) } != 0;
            (is_displayed != 0 && focus_released)
                .then_some(())
                .ok_or(AppError::Menu)
        } else {
            Err(AppError::Menu)
        };

        // SAFETY: The popup is unshared and no longer tracking input.
        if unsafe { DestroyMenu(menu) } == 0 {
            return Err(AppError::Menu);
        }
        result
    }

    fn notification(&self) -> NotifyIcon {
        // SAFETY: NOTIFYICONDATAA contains only integer fields and byte arrays.
        let mut data: NotifyIcon = unsafe { zeroed() };
        data.size = size_of::<NotifyIcon>() as u32;
        data.hwnd = self.0;
        data.id = 1;
        data
    }
}

pub fn set_power(is_active: bool) -> bool {
    const CONTINUOUS: u32 = 0x80000000;
    const SYSTEM_REQUIRED: u32 = 1;
    const DISPLAY_REQUIRED: u32 = 2;
    let flags = if is_active {
        CONTINUOUS | SYSTEM_REQUIRED | DISPLAY_REQUIRED
    } else {
        CONTINUOUS
    };
    SetThreadExecutionState(flags) != 0
}

#[derive(Clone, Copy)]
pub enum Language {
    Indonesian,
    English,
}

const SETTINGS: *const u16 = wide(b"Software\\No-Sleep\0").as_ptr();
const LANGUAGE: *const u16 = wide(b"Language\0").as_ptr();

impl Language {
    pub fn load() -> Result<Self, AppError> {
        let mut value = [0u16; 3];
        let mut bytes = size_of::<[u16; 3]>() as u32;
        // SAFETY: Both names are terminated and bytes describes the writable UTF-16 buffer.
        match unsafe { RegGetValueW(HKCU, SETTINGS, LANGUAGE, 2, 0, value.as_mut_ptr(), &mut bytes) } {
            0 if value == wide(b"en\0") => Ok(Self::English),
            0 if value == wide(b"id\0") => Ok(Self::Indonesian),
            2 => Ok(Self::Indonesian),
            _ => Err(AppError::LanguageRead),
        }
    }

    pub fn switch(&mut self) -> Result<(), AppError> {
        let (next, code) = match self {
            Self::Indonesian => (Self::English, wide(b"en\0")),
            Self::English => (Self::Indonesian, wide(b"id\0")),
        };
        // SAFETY: Names and code are terminated UTF-16 strings valid throughout the write.
        if unsafe { RegSetKeyValueW(HKCU, SETTINGS, LANGUAGE, 1, code.as_ptr(), size_of_val(&code) as u32) } != 0 {
            return Err(AppError::LanguageWrite);
        }
        *self = next;
        Ok(())
    }

    pub fn report(self, error: AppError) {
        let (id, en) = match error {
            AppError::Instance => (
                "Windows gagal memeriksa apakah No-Sleep sudah berjalan.",
                "Windows could not check whether No-Sleep is already running.",
            ),
            AppError::Dpi => (
                "No-Sleep gagal menyesuaikan skala tampilan.",
                "No-Sleep could not adjust to the display scale.",
            ),
            AppError::Window => (
                "No-Sleep gagal membuat jendela untuk ikon tray.",
                "No-Sleep could not create the tray icon window.",
            ),
            AppError::Messages => (
                "No-Sleep berhenti karena gagal menerima pesan Windows.",
                "No-Sleep stopped because it could not receive Windows messages.",
            ),
            AppError::Icon => (
                "No-Sleep berhenti karena ikon tray gagal ditampilkan.",
                "No-Sleep stopped because the tray icon could not be displayed.",
            ),
            AppError::EnablePower => (
                "No-Sleep gagal mencegah komputer masuk ke mode tidur.",
                "No-Sleep could not keep your PC awake.",
            ),
            AppError::DisablePower => (
                "No-Sleep gagal dinonaktifkan. Coba lagi atau pilih Keluar.",
                "No-Sleep could not turn off. Try again or choose Exit.",
            ),
            AppError::StartupRead(_) => (
                "No-Sleep gagal membaca pengaturan startup.",
                "No-Sleep could not read the startup setting.",
            ),
            AppError::StartupWrite(_) => (
                "No-Sleep gagal mengubah pengaturan startup.",
                "No-Sleep could not change the startup setting.",
            ),
            AppError::StartupPath => (
                "Lokasi aplikasi tidak dapat digunakan untuk startup.",
                "Windows cannot start No-Sleep at sign-in from this location.",
            ),
            AppError::LanguageRead => (
                "No-Sleep gagal membaca pilihan bahasa.",
                "No-Sleep could not read the language setting.",
            ),
            AppError::LanguageWrite => (
                "No-Sleep gagal menyimpan pilihan bahasa.",
                "No-Sleep could not save the language setting.",
            ),
            AppError::Menu => return alert(),
        };
        let message = match self {
            Self::Indonesian => id,
            Self::English => en,
        };
        let mut text = [0u16; 128];
        for (dest, unit) in text.iter_mut().take(127).zip(message.encode_utf16()) {
            *dest = unit;
        }
        let caption = wide(b"No-Sleep\0");
        // SAFETY: Both UTF-16 buffers are terminated and live until the dialog closes.
        if unsafe { MessageBoxW(0, text.as_ptr(), caption.as_ptr(), 0x10) } == 0 {
            alert();
        }
    }
}

fn alert() {
    if MessageBeep(0x10) == 0 {
        PostQuitMessage(1);
    }
}

fn menu_action(choice: isize) -> Action {
    match choice {
        1 => Action::Toggle,
        2 => Action::Startup,
        3 => Action::Exit,
        4 => Action::SwitchLanguage,
        _ => Action::Ignore,
    }
}

fn create_icon(is_active: bool) -> Result<Handle, AppError> {
    // SAFETY: The class name is terminated and the optional window name is null.
    let dpi = unsafe { GetDpiForWindow(FindWindowA(c"Shell_TrayWnd".as_ptr(), null())) };
    if dpi == 0 {
        return Err(AppError::Icon);
    }
    let metric = GetSystemMetricsForDpi(49, dpi);
    if metric <= 0 {
        return Err(AppError::Icon);
    }
    let size = metric.clamp(16, icon::MAX_SIZE as i32);
    let mut pixels = [MaybeUninit::<u32>::uninit(); icon::MAX_SIZE * icon::MAX_SIZE];
    icon::draw(&mut pixels, size as usize, is_active)?;

    // SAFETY: draw initializes size squared BGRA pixels. The mask fits 64 rows of 64 bits.
    // CreateIcon copies both buffers before returning.
    let handle = unsafe { CreateIcon(0, size, size, 1, 32, [0u8; 512].as_ptr(), pixels.as_ptr().cast()) };
    (handle != 0).then_some(handle).ok_or(AppError::Icon)
}

unsafe extern "system" fn window_proc(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize {
    if msg == TRAY {
        if w == 1 && matches!(l, LEFT_UP | RIGHT_UP) {
            post(hwnd, ACTION, l);
        }
        return 0;
    }
    if msg == WM_COMMAND && l == 0 {
        post(hwnd, MENU_ACTION, w as isize);
        return 0;
    }
    if msg == 0x10 {
        PostQuitMessage(0);
        return 0;
    }
    if msg >= 0xc000 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) {
        post(hwnd, ACTION, 0);
        return 0;
    }
    // SAFETY: The window procedure forwards the original Win32 callback arguments unchanged.
    unsafe { DefWindowProcA(hwnd, msg, w, l) }
}

fn post(hwnd: Handle, message: u32, event: isize) {
    // SAFETY: Only integer events are posted to the current window, never borrowed data.
    if unsafe { PostMessageA(hwnd, message, 0, event) } == 0 {
        alert();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_x64_layouts() {
        assert_eq!(size_of::<WindowClass>(), 72);
        assert_eq!(size_of::<NotifyIcon>(), 528);
        assert_eq!(size_of::<Message>(), 48);
    }

    #[test]
    fn only_known_menu_commands_trigger_actions() {
        assert_eq!(menu_action(0), Action::Ignore);
        assert_eq!(menu_action(1), Action::Toggle);
        assert_eq!(menu_action(2), Action::Startup);
        assert_eq!(menu_action(3), Action::Exit);
        assert_eq!(menu_action(4), Action::SwitchLanguage);
        assert_eq!(menu_action(5), Action::Ignore);
    }
}

#[cfg(test)]
mod icon_tests {
    use super::*;

    #[test]
    fn icon_buffer_matches_dpi_and_state() -> Result<(), AppError> {
        for (size, is_active, color) in [(16, true, 0xff20d35b), (24, false, 0xffff3737), (64, true, 0xff20d35b)] {
            let mut pixels = [MaybeUninit::<u32>::uninit(); icon::MAX_SIZE * icon::MAX_SIZE];
            icon::draw(&mut pixels, size, is_active)?;
            let square = pixels.get(..size * size).ok_or(AppError::Icon)?;
            // SAFETY: A successful draw writes exactly size rows of size pixels.
            let initialized = unsafe { square.assume_init_ref() };
            assert!(initialized.contains(&color));
            assert_eq!(initialized.first(), Some(&0));
        }
        let mut pixels = [MaybeUninit::uninit(); icon::MAX_SIZE * icon::MAX_SIZE];
        assert!(icon::draw(&mut pixels, 0, true).is_err());
        assert!(icon::draw(&mut pixels, 65, true).is_err());
        Ok(())
    }
}
