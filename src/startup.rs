use crate::{AppError, win::*};

pub fn toggle() -> Result<(), AppError> {
    if is_enabled()? {
        // SAFETY: Both registry names are static, terminated UTF-16 strings.
        return status(unsafe { RegDeleteKeyValueW(HKCU, RUN, ENTRY) });
    }

    let mut command = [0u16; 261];
    let path = command.get_mut(1..260).ok_or(AppError::StartupPath)?;
    // SAFETY: The output slice has exactly the capacity passed in UTF-16 units.
    let len = unsafe { GetModuleFileNameW(0, path.as_mut_ptr(), path.len() as u32) };
    let bytes = quote_path(&mut command, len)?;

    // SAFETY: The quoted command includes a terminator and remains live throughout the write.
    status(unsafe { RegSetKeyValueW(HKCU, RUN, ENTRY, 1, command.as_ptr(), bytes) })
}

pub fn is_enabled() -> Result<bool, AppError> {
    // SAFETY: Both names are terminated. A presence query needs no output buffers.
    let result = unsafe { RegGetValueW(HKCU, RUN, ENTRY, 2, 0, core::ptr::null_mut(), core::ptr::null_mut()) };
    registry_state(result)
}

fn registry_state(code: i32) -> Result<bool, AppError> {
    match code {
        0 => Ok(true),
        2 => Ok(false),
        _ => Err(AppError::StartupRead(code)),
    }
}

fn status(code: i32) -> Result<(), AppError> {
    (code == 0).then_some(()).ok_or(AppError::StartupWrite(code))
}

fn quote_path(command: &mut [u16; 261], len: u32) -> Result<u32, AppError> {
    if !(1..=258).contains(&len) {
        return Err(AppError::StartupPath);
    }
    *command.first_mut().ok_or(AppError::StartupPath)? = 34;
    command
        .get_mut(len as usize + 1..len as usize + 3)
        .ok_or(AppError::StartupPath)?
        .copy_from_slice(&[34, 0]);
    Ok((len + 3) * 2)
}

const RUN: *const u16 = wide(b"Software\\Microsoft\\Windows\\CurrentVersion\\Run\0").as_ptr();
const ENTRY: *const u16 = wide(b"No-Sleep\0").as_ptr();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_errors_are_distinct_from_missing_entries() {
        assert_eq!(registry_state(0), Ok(true));
        assert_eq!(registry_state(2), Ok(false));
        assert_eq!(registry_state(5), Err(AppError::StartupRead(5)));
        assert_eq!(status(5), Err(AppError::StartupWrite(5)));
    }

    #[test]
    fn startup_command_is_quoted_and_terminated() -> Result<(), AppError> {
        let mut command = [0u16; 261];
        command
            .get_mut(1..4)
            .ok_or(AppError::StartupPath)?
            .copy_from_slice(&wide(b"a b"));
        assert_eq!(quote_path(&mut command, 3)?, 12);
        assert_eq!(command.get(..6), Some(wide(b"\"a b\"\0").as_slice()));
        assert_eq!(quote_path(&mut command, 258)?, 522);
        assert!(quote_path(&mut command, 259).is_err());
        assert!(quote_path(&mut command, 0).is_err());
        Ok(())
    }
}
