#![no_std]

#[cfg(not(all(target_os = "windows", target_arch = "x86_64", target_env = "msvc")))]
compile_error!("Build dengan target x86_64-pc-windows-msvc.");

mod icon;
#[allow(unsafe_code)]
mod native;
#[allow(unsafe_code)]
mod startup;
#[allow(unsafe_code)]
mod win;

use native::{Language, Window};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Toggle,
    Menu,
    Startup,
    SwitchLanguage,
    Restore,
    Exit,
    Ignore,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppError {
    Instance,
    Dpi,
    Window,
    Messages,
    Icon,
    Menu,
    EnablePower,
    DisablePower,
    StartupRead(i32),
    StartupWrite(i32),
    StartupPath,
    LanguageRead,
    LanguageWrite,
}

const LEFT_UP: isize = 0x202;
const RIGHT_UP: isize = 0x205;

/// Run the tray message loop on the process entry thread.
pub fn run() -> u32 {
    let mut language = Language::load().unwrap_or_else(|error| {
        Language::Indonesian.report(error);
        Language::Indonesian
    });
    let window = match Window::open() {
        Ok(Some(window)) => window,
        Ok(None) => return 0,
        Err(error) => {
            language.report(error);
            return 1;
        }
    };

    let is_active = native::set_power(true);
    if !is_active {
        language.report(AppError::EnablePower);
    }

    let result = run_tray(&window, is_active, &mut language);
    let is_released = native::set_power(false);
    let is_removed = window.remove_icon();
    if let Err(error) = result {
        language.report(error);
    }
    u32::from(result.is_err() || !is_released || !is_removed)
}

fn run_tray(window: &Window, mut is_active: bool, language: &mut Language) -> Result<(), AppError> {
    window.show_icon(*language, is_active, true)?;
    loop {
        match window.next_action()? {
            Action::Menu => window
                .menu(*language, is_active)
                .unwrap_or_else(|error| language.report(error)),
            Action::Toggle => match toggle_power(&mut is_active, native::set_power) {
                Ok(()) => window.show_icon(*language, is_active, false)?,
                Err(error) => language.report(error),
            },
            Action::Startup => startup::toggle().unwrap_or_else(|error| language.report(error)),
            Action::SwitchLanguage => match language.switch() {
                Ok(()) => window.show_icon(*language, is_active, false)?,
                Err(error) => language.report(error),
            },
            Action::Restore => window.show_icon(*language, is_active, true)?,
            Action::Exit => return Ok(()),
            Action::Ignore => {}
        }
    }
}

fn toggle_power(is_active: &mut bool, apply: impl FnOnce(bool) -> bool) -> Result<(), AppError> {
    if !apply(!*is_active) {
        return Err(if *is_active {
            AppError::DisablePower
        } else {
            AppError::EnablePower
        });
    }
    *is_active = !*is_active;
    Ok(())
}

fn tray_action(event: isize) -> Action {
    match event {
        LEFT_UP => Action::Toggle,
        RIGHT_UP => Action::Menu,
        0 => Action::Restore,
        _ => Action::Ignore,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_button_release_triggers_a_click() {
        assert_eq!(tray_action(0x202), Action::Toggle);
        assert_eq!(tray_action(0x205), Action::Menu);
        assert_eq!(tray_action(0x201), Action::Ignore);
        assert_eq!(tray_action(0x204), Action::Ignore);
        assert_eq!(tray_action(0), Action::Restore);
    }

    #[test]
    fn power_state_changes_only_on_success() {
        let mut is_active = true;
        assert_eq!(toggle_power(&mut is_active, |_| false), Err(AppError::DisablePower));
        assert!(is_active);
        assert!(toggle_power(&mut is_active, |requested| !requested).is_ok());
        assert_eq!(toggle_power(&mut is_active, |_| false), Err(AppError::EnablePower));
        assert!(!is_active);
        assert!(toggle_power(&mut is_active, |requested| requested).is_ok());
        assert!(is_active);
    }
}
