---
title: Window
description: "The current window: title, scale factor, size, and monitors. set_title needs the core:window:allow-set-title capability."
sidebar:
  order: 12
---

The current window: title, scale factor, size, and monitors. `set_title` needs the `core:window:allow-set-title` capability.

Import `tauri_wasm_rs::api::window`. Feature `window`. Linux, macOS, Windows. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::api::window::Window;

let window = Window::get_current()?;
let scale = window.scale_factor().await?;
window.set_title("tauri-wasm").await?;
let _ = scale;
```

## Commands

- `plugin:window|get_all_windows`
- `plugin:window|create`
- `plugin:window|scale_factor`
- `plugin:window|inner_position`
- `plugin:window|outer_position`
- `plugin:window|inner_size`
- `plugin:window|outer_size`
- `plugin:window|is_fullscreen`
- `plugin:window|is_minimized`
- `plugin:window|is_maximized`
- `plugin:window|is_focused`
- `plugin:window|is_decorated`
- `plugin:window|is_resizable`
- `plugin:window|is_maximizable`
- `plugin:window|is_minimizable`
- `plugin:window|is_closable`
- `plugin:window|is_visible`
- `plugin:window|is_enabled`
- `plugin:window|title`
- `plugin:window|theme`
- `plugin:window|is_always_on_top`
- `plugin:window|activity_name`
- `plugin:window|scene_identifier`
- `plugin:window|center`
- `plugin:window|request_user_attention`
- `plugin:window|set_resizable`
- `plugin:window|set_enabled`
- `plugin:window|set_maximizable`
- `plugin:window|set_minimizable`
- `plugin:window|set_closable`
- `plugin:window|set_title`
- `plugin:window|maximize`
- `plugin:window|unmaximize`
- `plugin:window|toggle_maximize`
- `plugin:window|minimize`
- `plugin:window|unminimize`
- `plugin:window|show`
- `plugin:window|hide`
- `plugin:window|close`
- `plugin:window|destroy`
- `plugin:window|set_decorations`
- `plugin:window|set_shadow`
- `plugin:window|set_effects`
- `plugin:window|set_always_on_top`
- `plugin:window|set_always_on_bottom`
- `plugin:window|set_content_protected`
- `plugin:window|set_size`
- `plugin:window|set_min_size`
- `plugin:window|set_max_size`
- `plugin:window|set_size_constraints`
- `plugin:window|set_position`
- `plugin:window|set_fullscreen`
- `plugin:window|set_fullscreen_on_monitor`
- `plugin:window|set_simple_fullscreen`
- `plugin:window|set_focus`
- `plugin:window|set_focusable`
- `plugin:window|set_icon`
- `plugin:window|set_skip_taskbar`
- `plugin:window|set_cursor_grab`
- `plugin:window|set_cursor_visible`
- `plugin:window|set_cursor_icon`
- `plugin:window|set_background_color`
- `plugin:window|set_cursor_position`
- `plugin:window|set_ignore_cursor_events`
- `plugin:window|start_dragging`
- `plugin:window|start_resize_dragging`
- `plugin:window|set_badge_count`
- `plugin:window|set_badge_label`
- `plugin:window|set_overlay_icon`
- `plugin:window|set_progress_bar`
- `plugin:window|set_visible_on_all_workspaces`
- `plugin:window|set_title_bar_style`
- `plugin:window|set_theme`
- `plugin:window|current_monitor`
- `plugin:window|primary_monitor`
- `plugin:window|monitor_from_point`
- `plugin:window|available_monitors`
- `plugin:window|cursor_position`

## Functions

### `CloseRequested::prevent_default`

```rust
pub fn prevent_default(&self)
```

### `CloseRequested::is_prevented`

```rust
pub fn is_prevented(&self) -> bool
```

### `Window::from_label`

```rust
pub fn from_label(label: impl Into<String>) -> Self
```

### `Window::get_current`

```rust
pub fn get_current() -> crate::Result<Self>
```

### `Window::get_all`

```rust
pub async fn get_all() -> crate::Result<Vec<Self>>
```

### `Window::get_by_label`

```rust
pub async fn get_by_label(label: impl AsRef<str>) -> crate::Result<Option<Self>>
```

### `Window::get_focused`

```rust
pub async fn get_focused() -> crate::Result<Option<Self>>
```

### `Window::create`

Create a window and wait until the backend accepts it.

```rust
pub async fn create( label: impl Into<String>, mut options: WindowOptions, ) -> crate::Result<Self>
```

### `Window::listen`

```rust
pub async fn listen<T, F>(&self, event: impl AsRef<str>, handler: F) -> crate::Result<Unlisten> where T: serde::de::DeserializeOwned + 'static, F: FnMut(Event<T>) + 'static,
```

### `Window::emit`

```rust
pub async fn emit<T: Serialize>( &self, event: impl AsRef<str>, payload: &T, ) -> crate::Result<()>
```

### `Window::emit_to`

```rust
pub async fn emit_to<T: Serialize>( &self, target: impl Into<event::EmitTarget>, event: impl AsRef<str>, payload: &T, ) -> crate::Result<()>
```

### `Window::scale_factor`

```rust
pub async fn scale_factor(&self) -> crate::Result<f64>
```

### `Window::inner_position`

```rust
pub async fn inner_position(&self) -> crate::Result<PhysicalPosition>
```

### `Window::outer_position`

```rust
pub async fn outer_position(&self) -> crate::Result<PhysicalPosition>
```

### `Window::inner_size`

```rust
pub async fn inner_size(&self) -> crate::Result<PhysicalSize>
```

### `Window::outer_size`

```rust
pub async fn outer_size(&self) -> crate::Result<PhysicalSize>
```

### `Window::is_fullscreen`

```rust
pub async fn is_fullscreen(&self) -> crate::Result<bool>
```

### `Window::is_minimized`

```rust
pub async fn is_minimized(&self) -> crate::Result<bool>
```

### `Window::is_maximized`

```rust
pub async fn is_maximized(&self) -> crate::Result<bool>
```

### `Window::is_focused`

```rust
pub async fn is_focused(&self) -> crate::Result<bool>
```

### `Window::is_decorated`

```rust
pub async fn is_decorated(&self) -> crate::Result<bool>
```

### `Window::is_resizable`

```rust
pub async fn is_resizable(&self) -> crate::Result<bool>
```

### `Window::is_maximizable`

```rust
pub async fn is_maximizable(&self) -> crate::Result<bool>
```

### `Window::is_minimizable`

```rust
pub async fn is_minimizable(&self) -> crate::Result<bool>
```

### `Window::is_closable`

```rust
pub async fn is_closable(&self) -> crate::Result<bool>
```

### `Window::is_visible`

```rust
pub async fn is_visible(&self) -> crate::Result<bool>
```

### `Window::is_enabled`

```rust
pub async fn is_enabled(&self) -> crate::Result<bool>
```

### `Window::title`

```rust
pub async fn title(&self) -> crate::Result<String>
```

### `Window::theme`

```rust
pub async fn theme(&self) -> crate::Result<Option<Theme>>
```

### `Window::is_always_on_top`

```rust
pub async fn is_always_on_top(&self) -> crate::Result<bool>
```

### `Window::activity_name`

Android activity name. Added in Tauri 2.13.

```rust
pub async fn activity_name(&self) -> crate::Result<Option<String>>
```

### `Window::scene_identifier`

iOS scene identifier. Added in Tauri 2.13.

```rust
pub async fn scene_identifier(&self) -> crate::Result<Option<String>>
```

### `Window::center`

```rust
pub async fn center(&self) -> crate::Result<()>
```

### `Window::request_user_attention`

```rust
pub async fn request_user_attention( &self, value: Option<UserAttentionType>, ) -> crate::Result<()>
```

### `Window::set_resizable`

```rust
pub async fn set_resizable(&self, value: bool) -> crate::Result<()>
```

### `Window::set_enabled`

```rust
pub async fn set_enabled(&self, value: bool) -> crate::Result<()>
```

### `Window::set_maximizable`

```rust
pub async fn set_maximizable(&self, value: bool) -> crate::Result<()>
```

### `Window::set_minimizable`

```rust
pub async fn set_minimizable(&self, value: bool) -> crate::Result<()>
```

### `Window::set_closable`

```rust
pub async fn set_closable(&self, value: bool) -> crate::Result<()>
```

### `Window::set_title`

```rust
pub async fn set_title(&self, value: impl AsRef<str>) -> crate::Result<()>
```

### `Window::maximize`

```rust
pub async fn maximize(&self) -> crate::Result<()>
```

### `Window::unmaximize`

```rust
pub async fn unmaximize(&self) -> crate::Result<()>
```

### `Window::toggle_maximize`

```rust
pub async fn toggle_maximize(&self) -> crate::Result<()>
```

### `Window::minimize`

```rust
pub async fn minimize(&self) -> crate::Result<()>
```

### `Window::unminimize`

```rust
pub async fn unminimize(&self) -> crate::Result<()>
```

### `Window::show`

```rust
pub async fn show(&self) -> crate::Result<()>
```

### `Window::hide`

```rust
pub async fn hide(&self) -> crate::Result<()>
```

### `Window::close`

```rust
pub async fn close(&self) -> crate::Result<()>
```

### `Window::destroy`

```rust
pub async fn destroy(&self) -> crate::Result<()>
```

### `Window::set_decorations`

```rust
pub async fn set_decorations(&self, value: bool) -> crate::Result<()>
```

### `Window::set_shadow`

```rust
pub async fn set_shadow(&self, value: bool) -> crate::Result<()>
```

### `Window::set_effects`

```rust
pub async fn set_effects(&self, value: Option<&Effects>) -> crate::Result<()>
```

### `Window::clear_effects`

```rust
pub async fn clear_effects(&self) -> crate::Result<()>
```

### `Window::set_always_on_top`

```rust
pub async fn set_always_on_top(&self, value: bool) -> crate::Result<()>
```

### `Window::set_always_on_bottom`

```rust
pub async fn set_always_on_bottom(&self, value: bool) -> crate::Result<()>
```

### `Window::set_content_protected`

```rust
pub async fn set_content_protected(&self, value: bool) -> crate::Result<()>
```

### `Window::set_size`

```rust
pub async fn set_size(&self, value: impl Into<Size>) -> crate::Result<()>
```

### `Window::set_min_size`

```rust
pub async fn set_min_size(&self, value: Option<Size>) -> crate::Result<()>
```

### `Window::set_max_size`

```rust
pub async fn set_max_size(&self, value: Option<Size>) -> crate::Result<()>
```

### `Window::set_size_constraints`

```rust
pub async fn set_size_constraints( &self, value: Option<WindowSizeConstraints>, ) -> crate::Result<()>
```

### `Window::set_position`

```rust
pub async fn set_position(&self, value: impl Into<Position>) -> crate::Result<()>
```

### `Window::set_fullscreen`

```rust
pub async fn set_fullscreen(&self, value: bool) -> crate::Result<()>
```

### `Window::set_fullscreen_on_monitor`

Added in Tauri 2.13.

```rust
pub async fn set_fullscreen_on_monitor(&self, value: impl Into<Position>) -> crate::Result<()>
```

### `Window::set_simple_fullscreen`

```rust
pub async fn set_simple_fullscreen(&self, value: bool) -> crate::Result<()>
```

### `Window::set_focus`

```rust
pub async fn set_focus(&self) -> crate::Result<()>
```

### `Window::set_focusable`

```rust
pub async fn set_focusable(&self, value: bool) -> crate::Result<()>
```

### `Window::set_icon`

`icon` is an image resource id, a path, or raw bytes. Pass the resource id for an [`super::image::Image`].

```rust
pub async fn set_icon(&self, icon: &ImageRef<'_>) -> crate::Result<()>
```

### `Window::set_skip_taskbar`

```rust
pub async fn set_skip_taskbar(&self, value: bool) -> crate::Result<()>
```

### `Window::set_cursor_grab`

```rust
pub async fn set_cursor_grab(&self, value: bool) -> crate::Result<()>
```

### `Window::set_cursor_visible`

```rust
pub async fn set_cursor_visible(&self, value: bool) -> crate::Result<()>
```

### `Window::set_cursor_icon`

```rust
pub async fn set_cursor_icon(&self, value: CursorIcon) -> crate::Result<()>
```

### `Window::set_background_color`

```rust
pub async fn set_background_color(&self, value: Option<&Color>) -> crate::Result<()>
```

### `Window::set_cursor_position`

```rust
pub async fn set_cursor_position(&self, value: impl Into<Position>) -> crate::Result<()>
```

### `Window::set_ignore_cursor_events`

```rust
pub async fn set_ignore_cursor_events(&self, value: bool) -> crate::Result<()>
```

### `Window::start_dragging`

```rust
pub async fn start_dragging(&self) -> crate::Result<()>
```

### `Window::start_resize_dragging`

```rust
pub async fn start_resize_dragging(&self, value: ResizeDirection) -> crate::Result<()>
```

### `Window::set_badge_count`

```rust
pub async fn set_badge_count(&self, value: Option<i64>) -> crate::Result<()>
```

### `Window::set_badge_label`

```rust
pub async fn set_badge_label(&self, value: Option<&str>) -> crate::Result<()>
```

### `Window::set_overlay_icon`

```rust
pub async fn set_overlay_icon(&self, value: Option<&ImageRef<'_>>) -> crate::Result<()>
```

### `Window::set_progress_bar`

```rust
pub async fn set_progress_bar(&self, value: ProgressBarState) -> crate::Result<()>
```

### `Window::set_visible_on_all_workspaces`

```rust
pub async fn set_visible_on_all_workspaces(&self, value: bool) -> crate::Result<()>
```

### `Window::set_title_bar_style`

```rust
pub async fn set_title_bar_style(&self, value: TitleBarStyle) -> crate::Result<()>
```

### `Window::set_theme`

```rust
pub async fn set_theme(&self, value: Option<Theme>) -> crate::Result<()>
```

### `Window::on_resized`

```rust
pub async fn on_resized<F>(&self, mut handler: F) -> crate::Result<Unlisten> where F: FnMut(Event<PhysicalSize>) + 'static,
```

### `Window::on_moved`

```rust
pub async fn on_moved<F>(&self, mut handler: F) -> crate::Result<Unlisten> where F: FnMut(Event<PhysicalPosition>) + 'static,
```

### `Window::on_close_requested`

```rust
pub async fn on_close_requested<F>(&self, mut handler: F) -> crate::Result<Unlisten> where F: FnMut(CloseRequested) + 'static,
```

### `Window::on_scale_changed`

```rust
pub async fn on_scale_changed<F>(&self, mut handler: F) -> crate::Result<Unlisten> where F: FnMut(Event<ScaleFactorChanged>) + 'static,
```

### `Window::on_theme_changed`

```rust
pub async fn on_theme_changed<F>(&self, mut handler: F) -> crate::Result<Unlisten> where F: FnMut(Event<Theme>) + 'static,
```

### `Window::on_focus_changed`

```rust
pub async fn on_focus_changed<F>(&self, handler: F) -> crate::Result<FocusUnlisten> where F: FnMut(bool) + 'static,
```

### `Window::on_drag_drop`

```rust
pub async fn on_drag_drop<F>(&self, handler: F) -> crate::Result<DragUnlisten> where F: FnMut(DragDrop) + 'static,
```

### `FocusUnlisten::unregister`

```rust
pub async fn unregister(self) -> crate::Result<()>
```

### `DragUnlisten::unregister`

```rust
pub async fn unregister(self) -> crate::Result<()>
```

### `current_window`

```rust
pub fn current_window() -> crate::Result<Window>
```

### `current_monitor`

```rust
pub async fn current_monitor() -> crate::Result<Option<Monitor>>
```

### `primary_monitor`

```rust
pub async fn primary_monitor() -> crate::Result<Option<Monitor>>
```

### `monitor_from_point`

```rust
pub async fn monitor_from_point(x: f64, y: f64) -> crate::Result<Option<Monitor>>
```

### `available_monitors`

```rust
pub async fn available_monitors() -> crate::Result<Vec<Monitor>>
```

### `cursor_position`

```rust
pub async fn cursor_position() -> crate::Result<PhysicalPosition>
```

## Types

### `UserAttentionType`

`#[repr(u8)]`

```rust
pub enum UserAttentionType {
Critical = 1,
Informational = 2,
}
```

### `CursorIcon`

```rust
pub enum CursorIcon {
#[serde(rename = "default")]
Default,
#[serde(rename = "crosshair")]
Crosshair,
#[serde(rename = "hand")]
Hand,
#[serde(rename = "arrow")]
Arrow,
#[serde(rename = "move")]
Move,
#[serde(rename = "text")]
Text,
#[serde(rename = "wait")]
Wait,
#[serde(rename = "help")]
Help,
#[serde(rename = "progress")]
Progress,
#[serde(rename = "notAllowed")]
NotAllowed,
#[serde(rename = "contextMenu")]
ContextMenu,
#[serde(rename = "cell")]
Cell,
#[serde(rename = "verticalText")]
VerticalText,
#[serde(rename = "alias")]
Alias,
#[serde(rename = "copy")]
Copy,
#[serde(rename = "noDrop")]
NoDrop,
#[serde(rename = "grab")]
Grab,
#[serde(rename = "grabbing")]
Grabbing,
#[serde(rename = "allScroll")]
AllScroll,
#[serde(rename = "zoomIn")]
ZoomIn,
#[serde(rename = "zoomOut")]
ZoomOut,
#[serde(rename = "eResize")]
EResize,
#[serde(rename = "nResize")]
NResize,
#[serde(rename = "neResize")]
NeResize,
#[serde(rename = "nwResize")]
NwResize,
#[serde(rename = "sResize")]
SResize,
#[serde(rename = "seResize")]
SeResize,
#[serde(rename = "swResize")]
SwResize,
#[serde(rename = "wResize")]
WResize,
#[serde(rename = "ewResize")]
EwResize,
#[serde(rename = "nsResize")]
NsResize,
#[serde(rename = "neswResize")]
NeswResize,
#[serde(rename = "nwseResize")]
NwseResize,
#[serde(rename = "colResize")]
ColResize,
#[serde(rename = "rowResize")]
RowResize,
}
```

### `ResizeDirection`

```rust
pub enum ResizeDirection {
East,
North,
#[serde(rename = "NorthEast")]
NorthEast,
#[serde(rename = "NorthWest")]
NorthWest,
South,
#[serde(rename = "SouthEast")]
SouthEast,
#[serde(rename = "SouthWest")]
SouthWest,
West,
}
```

### `ProgressBarStatus`

```rust
pub enum ProgressBarStatus {
None,
Normal,
Indeterminate,
Paused,
Error,
}
```

### `ProgressBarState`

```rust
pub struct ProgressBarState {
#[serde(skip_serializing_if = "Option::is_none")]
pub status: Option<ProgressBarStatus>,
#[serde(skip_serializing_if = "Option::is_none")]
pub progress: Option<u8>,
}
```

### `WindowSizeConstraints`

```rust
pub struct WindowSizeConstraints {
pub min_width: Option<Pixel>,
pub min_height: Option<Pixel>,
pub max_width: Option<Pixel>,
pub max_height: Option<Pixel>,
}
```

### `Effect`

```rust
pub enum Effect {
#[serde(rename = "appearanceBased")]
AppearanceBased,
#[serde(rename = "light")]
Light,
#[serde(rename = "dark")]
Dark,
#[serde(rename = "mediumLight")]
MediumLight,
#[serde(rename = "ultraDark")]
UltraDark,
#[serde(rename = "titlebar")]
Titlebar,
#[serde(rename = "selection")]
Selection,
#[serde(rename = "menu")]
Menu,
#[serde(rename = "popover")]
Popover,
#[serde(rename = "sidebar")]
Sidebar,
#[serde(rename = "headerView")]
HeaderView,
#[serde(rename = "sheet")]
Sheet,
#[serde(rename = "windowBackground")]
WindowBackground,
#[serde(rename = "hudWindow")]
HudWindow,
#[serde(rename = "fullScreenUI")]
FullScreenUI,
#[serde(rename = "tooltip")]
Tooltip,
#[serde(rename = "contentBackground")]
ContentBackground,
#[serde(rename = "underWindowBackground")]
UnderWindowBackground,
#[serde(rename = "underPageBackground")]
UnderPageBackground,
#[serde(rename = "liquidGlassRegular")]
LiquidGlassRegular,
#[serde(rename = "liquidGlassClear")]
LiquidGlassClear,
#[serde(rename = "mica")]
Mica,
#[serde(rename = "blur")]
Blur,
#[serde(rename = "acrylic")]
Acrylic,
#[serde(rename = "tabbed")]
Tabbed,
#[serde(rename = "tabbedDark")]
TabbedDark,
#[serde(rename = "tabbedLight")]
TabbedLight,
}
```

### `EffectState`

```rust
pub enum EffectState {
FollowsWindowActiveState,
Active,
Inactive,
}
```

### `Effects`

```rust
pub struct Effects {
pub effects: Vec<Effect>,
#[serde(skip_serializing_if = "Option::is_none")]
pub state: Option<EffectState>,
#[serde(skip_serializing_if = "Option::is_none")]
pub radius: Option<f64>,
#[serde(skip_serializing_if = "Option::is_none")]
pub color: Option<Color>,
#[serde(skip_serializing_if = "Option::is_none")]
pub interactive: Option<bool>,
}
```

### `PreventOverflow`

```rust
pub enum PreventOverflow {
Enabled(bool),
Margin { width: f64, height: f64 },
}
```

### `BackgroundThrottlingPolicy`

```rust
pub enum BackgroundThrottlingPolicy {
Disabled,
Throttle,
Suspend,
}
```

### `ScrollBarStyle`

```rust
pub enum ScrollBarStyle {
#[serde(rename = "default")]
Default,
#[serde(rename = "fluentOverlay")]
FluentOverlay,
}
```

### `WindowOptions`

```rust
pub struct WindowOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub center: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub x: Option<f64>,
#[serde(skip_serializing_if = "Option::is_none")]
pub y: Option<f64>,
#[serde(skip_serializing_if = "Option::is_none")]
pub width: Option<f64>,
#[serde(skip_serializing_if = "Option::is_none")]
pub height: Option<f64>,
#[serde(skip_serializing_if = "Option::is_none")]
pub min_width: Option<f64>,
#[serde(skip_serializing_if = "Option::is_none")]
pub min_height: Option<f64>,
#[serde(skip_serializing_if = "Option::is_none")]
pub max_width: Option<f64>,
#[serde(skip_serializing_if = "Option::is_none")]
pub max_height: Option<f64>,
#[serde(skip_serializing_if = "Option::is_none")]
pub prevent_overflow: Option<PreventOverflow>,
#[serde(skip_serializing_if = "Option::is_none")]
pub resizable: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub title: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub fullscreen: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub focus: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub focusable: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub transparent: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub maximized: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub visible: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub decorations: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub always_on_top: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub always_on_bottom: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub content_protected: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub skip_taskbar: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub no_redirection_bitmap: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub shadow: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub theme: Option<Theme>,
#[serde(skip_serializing_if = "Option::is_none")]
pub title_bar_style: Option<TitleBarStyle>,
#[serde(skip_serializing_if = "Option::is_none")]
pub traffic_light_position: Option<LogicalPosition>,
#[serde(skip_serializing_if = "Option::is_none")]
pub hidden_title: Option<bool>,
#[serde(skip_serializing_if = /* … */
```

### `WorkArea`

```rust
pub struct WorkArea {
pub position: PhysicalPosition,
pub size: PhysicalSize,
}
```

### `Monitor`

```rust
pub struct Monitor {
pub name: Option<String>,
pub size: PhysicalSize,
pub position: PhysicalPosition,
pub work_area: WorkArea,
pub scale_factor: f64,
}
```

### `CloseRequested`

```rust
pub struct CloseRequested {
pub event: String,
pub id: i64,
prevented: Rc<Cell<bool>>,
}
```

### `DragDrop`

```rust
pub enum DragDrop {
Enter {
paths: Vec<String>,
position: PhysicalPosition,
},
Over {
position: PhysicalPosition,
},
Drop {
paths: Vec<String>,
position: PhysicalPosition,
},
Leave,
}
```

### `ScaleFactorChanged`

```rust
pub struct ScaleFactorChanged {
pub scale_factor: f64,
pub size: PhysicalSize,
}
```

### `Window`

Handle to a Tauri window. Cloning copies the label; it does not create a window.

```rust
pub struct Window {
pub label: String,
local: LocalListeners,
}
```

### `FocusUnlisten`

```rust
pub struct FocusUnlisten {
focus: Unlisten,
blur: Unlisten,
}
```

### `DragUnlisten`

```rust
pub struct DragUnlisten {
enter: Unlisten,
over: Unlisten,
drop: Unlisten,
leave: Unlisten,
}
```

### `ImageRef`

Image argument for `set_icon`. A resource id, a file path, or raw bytes.

```rust
pub enum ImageRef<'a> {
Resource(u32),
Path(&'a str),
Bytes(&'a [u8]),
}
```
