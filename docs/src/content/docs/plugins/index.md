---
title: Plugin catalog
description: Every plugin feature, the platforms it targets, and the command prefix.
sidebar:
  order: 0
---

Enable a plugin only if the Tauri app registers it and the capability allows the commands. `plugin-all` exists for the test suite and for people who really did register everything. It is a large dependency graph of code you will ship to the webview.

`deep-link`, `log`, and `store` also turn on `event`.

| Feature | Module | Command prefix | Where it runs |
| --- | --- | --- | --- |
| `autostart` | `plugin::autostart` | `plugin:autostart` | Desktop |
| `barcode-scanner` | `plugin::barcode_scanner` | `plugin:barcode-scanner` | Mobile |
| `biometric` | `plugin::biometric` | `plugin:biometric` | Mobile |
| `cli` | `plugin::cli` | `plugin:cli` | Desktop |
| `clipboard-manager` | `plugin::clipboard_manager` | `plugin:clipboard-manager` | Desktop and mobile |
| `deep-link` | `plugin::deep_link` | `plugin:deep-link` | Desktop |
| `dialog` | `plugin::dialog` | `plugin:dialog` | Desktop |
| `fs` | `plugin::fs` | `plugin:fs` | Desktop and mobile |
| `geolocation` | `plugin::geolocation` | `plugin:geolocation` | Mobile (desktop resolves without a GPS fix) |
| `global-shortcut` | `plugin::global_shortcut` | `plugin:global-shortcut` | Desktop |
| `haptics` | `plugin::haptics` | `plugin:haptics` | Mobile |
| `http` | `plugin::http` | `plugin:http` | Desktop and mobile |
| `log` | `plugin::log` | `plugin:log` | Desktop and mobile |
| `nfc` | `plugin::nfc` | `plugin:nfc` | Mobile |
| `notification` | `plugin::notification` | `plugin:notification` | Desktop and mobile |
| `opener` | `plugin::opener` | `plugin:opener` | Desktop |
| `os` | `plugin::os` | `plugin:os` plus injected fields | Desktop and mobile |
| `positioner` | `plugin::positioner` | `plugin:positioner` | Desktop |
| `process` | `plugin::process` | `plugin:process` | Desktop and mobile |
| `shell` | `plugin::shell` | `plugin:shell` | Desktop |
| `sql` | `plugin::sql` | `plugin:sql` | Desktop and mobile |
| `store` | `plugin::store` | `plugin:store` | Desktop and mobile |
| `stronghold` | `plugin::stronghold` | `plugin:stronghold` | Desktop and mobile |
| `updater` | `plugin::updater` | `plugin:updater` | Desktop |
| `upload` | `plugin::upload` | `plugin:upload` | Desktop and mobile |
| `websocket` | `plugin::websocket` | `plugin:websocket` | Desktop and mobile |
| `window-state` | `plugin::window_state` | `plugin:window-state` | Desktop |

`authenticator` is not here. It was removed from plugins-workspace.

The pages after this one show the calls you will actually write. The [end-to-end test](/testing/) invokes every function in this table.
