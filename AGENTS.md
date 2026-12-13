# No-Sleep

No-Sleep is a Rust `no_std` Windows tray app that keeps the computer and display awake.

This repository uses SHA-256. For a fresh local repository, run `git init --object-format=sha256 -b main`. Verify with `git rev-parse --show-object-format` before pushing to `origin/main`.

After every app change, run `cargo build --release` and copy `target\release\no-sleep.exe` to `%LOCALAPPDATA%\Programs\No-Sleep\no-sleep.exe`. Verify that the hashes match and the Start Menu shortcut points to the installed executable.
