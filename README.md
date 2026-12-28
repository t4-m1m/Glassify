# Glassify

**A native frosted-glass taskbar for Windows 11.**

Glassify is an independent rebrand and continuation built from the MIT-licensed PuwBar architecture. It keeps the native Windows taskbar interactions while providing floating glass styling and a native settings window.

## Features

- Seven taskbar styles: floating frosted glass, clear glass, reflection, flat frosted glass, transparent, Windows 11, and Liquid Glass.
- Native Windows 11 taskbar integration and restore-on-exit behavior.
- Glass effects for Start, Search, Quick Settings, notifications, calendar, jump lists, tooltips, and window previews.
- Native Direct2D / DirectWrite settings window.
- Taskbar and popup tint / blur controls.
- Tray integration, widget controls, language selection, and Windows startup preference.
- Native C++ tap embedded into the Rust executable; the tap is built with the static MSVC runtime (/MT), so it does not require a separately installed Visual C++ runtime DLL.
- No dependency on SteamFix64.dll.

## Requirements

- Windows 11 x64.
- Visual Studio 2022 C++ x64 build tools and Windows SDK for source builds.
- Rust stable (MSVC toolchain).

## Build from source

Open a Developer PowerShell for VS 2022:

```powershell
rustup default stable-x86_64-pc-windows-msvc
cargo test --workspace
cargo build --release --bin glassify
```

The build compiles the embedded native tap and Direct3D shaders. The GitHub Actions workflow builds a Windows x64 executable and publishes it as a downloadable artifact.

## Safety

Glassify does not replace Windows system files. It applies its taskbar integration at runtime and restores the native taskbar when exited. If anything goes wrong, end Glassify from Task Manager or sign out and back in to restart Explorer.

## License and attribution

Glassify is MIT licensed. Portions are derived from [PuwBar](https://github.com/erikpuw/puwbar), also MIT licensed; see [LICENSE](LICENSE).
