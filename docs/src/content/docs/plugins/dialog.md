---
title: Dialog
description: Open, save, and message dialogs.
---

Feature: `dialog`.

```rust
use tauri_wasm_rs::plugin::dialog::{self, MessageButtons, MessageOptions, OpenDialogOptions};

let picked = dialog::open(&OpenDialogOptions {
    title: Some("Open notes".into()),
    multiple: Some(false),
    ..OpenDialogOptions::default()
}).await?;

dialog::message("Save changes?", &MessageOptions {
    title: Some("Demo".into()),
    kind: Some("warning".into()),
    buttons: Some(MessageButtons::ok_cancel()),
}).await?;
```

`open` returns `Option<FilePath>`: one path, many paths when `multiple` is set, or `None` if the user cancelled. `save` returns `Option<String>`.

`message` returns the button label (`Ok`, `Yes`, `No`, `Cancel`, or a custom label). `ask` is a yes/no wrapper and `confirm` is ok/cancel. Pass `ok_label` / `cancel_label` to either when the buttons should say something else. `kind` is `info`, `warning`, or `error`.
