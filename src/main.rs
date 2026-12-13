#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]
#![windows_subsystem = "windows"]

#[cfg(not(test))]
#[allow(unsafe_code)]
#[link(name = "kernel32")]
unsafe extern "system" {
    safe fn ExitProcess(code: u32) -> !;
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    ExitProcess(1)
}

#[cfg(not(test))]
#[allow(unsafe_code)]
// SAFETY: This binary supplies the sole MSVC entry point and never returns to the loader.
#[unsafe(export_name = "mainCRTStartup")]
pub extern "system" fn start() -> ! {
    ExitProcess(no_sleep::run())
}
