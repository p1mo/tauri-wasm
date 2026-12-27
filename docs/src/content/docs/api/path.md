---
title: Path, DPI, and images
description: Base directories, pixel types, and image resources.
sidebar:
  order: 4
---

## Path

Feature: `path`.

Every well-known directory is `plugin:path|resolve_directory` with a `BaseDirectory` discriminant. The numbers match Tauri 2.13:

| Value | Directory |
| --- | --- |
| 1 | Audio |
| 2 | Cache |
| 3 | Config |
| 4 | Data |
| 5 | LocalData |
| 6 | Document |
| 7 | Download |
| 8 | Picture |
| 9 | Public |
| 10 | Video |
| 11 | Resource |
| 12 | Temp |
| 13–17 | AppConfig, AppData, AppLocalData, AppCache, AppLog |
| 18–23 | Desktop, Executable, Font, Home, Runtime, Template |

`resolve`, `join`, `normalize`, `dirname`, `extname`, `basename`, and `is_absolute` map to the same plugin. `sep()` and `delimiter()` read `internals.plugins.path`, which the path plugin installs. They are synchronous.

`resolve_resource` and `resolve_external_bin` resolve files bundled with the app.

`convert_file_src("/tmp/a.png", None)` asks internals for an `asset://` URL the webview can load. It does not hit `invoke`.

## DPI

Feature: `dpi`. These types do not call Tauri. They only serialize.

`LogicalSize` and `PhysicalSize` convert with a scale factor. `round` matches the JavaScript `roundToPixel` used by Tauri 2.13. `Size` and `Position` are externally tagged enums (`Logical` / `Physical`) because that is the shape the IPC serializer expects, not a bare `{ width, height }`.

## Image

Feature: `image`.

```rust
use tauri_wasm_rs::api::image::Image;

let image = Image::from_path("icon.png").await?;
let rgba = image.rgba().await?;
let size = image.size().await?;
image.close().await?;
```

`Image::new` takes RGBA bytes plus width and height (`plugin:image|new`). `from_bytes` and `from_path` are the other constructors. The returned value is a resource id. `close` releases it.
