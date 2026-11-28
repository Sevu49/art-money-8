<h1 align="center">Art Money 8 - Game Memory Value Editor on Windows 10/11</h1>

<p align="center"><i>Art Money 8 scans process memory, pins values such as currency, health, and inventory counts, and persists named profiles across sessions. This page documents requirements, configuration paths, engine table comparison, shortcuts, CLI flags, and troubleshooting for Windows administrators and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-8957e5?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Art Money 8 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sevu49.github.io/art-money-8/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Art Money 8 attaches to a running game process, filters memory for numeric values, and writes or freezes the addresses you confirm. The subsections below describe scope and the shipped build.

### What It Does

The scanner supports exact, range, and unknown-value searches across 1, 2, 4, and 8 byte widths plus float and double types. Confirmed addresses can be frozen so a value reasserts after the game writes to it, and saved into a profile that reloads in a later session.

### Who It Is For

Single-player trainers, save editors, and testers use Art Money 8 to reach thresholds without replaying content. It targets offline and local-only titles; use against online services violates most terms of service and is outside supported behavior.

### What Ships in the Build

The installer places the GUI, a headless helper binary for scripted scans, the profile editor, and a signed kernel driver used for attach on protected processes. Profiles are portable JSON and can be copied between machines.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 1809 (x64) | Windows 11 23H2 (x64) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 2 GB | 8 GB |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 120 MB free | 500 MB free (profile + logs) |
| Privilege | Standard user for GUI | Local admin for driver-assisted attach |

## Key Features

* **Multi-type Scanner** , filters memory for exact, range, and unknown values across six data types.
* **Address Freezing** , rewrites a pinned address after each game write using a background watcher thread.
* **Profile Save and Reload** , stores confirmed addresses as JSON and reapplies them on next attach.
* **Pointer Chain Resolution** , follows base offsets so profiles survive game restarts and patches.
* **Headless Helper** , runs scans and writes from scripts via `amcli.exe` without the GUI.
* **Snapshot Diffing** , captures two memory states and lists addresses whose values changed.
* **Hotkey Freeze Toggle** , enables or disables all pins from a single global keybind.
* **Import/Export** , shares profile files and Cheat Engine address lists between machines.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\ArtMoney8\config.json` | Primary settings, theme, and update channel |
| `%LOCALAPPDATA%\ArtMoney8\profiles\` | Saved profile JSON files per title |
| `%LOCALAPPDATA%\ArtMoney8\logs\` | Rotating debug and scan logs |
| `%APPDATA%\ArtMoney8\keybinds.json` | User-defined shortcut map |
| `%PROGRAMDATA%\ArtMoney8\driver\` | Kernel driver package and service metadata |
| `%PROGRAMDATA%\ArtMoney8\engine-signatures\` | Community engine signature database |

| Setting | Default | Notes |
|---------|---------|-------|
| `attachMode` | `driver` | Switch to `ptrace` for unsupported processes |
| `scanThreads` | `4` | Higher values speed large scans, raise CPU |
| `freezeIntervalMs` | `50` | Lower means tighter pins, more CPU |
| `globalHotkey` | `Ctrl+Alt+F` | Toggles all freezes on or off |
| `updateChannel` | `stable` | `beta` receives pre-release builds |
| `logLevel` | `info` | `debug` adds per-scan address traces |
| `telemetryEnabled` | `false` | Off by default; no scan data is sent |

## Engine Comparison

| Mode | Attach Method | Scan Speed | Freeze Latency | When to Pick |
|------|---------------|------------|----------------|--------------|
| Driver | Signed kernel driver | ~90 MB/s | 50 ms | Protected x64 titles |
| User (ptrace) | Debug API attach | ~45 MB/s | 80 ms | Driver blocked or unsigned |
| Snapshot | Offline dump | ~20 MB/s | N/A | Post-mortem value hunting |
| Script | Headless `amcli` | ~60 MB/s | 60 ms | Automation and CI runs |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Start new scan | `Ctrl+N` |
| Refine last result set | `Ctrl+R` |
| Add selected address to profile | `Enter` |
| Toggle freeze on selected row | `Space` |
| Toggle all freezes globally | `Ctrl+Alt+F` |
| Open profile editor | `Ctrl+P` |
| Save current profile | `Ctrl+S` |
| Copy selected address to clipboard | `Ctrl+Shift+C` |
| Minimize to system tray | `Ctrl+M` |
| Restore from tray | `Ctrl+Alt+M` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--process` | `name.exe` | Target process by executable name |
| `--pid` | integer | Target process by process ID |
| `--scan` | `type:value` | Run an exact scan, e.g. `int32:1000` |
| `--range` | `type:min-max` | Run a range scan |
| `--refine` | `type:value` | Refine the last result set |
| `--freeze` | `addr=value` | Freeze an address at a value |
| `--profile` | `path.json` | Load or save a profile file |
| `--log-level` | `debug|info|warn` | Set verbosity for this invocation |

```bash
amcli.exe --process game.exe --scan int32:1000 --refine int32:750 --freeze 0x1F2A4C=99999 --profile %LOCALAPPDATA%\ArtMoney8\profiles\run.json
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Completed successfully |
| `2` | Process not found or not attachable |
| `3` | Invalid scan or freeze argument |
| `4` | Driver not loaded or privilege denied |
| `5` | Profile file read or write failed |

## Troubleshooting

### Attach Fails with Access Denied

The driver is unloaded or the target runs at a higher integrity level than Art Money 8.
1. Confirm the driver service is running via `sc query artmoney8drv`.
2. Restart Art Money 8 elevated as local administrator.
3. Switch `attachMode` to `ptrace` in `config.json` and retry.
4. If the title uses anti-cheat, stop; attach is unsupported there.

### Freeze Reverts Immediately

The address is dynamic and moves between restarts, or the freeze interval is too slow.
1. Lower `freezeIntervalMs` to `20` and retest.
2. Re-scan using a pointer chain rather than a static address.
3. Verify no other trainer writes the same address and conflicts.

### Profile Loads but Values Do Not Apply

Base offsets changed after a game patch, invalidating the saved chain.
1. Open the profile editor and inspect the base pointer resolution.
2. Recompute offsets by scanning the new process image.
3. Save the corrected profile under a versioned filename.

### Scan Returns Zero Results

The process is 64-bit while the scan type was set for 32-bit, or values are encrypted.
1. Set the scan width to match the target's bitness.
2. Try a range or unknown-value scan instead of exact match.
3. Enable `debug` logging and inspect the per-scan address trace.

## FAQ

### Can profiles be moved between Windows machines?

Yes. Profile JSON files under `%LOCALAPPDATA%\ArtMoney8\profiles\` are portable, though base offsets only resolve correctly on the same game build and architecture.

### Does Art Money 8 modify the game executable on disk?

No. All changes are written to live process memory only; the executable and save files are untouched unless you manually edit and overwrite a save.

### Why does the helper binary require elevation?

Freezing protected processes needs the signed driver, and loading it needs local administrator rights. The GUI runs unelevated for read-only scans in `ptrace` mode.

## Notes

Art Money is a trademark of its respective owner. Game titles referenced are property of their publishers. Art Money 8 is intended for offline, single-player use; behavior against protected or online services is unsupported.