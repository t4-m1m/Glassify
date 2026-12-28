# Glassify

A lightweight, native Windows 11 glass taskbar enhancement.

Glassify is a separate project inspired by the visual direction and public feature set of [PuwBar](https://github.com/erikpuw/puwbar). It is not affiliated with the PuwBar author. The initial Glassify implementation is being developed independently and does not load or depend on `SteamFix64.dll`.

## Upstream investigation\n\nThe public PuwBar source embeds its own `puwbar_tap.dll` at build time and stages that DLL from the executable; the upstream code path does not reference `SteamFix64.dll`. Glassify therefore starts with a separate, no-injection overlay rather than carrying forward an unexplained third-party DLL dependency. See the upstream [build script](https://github.com/erikpuw/puwbar/blob/main/build.rs) and [tap implementation](https://github.com/erikpuw/puwbar/blob/main/src/tap.rs).\n\n## Project status

**Early development — not yet a feature-complete replacement.** The first milestone is a safe, reversible glass overlay prototype with no Explorer code injection. Subsequent milestones will add reliable taskbar geometry detection, settings, styles, multi-monitor support, tray integration and packaging.

## Requirements

- Windows 11 x64
- Rust stable (MSVC toolchain)
- Windows SDK

## Build

```powershell
cargo test --workspace
cargo build --release
```

## Safety and recovery

Glassify does not replace Windows system files. Its overlay is click-through and can be closed without changing Explorer. If the process exits, Windows' original taskbar remains available.

## License

Glassify's original code is licensed under MIT. See [LICENSE](LICENSE).

The project studies the publicly available PuwBar project for compatibility and feature inspiration. PuwBar is separately licensed; see its [repository](https://github.com/erikpuw/puwbar).
