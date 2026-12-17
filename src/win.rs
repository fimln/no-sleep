pub type Handle = isize;
pub type Str = *const core::ffi::c_char;
pub const HKCU: Handle = -2147483647;
pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIM_SETFOCUS: u32 = 3;

#[repr(C)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
pub struct Message {
    pub hwnd: Handle,
    pub id: u32,
    pub wparam: usize,
    pub lparam: isize,
    time: u32,
    point: Point,
    private: u32,
}
#[repr(C)]
pub struct WindowClass {
    pub style: u32,
    pub proc: unsafe extern "system" fn(Handle, u32, usize, isize) -> isize,
    pub extra: [i32; 2],
    pub instance: Handle,
    pub icon: Handle,
    pub cursor: Handle,
    pub background: Handle,
    pub menu: Str,
    pub name: Str,
}
#[repr(C)]
pub struct NotifyIcon {
    pub size: u32,
    pub hwnd: Handle,
    pub id: u32,
    pub flags: u32,
    pub callback: u32,
    pub icon: Handle,
    pub tip: [u8; 128],
    state: u32,
    mask: u32,
    info: [u8; 256],
    version: u32,
    title: [u8; 64],
    info_flags: u32,
    guid: [u32; 4],
    balloon: Handle,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn CreateMutexA(attrs: usize, owner: i32, name: Str) -> Handle;
    pub safe fn GetLastError() -> u32;
    pub fn GetModuleHandleA(name: Str) -> Handle;
    pub fn GetModuleFileNameW(module: Handle, path: *mut u16, size: u32) -> u32;
    pub safe fn SetThreadExecutionState(flags: u32) -> u32;
}
#[link(name = "shell32")]
unsafe extern "system" {
    pub fn Shell_NotifyIconA(action: u32, data: *const NotifyIcon) -> i32;
}
#[link(name = "advapi32")]
unsafe extern "system" {
    pub fn RegGetValueW(
        key: Handle,
        sub: *const u16,
        name: *const u16,
        flags: u32,
        kind: usize,
        data: *mut u16,
        size: *mut u32,
    ) -> i32;
    pub fn RegSetKeyValueW(
        key: Handle,
        sub: *const u16,
        name: *const u16,
        kind: u32,
        data: *const u16,
        size: u32,
    ) -> i32;
    pub fn RegDeleteKeyValueW(key: Handle, sub: *const u16, name: *const u16) -> i32;
}
#[link(name = "user32")]
unsafe extern "system" {
    pub safe fn SetProcessDpiAwarenessContext(context: Handle) -> i32;
    pub fn ChangeWindowMessageFilterEx(hwnd: Handle, msg: u32, action: u32, info: usize) -> i32;
    pub fn FindWindowA(class: Str, title: Str) -> Handle;
    pub fn GetDpiForWindow(hwnd: Handle) -> u32;
    pub safe fn GetSystemMetricsForDpi(index: i32, dpi: u32) -> i32;
    pub fn RegisterClassA(class: *const WindowClass) -> u16;
    pub fn CreateWindowExA(
        ex: u32,
        class: Str,
        title: Str,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Handle,
        menu: Handle,
        instance: Handle,
        param: usize,
    ) -> Handle;
    pub fn RegisterWindowMessageA(name: Str) -> u32;
    pub fn DefWindowProcA(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize;
    pub fn GetMessageA(msg: *mut Message, hwnd: Handle, min: u32, max: u32) -> i32;
    pub fn DispatchMessageA(msg: *const Message) -> isize;
    pub fn PostMessageA(hwnd: Handle, msg: u32, w: usize, l: isize) -> i32;
    pub fn CreateIcon(instance: Handle, w: i32, h: i32, planes: u8, bits: u8, and: *const u8, xor: *const u8)
    -> Handle;
    pub fn DestroyIcon(icon: Handle) -> i32;
    pub safe fn CreatePopupMenu() -> Handle;
    pub fn AppendMenuA(menu: Handle, flags: u32, id: usize, label: Str) -> i32;
    pub fn GetCursorPos(point: *mut Point) -> i32;
    pub fn SetForegroundWindow(hwnd: Handle) -> i32;
    pub safe fn GetForegroundWindow() -> Handle;
    pub fn TrackPopupMenu(menu: Handle, flags: u32, x: i32, y: i32, reserved: i32, hwnd: Handle, rect: usize) -> i32;
    pub fn DestroyMenu(menu: Handle) -> i32;
    pub fn MessageBoxW(hwnd: Handle, text: *const u16, caption: *const u16, flags: u32) -> i32;
    pub safe fn MessageBeep(kind: u32) -> i32;
    pub safe fn PostQuitMessage(code: i32);
}

#[link(name = "vcruntime")]
#[link(name = "ucrt")]
unsafe extern "C" {}

pub const fn wide<const N: usize>(s: &[u8; N]) -> [u16; N] {
    let mut out = [0; N];
    let mut input = s.as_slice();
    let mut output = out.as_mut_slice();
    while let (Some((byte, rest)), Some((unit, remaining))) = (input.split_first(), output.split_first_mut()) {
        *unit = *byte as u16;
        input = rest;
        output = remaining;
    }
    out
}
