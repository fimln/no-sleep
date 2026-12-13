<p align="center"><img src="assets/logo.png" width="96" alt="No-Sleep icon"></p>

<h1 align="center">No-Sleep</h1>

<p align="center">
  <img src="https://img.shields.io/badge/100%25-Rust-B7410E?style=flat-square&logo=rust&logoColor=white&labelColor=555555" alt="100% Rust">
  <img src="https://img.shields.io/badge/Windows-0078D4?style=flat-square" alt="Windows">
</p>

<p align="center">A tiny Windows tray app that keeps your PC and screen awake. 100% Rust, because of course it is. And just 13.5 KB, because why not?</p>

<p align="center">
  <strong><a href="https://github.com/fimln/no-sleep/releases/latest/download/no-sleep.exe">Download for Windows x64</a></strong>
</p>

## Usage

Run `no-sleep.exe`. Green means your PC stays awake. Red means your usual sleep settings apply. Click the tray icon to switch between the two. Right-click to switch between Indonesian and English, toggle startup at sign-in, or quit.

## Build

On Windows with Rust and the MSVC build tools installed, run `cargo build --locked --release`. You'll find `no-sleep.exe` in `target\release`.

## License

[MIT](LICENSE). Make it yours. Just keep the copyright and license notices with the code.
