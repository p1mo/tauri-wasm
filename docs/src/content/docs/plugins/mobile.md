---
title: Mobile plugins
description: Haptics, biometrics, barcode scanning, NFC, geolocation, clipboard, and deep links.
---

These compile everywhere. The commands succeed only where the plugin is registered. NFC, biometrics, and the barcode scanner need a device.

## Haptics

`vibrate(duration_ms)`, `impact_feedback("medium")`, `notification_feedback("success")`, `selection_feedback()`.

## Biometric

`check_status`, `authenticate(reason, options)`, `biometric_cipher(reason, options)`. `options` is free-form JSON for the plugin's extra fields.

## Barcode scanner

```rust
use tauri_wasm_rs::plugin::barcode_scanner;

let code = barcode_scanner::scan(None).await?;
barcode_scanner::cancel().await?;
```

`check_permissions` and `request_permissions` use the shared permission commands. `open_app_settings` jumps to the system page when the permission is denied.

## NFC

```rust
use tauri_wasm_rs::plugin::nfc::{self, Record, ScanKind, ScanOptions, TypeNameFormat};

if nfc::is_available().await? {
    nfc::scan(&ScanKind::Tag(Default::default()), &ScanOptions::default()).await?;
    nfc::write(&[Record {
        format: TypeNameFormat::NfcWellKnown,
        kind: nfc::RTD_TEXT.to_vec(),
        id: vec![],
        payload: b"hi".to_vec(),
    }], None).await?;
}
```

`is_available` reads `{ "available": bool }`. `ScanKind` is `Tag` or `Ndef`, each with a `TagFilter`.

## Geolocation

```rust
use tauri_wasm_rs::plugin::geolocation::{self, PositionOptions};

let fix = geolocation::get_current_position(Some(&PositionOptions {
    enable_high_accuracy: true,
    timeout: 10_000,
    maximum_age: 0,
})).await?;
```

`watch_position` returns a `Watcher`. Call `clear` to stop it. Dropping the watcher does not. Permission state is `granted`, `denied`, `prompt`, or `prompt-with-rationale` for both `location` and `coarse_location`.

## Clipboard

`write_text`, `read_text`, `write_image` / `read_image` (image resource ids), `write_html`, `write_secret`, `clear`.

## Deep link

```rust
use tauri_wasm_rs::plugin::deep_link;

deep_link::register("demo").await?;
let _urls = deep_link::get_current().await?;
let _unlisten = deep_link::on_open_url(|event| {
    let _urls = event.payload;
}).await?;
```

`on_open_url` listens for `deep-link://new-url`. That is why the `deep-link` feature enables `event`. `get_current` is the URLs that launched the app.
