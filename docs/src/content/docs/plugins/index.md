---
title: Plugin catalog
description: Every plugin feature, where it runs, and whether the real app tests it.
sidebar:
  label: Overview
  order: 0
---

Enable a plugin only if the Tauri app registers it and the capability allows the commands. `plugin-all` turns every plugin on. `deep-link`, `log`, and `store` also turn on `event`.

| Plugin | Feature | Devices | e2e |
| --- | --- | --- | --- |
| [Autostart](/plugins/autostart/) | `autostart` | Linux, macOS, Windows | yes |
| [Barcode scanner](/plugins/barcode-scanner/) | `barcode-scanner` | Android, iOS | soft |
| [Biometric](/plugins/biometric/) | `biometric` | macOS, Android, iOS | soft |
| [CLI](/plugins/cli/) | `cli` | Linux, macOS, Windows | yes |
| [Clipboard](/plugins/clipboard-manager/) | `clipboard-manager` | Linux, macOS, Windows, Android, iOS | yes |
| [Deep link](/plugins/deep-link/) | `deep-link` | Linux, macOS, Windows, Android, iOS | yes |
| [Dialog](/plugins/dialog/) | `dialog` | Linux, macOS, Windows, Android, iOS | no |
| [Filesystem](/plugins/fs/) | `fs` | Linux, macOS, Windows, Android, iOS | yes |
| [Geolocation](/plugins/geolocation/) | `geolocation` | Linux, macOS, Windows, Android, iOS | yes |
| [Global shortcut](/plugins/global-shortcut/) | `global-shortcut` | Linux, macOS, Windows | yes |
| [Haptics](/plugins/haptics/) | `haptics` | Android, iOS | soft |
| [HTTP](/plugins/http/) | `http` | Linux, macOS, Windows, Android, iOS | yes |
| [Log](/plugins/log/) | `log` | Linux, macOS, Windows, Android, iOS | yes |
| [NFC](/plugins/nfc/) | `nfc` | Android, iOS | soft |
| [Notification](/plugins/notification/) | `notification` | Linux, macOS, Windows, Android, iOS | yes |
| [Opener](/plugins/opener/) | `opener` | Linux, macOS, Windows, Android, iOS | no |
| [OS](/plugins/os/) | `os` | Linux, macOS, Windows, Android, iOS | yes |
| [Positioner](/plugins/positioner/) | `positioner` | Linux, macOS, Windows | yes |
| [Process](/plugins/process/) | `process` | Linux, macOS, Windows, Android, iOS | no |
| [Shell](/plugins/shell/) | `shell` | Linux, macOS, Windows | yes |
| [SQL](/plugins/sql/) | `sql` | Linux, macOS, Windows, Android, iOS | yes |
| [Store](/plugins/store/) | `store` | Linux, macOS, Windows, Android, iOS | yes |
| [Stronghold](/plugins/stronghold/) | `stronghold` | Linux, macOS, Windows, Android, iOS | yes |
| [Updater](/plugins/updater/) | `updater` | Linux, macOS, Windows | soft |
| [Upload](/plugins/upload/) | `upload` | Linux, macOS, Windows, Android, iOS | yes |
| [WebSocket](/plugins/websocket/) | `websocket` | Linux, macOS, Windows, Android, iOS | yes |
| [Window state](/plugins/window-state/) | `window-state` | Linux, macOS, Windows | yes |

`e2e` is the real Tauri app. `yes` must pass. `soft` is called and a failure does not fail the run. `no` is not called. Dialogs and opener are registered in that app and not clicked.
