# No-Sleep

No-Sleep is a Rust `no_std` Windows tray app that keeps the computer and display awake.

This repository uses SHA-256. For a fresh local repository, run `git init --object-format=sha256 -b main`. Verify with `git rev-parse --show-object-format` before pushing to `origin/main`.

After every app change, run `cargo build --release`, copy `target\release\no-sleep.exe` to `dist\no-sleep.exe`, and verify that the Start Menu shortcut points to `dist\no-sleep.exe`. If No-Sleep is running, exit it before copying and relaunch it from the shortcut afterward. Keep enabled autostart entries pointed at the same executable.
