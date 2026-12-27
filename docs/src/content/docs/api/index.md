---
title: API
description: Every core module, the feature that enables it, and whether the real app tests it.
sidebar:
  label: Overview
  order: 0
---

Nothing is on by default. `all` enables every module on this page. `convert_file_src`, `is_tauri`, and the channel types live in the crate root and in [`core`](/api/core/).

| Module | Feature | Devices | e2e |
| --- | --- | --- | --- |
| [App](/api/app/) | `app` | Linux, macOS, Windows, Android, iOS | yes |
| [Core](/api/core/) | `core` | Linux, macOS, Windows, Android, iOS | yes |
| [DPI](/api/dpi/) | `dpi` | Linux, macOS, Windows | no |
| [Events](/api/events/) | `event` | Linux, macOS, Windows, Android, iOS | yes |
| [Image](/api/image/) | `image` | Linux, macOS, Windows, Android, iOS | yes |
| [Menu](/api/menu/) | `menu` | Linux, macOS, Windows | yes |
| [Mocks](/api/mocks/) | `mocks` | Tests only. Not a device. | no |
| [Path](/api/path/) | `path` | Linux, macOS, Windows, Android, iOS | yes |
| [Tray](/api/tray/) | `tray` | Linux, macOS, Windows | soft |
| [Webview](/api/webview/) | `webview` | Linux, macOS, Windows | yes |
| [Webview window](/api/webview-window/) | `webview-window` | Linux, macOS, Windows | no |
| [Window](/api/window/) | `window` | Linux, macOS, Windows | yes |
| [Console](/api/console/) | `always on` | Linux, macOS, Windows, Android, iOS | no |

`e2e` is the real Tauri app. `yes` must pass. `soft` is called and a failure does not fail the run. `no` is not called.
