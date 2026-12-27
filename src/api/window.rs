//! Create and control windows. Command names match `@tauri-apps/api` 2.13.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use serde_repr::Serialize_repr;

use super::dpi::{LogicalPosition, PhysicalPosition, PhysicalSize, Pixel, Position, Size};
use super::event::{self, Event, EventOptions, EventTarget, TauriEvent, Unlisten};
use crate::ipc;
use crate::{Color, Theme, TitleBarStyle};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize_repr)]
#[repr(u8)]
pub enum UserAttentionType {
    Critical = 1,
    Informational = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProgressBarStatus {
    None,
    Normal,
    Indeterminate,
    Paused,
    Error,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressBarState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ProgressBarStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<u8>,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowSizeConstraints {
    pub min_width: Option<Pixel>,
    pub min_height: Option<Pixel>,
    pub max_width: Option<Pixel>,
    pub max_height: Option<Pixel>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EffectState {
    FollowsWindowActiveState,
    Active,
    Inactive,
}

#[derive(Clone, Debug, Serialize)]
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

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(untagged)]
pub enum PreventOverflow {
    Enabled(bool),
    Margin { width: f64, height: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BackgroundThrottlingPolicy {
    Disabled,
    Throttle,
    Suspend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ScrollBarStyle {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "fluentOverlay")]
    FluentOverlay,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tabbing_identifier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximizable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimizable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible_on_all_workspaces: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_effects: Option<Effects>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_throttling: Option<BackgroundThrottlingPolicy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub javascript_disabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_link_preview: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_input_accessory_view: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scroll_bar_style: Option<ScrollBarStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by_activity_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_by_scene_identifier: Option<String>,
    pub label: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkArea {
    pub position: PhysicalPosition,
    pub size: PhysicalSize,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Monitor {
    pub name: Option<String>,
    pub size: PhysicalSize,
    pub position: PhysicalPosition,
    pub work_area: WorkArea,
    pub scale_factor: f64,
}

#[derive(Clone, Debug)]
pub struct CloseRequested {
    pub event: String,
    pub id: i64,
    prevented: Rc<Cell<bool>>,
}

impl CloseRequested {
    pub fn prevent_default(&self) {
        self.prevented.set(true);
    }

    pub fn is_prevented(&self) -> bool {
        self.prevented.get()
    }
}

#[derive(Clone, Debug)]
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

#[derive(Clone, Debug, Deserialize)]
struct DragPayload {
    #[serde(default)]
    paths: Vec<String>,
    position: PhysicalPosition,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScaleFactorChanged {
    pub scale_factor: f64,
    pub size: PhysicalSize,
}

type LocalHandler = Rc<RefCell<Box<dyn FnMut(wasm_bindgen::JsValue)>>>;

#[derive(Clone)]
struct LocalListeners {
    inner: Rc<RefCell<Vec<(String, Rc<Cell<bool>>, LocalHandler)>>>,
}

impl LocalListeners {
    fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn add(&self, event: &str, handler: LocalHandler) -> Unlisten {
        let alive = Rc::new(Cell::new(true));
        self.inner
            .borrow_mut()
            .push((event.to_string(), alive.clone(), handler));
        let inner = self.inner.clone();
        let flag = alive.clone();
        Unlisten::local(move || {
            flag.set(false);
            inner.borrow_mut().retain(|(_, alive, _)| alive.get());
        })
    }

    fn emit(&self, event: &str, payload: wasm_bindgen::JsValue) {
        let handlers: Vec<_> = self
            .inner
            .borrow()
            .iter()
            .filter(|(name, alive, _)| alive.get() && name == event)
            .map(|(_, _, handler)| handler.clone())
            .collect();
        for handler in handlers {
            (handler.borrow_mut())(payload.clone());
        }
    }
}

/// Handle to a Tauri window. Cloning copies the label; it does not create a window.
#[derive(Clone)]
pub struct Window {
    pub label: String,
    local: LocalListeners,
}

#[derive(Serialize)]
struct Label<'a> {
    label: &'a str,
}

#[derive(Serialize)]
struct LabelValue<'a, T> {
    label: &'a str,
    value: &'a T,
}

impl Window {
    pub fn from_label(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            local: LocalListeners::new(),
        }
    }

    pub fn get_current() -> crate::Result<Self> {
        Ok(Self::from_label(ipc::current_window_label()?))
    }

    pub async fn get_all() -> crate::Result<Vec<Self>> {
        let labels: Vec<String> = ipc::invoke_args("plugin:window|get_all_windows").await?;
        Ok(labels.into_iter().map(Self::from_label).collect())
    }

    pub async fn get_by_label(label: impl AsRef<str>) -> crate::Result<Option<Self>> {
        let label = label.as_ref();
        Ok(Self::get_all()
            .await?
            .into_iter()
            .find(|window| window.label == label))
    }

    pub async fn get_focused() -> crate::Result<Option<Self>> {
        for window in Self::get_all().await? {
            if window.is_focused().await? {
                return Ok(Some(window));
            }
        }
        Ok(None)
    }

    /// Create a window and wait until the backend accepts it.
    pub async fn create(
        label: impl Into<String>,
        mut options: WindowOptions,
    ) -> crate::Result<Self> {
        let window = Self::from_label(label);
        options.label = window.label.clone();
        #[derive(Serialize)]
        struct Args {
            options: WindowOptions,
        }
        ipc::invoke_void("plugin:window|create", &Args { options }).await?;
        window
            .local
            .emit("tauri://created", wasm_bindgen::JsValue::UNDEFINED);
        Ok(window)
    }

    pub async fn listen<T, F>(&self, event: impl AsRef<str>, handler: F) -> crate::Result<Unlisten>
    where
        T: serde::de::DeserializeOwned + 'static,
        F: FnMut(Event<T>) + 'static,
    {
        let name = event.as_ref();
        if is_local_event(name) {
            let mut handler = handler;
            let slot: LocalHandler = Rc::new(RefCell::new(Box::new(move |raw| {
                if let Ok(event) = serde_wasm_bindgen::from_value(raw) {
                    handler(event);
                }
            })));
            return Ok(self.local.add(name, slot));
        }
        event::listen_with(
            name,
            handler,
            EventOptions {
                target: EventTarget::window(self.label.clone()),
            },
        )
        .await
    }

    pub async fn emit<T: Serialize>(
        &self,
        event: impl AsRef<str>,
        payload: &T,
    ) -> crate::Result<()> {
        let name = event.as_ref();
        if is_local_event(name) {
            let raw = serde_wasm_bindgen::to_value(&LocalEvent {
                event: name,
                id: -1,
                payload,
            })?;
            self.local.emit(name, raw);
            return Ok(());
        }
        event::emit(name, payload).await
    }

    pub async fn emit_to<T: Serialize>(
        &self,
        target: impl Into<event::EmitTarget>,
        event: impl AsRef<str>,
        payload: &T,
    ) -> crate::Result<()> {
        let name = event.as_ref();
        if is_local_event(name) {
            return self.emit(name, payload).await;
        }
        event::emit_to(target, name, payload).await
    }

    async fn get<T: serde::de::DeserializeOwned>(&self, cmd: &str) -> crate::Result<T> {
        ipc::invoke(cmd, &Label { label: &self.label }).await
    }

    async fn run(&self, cmd: &str) -> crate::Result<()> {
        ipc::invoke_void(cmd, &Label { label: &self.label }).await
    }

    async fn set<T: Serialize>(&self, cmd: &str, value: &T) -> crate::Result<()> {
        ipc::invoke_void(
            cmd,
            &LabelValue {
                label: &self.label,
                value,
            },
        )
        .await
    }

    pub async fn scale_factor(&self) -> crate::Result<f64> {
        self.get("plugin:window|scale_factor").await
    }
    pub async fn inner_position(&self) -> crate::Result<PhysicalPosition> {
        self.get("plugin:window|inner_position").await
    }
    pub async fn outer_position(&self) -> crate::Result<PhysicalPosition> {
        self.get("plugin:window|outer_position").await
    }
    pub async fn inner_size(&self) -> crate::Result<PhysicalSize> {
        self.get("plugin:window|inner_size").await
    }
    pub async fn outer_size(&self) -> crate::Result<PhysicalSize> {
        self.get("plugin:window|outer_size").await
    }
    pub async fn is_fullscreen(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_fullscreen").await
    }
    pub async fn is_minimized(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_minimized").await
    }
    pub async fn is_maximized(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_maximized").await
    }
    pub async fn is_focused(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_focused").await
    }
    pub async fn is_decorated(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_decorated").await
    }
    pub async fn is_resizable(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_resizable").await
    }
    pub async fn is_maximizable(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_maximizable").await
    }
    pub async fn is_minimizable(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_minimizable").await
    }
    pub async fn is_closable(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_closable").await
    }
    pub async fn is_visible(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_visible").await
    }
    pub async fn is_enabled(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_enabled").await
    }
    pub async fn title(&self) -> crate::Result<String> {
        self.get("plugin:window|title").await
    }
    pub async fn theme(&self) -> crate::Result<Option<Theme>> {
        self.get("plugin:window|theme").await
    }
    pub async fn is_always_on_top(&self) -> crate::Result<bool> {
        self.get("plugin:window|is_always_on_top").await
    }
    /// Android activity name. Added in Tauri 2.13.
    pub async fn activity_name(&self) -> crate::Result<Option<String>> {
        self.get("plugin:window|activity_name").await
    }
    /// iOS scene identifier. Added in Tauri 2.13.
    pub async fn scene_identifier(&self) -> crate::Result<Option<String>> {
        self.get("plugin:window|scene_identifier").await
    }
    pub async fn center(&self) -> crate::Result<()> {
        self.run("plugin:window|center").await
    }
    pub async fn request_user_attention(
        &self,
        value: Option<UserAttentionType>,
    ) -> crate::Result<()> {
        self.set("plugin:window|request_user_attention", &value)
            .await
    }
    pub async fn set_resizable(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_resizable", &value).await
    }
    pub async fn set_enabled(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_enabled", &value).await
    }
    pub async fn set_maximizable(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_maximizable", &value).await
    }
    pub async fn set_minimizable(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_minimizable", &value).await
    }
    pub async fn set_closable(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_closable", &value).await
    }
    pub async fn set_title(&self, value: impl AsRef<str>) -> crate::Result<()> {
        let value = value.as_ref();
        self.set("plugin:window|set_title", &value).await
    }
    pub async fn maximize(&self) -> crate::Result<()> {
        self.run("plugin:window|maximize").await
    }
    pub async fn unmaximize(&self) -> crate::Result<()> {
        self.run("plugin:window|unmaximize").await
    }
    pub async fn toggle_maximize(&self) -> crate::Result<()> {
        self.run("plugin:window|toggle_maximize").await
    }
    pub async fn minimize(&self) -> crate::Result<()> {
        self.run("plugin:window|minimize").await
    }
    pub async fn unminimize(&self) -> crate::Result<()> {
        self.run("plugin:window|unminimize").await
    }
    pub async fn show(&self) -> crate::Result<()> {
        self.run("plugin:window|show").await
    }
    pub async fn hide(&self) -> crate::Result<()> {
        self.run("plugin:window|hide").await
    }
    pub async fn close(&self) -> crate::Result<()> {
        self.run("plugin:window|close").await
    }
    pub async fn destroy(&self) -> crate::Result<()> {
        self.run("plugin:window|destroy").await
    }
    pub async fn set_decorations(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_decorations", &value).await
    }
    pub async fn set_shadow(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_shadow", &value).await
    }
    pub async fn set_effects(&self, value: Option<&Effects>) -> crate::Result<()> {
        self.set("plugin:window|set_effects", &value).await
    }
    pub async fn clear_effects(&self) -> crate::Result<()> {
        self.set_effects(None).await
    }
    pub async fn set_always_on_top(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_always_on_top", &value).await
    }
    pub async fn set_always_on_bottom(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_always_on_bottom", &value).await
    }
    pub async fn set_content_protected(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_content_protected", &value)
            .await
    }
    pub async fn set_size(&self, value: impl Into<Size>) -> crate::Result<()> {
        let value = value.into();
        self.set("plugin:window|set_size", &value).await
    }
    pub async fn set_min_size(&self, value: Option<Size>) -> crate::Result<()> {
        self.set("plugin:window|set_min_size", &value).await
    }
    pub async fn set_max_size(&self, value: Option<Size>) -> crate::Result<()> {
        self.set("plugin:window|set_max_size", &value).await
    }
    pub async fn set_size_constraints(
        &self,
        value: Option<WindowSizeConstraints>,
    ) -> crate::Result<()> {
        self.set("plugin:window|set_size_constraints", &value).await
    }
    pub async fn set_position(&self, value: impl Into<Position>) -> crate::Result<()> {
        let value = value.into();
        self.set("plugin:window|set_position", &value).await
    }
    pub async fn set_fullscreen(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_fullscreen", &value).await
    }
    /// Added in Tauri 2.13.
    pub async fn set_fullscreen_on_monitor(&self, value: impl Into<Position>) -> crate::Result<()> {
        let value = value.into();
        self.set("plugin:window|set_fullscreen_on_monitor", &value)
            .await
    }
    pub async fn set_simple_fullscreen(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_simple_fullscreen", &value)
            .await
    }
    pub async fn set_focus(&self) -> crate::Result<()> {
        self.run("plugin:window|set_focus").await
    }
    pub async fn set_focusable(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_focusable", &value).await
    }
    /// `icon` is an image resource id, a path, or raw bytes. Pass the resource id for an [`super::image::Image`].
    pub async fn set_icon(&self, icon: &ImageRef<'_>) -> crate::Result<()> {
        self.set("plugin:window|set_icon", icon).await
    }
    pub async fn set_skip_taskbar(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_skip_taskbar", &value).await
    }
    pub async fn set_cursor_grab(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_cursor_grab", &value).await
    }
    pub async fn set_cursor_visible(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_cursor_visible", &value).await
    }
    pub async fn set_cursor_icon(&self, value: CursorIcon) -> crate::Result<()> {
        self.set("plugin:window|set_cursor_icon", &value).await
    }
    pub async fn set_background_color(&self, value: Option<&Color>) -> crate::Result<()> {
        self.set("plugin:window|set_background_color", &value).await
    }
    pub async fn set_cursor_position(&self, value: impl Into<Position>) -> crate::Result<()> {
        let value = value.into();
        self.set("plugin:window|set_cursor_position", &value).await
    }
    pub async fn set_ignore_cursor_events(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_ignore_cursor_events", &value)
            .await
    }
    pub async fn start_dragging(&self) -> crate::Result<()> {
        self.run("plugin:window|start_dragging").await
    }
    pub async fn start_resize_dragging(&self, value: ResizeDirection) -> crate::Result<()> {
        self.set("plugin:window|start_resize_dragging", &value)
            .await
    }
    pub async fn set_badge_count(&self, value: Option<i64>) -> crate::Result<()> {
        self.set("plugin:window|set_badge_count", &value).await
    }
    pub async fn set_badge_label(&self, value: Option<&str>) -> crate::Result<()> {
        self.set("plugin:window|set_badge_label", &value).await
    }
    pub async fn set_overlay_icon(&self, value: Option<&ImageRef<'_>>) -> crate::Result<()> {
        self.set("plugin:window|set_overlay_icon", &value).await
    }
    pub async fn set_progress_bar(&self, value: ProgressBarState) -> crate::Result<()> {
        self.set("plugin:window|set_progress_bar", &value).await
    }
    pub async fn set_visible_on_all_workspaces(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:window|set_visible_on_all_workspaces", &value)
            .await
    }
    pub async fn set_title_bar_style(&self, value: TitleBarStyle) -> crate::Result<()> {
        self.set("plugin:window|set_title_bar_style", &value).await
    }
    pub async fn set_theme(&self, value: Option<Theme>) -> crate::Result<()> {
        self.set("plugin:window|set_theme", &value).await
    }

    pub async fn on_resized<F>(&self, mut handler: F) -> crate::Result<Unlisten>
    where
        F: FnMut(Event<PhysicalSize>) + 'static,
    {
        self.listen(TauriEvent::WindowResized, move |event| handler(event))
            .await
    }

    pub async fn on_moved<F>(&self, mut handler: F) -> crate::Result<Unlisten>
    where
        F: FnMut(Event<PhysicalPosition>) + 'static,
    {
        self.listen(TauriEvent::WindowMoved, move |event| handler(event))
            .await
    }

    pub async fn on_close_requested<F>(&self, mut handler: F) -> crate::Result<Unlisten>
    where
        F: FnMut(CloseRequested) + 'static,
    {
        let window = self.clone();
        self.listen(
            TauriEvent::WindowCloseRequested,
            move |event: Event<serde_json::Value>| {
                let prevented = Rc::new(Cell::new(false));
                handler(CloseRequested {
                    event: event.event,
                    id: event.id,
                    prevented: prevented.clone(),
                });
                if !prevented.get() {
                    let window = window.clone();
                    wasm_bindgen_futures::spawn_local(async move {
                        let _ = window.destroy().await;
                    });
                }
            },
        )
        .await
    }

    pub async fn on_scale_changed<F>(&self, mut handler: F) -> crate::Result<Unlisten>
    where
        F: FnMut(Event<ScaleFactorChanged>) + 'static,
    {
        self.listen(TauriEvent::WindowScaleFactorChanged, move |event| {
            handler(event)
        })
        .await
    }

    pub async fn on_theme_changed<F>(&self, mut handler: F) -> crate::Result<Unlisten>
    where
        F: FnMut(Event<Theme>) + 'static,
    {
        self.listen(TauriEvent::WindowThemeChanged, move |event| handler(event))
            .await
    }

    pub async fn on_focus_changed<F>(&self, handler: F) -> crate::Result<FocusUnlisten>
    where
        F: FnMut(bool) + 'static,
    {
        let handler = Rc::new(RefCell::new(handler));
        let focused = handler.clone();
        let blurred = handler;
        let focus = self
            .listen::<serde_json::Value, _>(TauriEvent::WindowFocus, move |_| {
                (focused.borrow_mut())(true);
            })
            .await?;
        let blur = self
            .listen::<serde_json::Value, _>(TauriEvent::WindowBlur, move |_| {
                (blurred.borrow_mut())(false);
            })
            .await?;
        Ok(FocusUnlisten { focus, blur })
    }

    pub async fn on_drag_drop<F>(&self, handler: F) -> crate::Result<DragUnlisten>
    where
        F: FnMut(DragDrop) + 'static,
    {
        let handler = Rc::new(RefCell::new(handler));
        let enter_handler = handler.clone();
        let over_handler = handler.clone();
        let drop_handler = handler.clone();
        let leave_handler = handler;
        let enter = self
            .listen(TauriEvent::DragEnter, move |event: Event<DragPayload>| {
                (enter_handler.borrow_mut())(DragDrop::Enter {
                    paths: event.payload.paths,
                    position: event.payload.position,
                });
            })
            .await?;
        let over = self
            .listen(TauriEvent::DragOver, move |event: Event<DragPayload>| {
                (over_handler.borrow_mut())(DragDrop::Over {
                    position: event.payload.position,
                });
            })
            .await?;
        let drop = self
            .listen(TauriEvent::DragDrop, move |event: Event<DragPayload>| {
                (drop_handler.borrow_mut())(DragDrop::Drop {
                    paths: event.payload.paths,
                    position: event.payload.position,
                });
            })
            .await?;
        let leave = self
            .listen(
                TauriEvent::DragLeave,
                move |_event: Event<serde_json::Value>| {
                    (leave_handler.borrow_mut())(DragDrop::Leave);
                },
            )
            .await?;
        Ok(DragUnlisten {
            enter,
            over,
            drop,
            leave,
        })
    }
}

pub struct FocusUnlisten {
    focus: Unlisten,
    blur: Unlisten,
}

impl FocusUnlisten {
    pub async fn unregister(self) -> crate::Result<()> {
        self.focus.unregister().await?;
        self.blur.unregister().await?;
        Ok(())
    }
}

pub struct DragUnlisten {
    enter: Unlisten,
    over: Unlisten,
    drop: Unlisten,
    leave: Unlisten,
}

impl DragUnlisten {
    pub async fn unregister(self) -> crate::Result<()> {
        self.enter.unregister().await?;
        self.over.unregister().await?;
        self.drop.unregister().await?;
        self.leave.unregister().await?;
        Ok(())
    }
}

/// Image argument for `set_icon`. A resource id, a file path, or raw bytes.
#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum ImageRef<'a> {
    Resource(u32),
    Path(&'a str),
    Bytes(&'a [u8]),
}

#[derive(Serialize)]
struct LocalEvent<'a, T> {
    event: &'a str,
    id: i64,
    payload: &'a T,
}

fn is_local_event(event: &str) -> bool {
    event == "tauri://created" || event == "tauri://error"
}

pub fn current_window() -> crate::Result<Window> {
    Window::get_current()
}

pub async fn current_monitor() -> crate::Result<Option<Monitor>> {
    ipc::invoke_args("plugin:window|current_monitor").await
}

pub async fn primary_monitor() -> crate::Result<Option<Monitor>> {
    ipc::invoke_args("plugin:window|primary_monitor").await
}

pub async fn monitor_from_point(x: f64, y: f64) -> crate::Result<Option<Monitor>> {
    #[derive(Serialize)]
    struct Args {
        x: f64,
        y: f64,
    }
    ipc::invoke("plugin:window|monitor_from_point", &Args { x, y }).await
}

pub async fn available_monitors() -> crate::Result<Vec<Monitor>> {
    ipc::invoke_args("plugin:window|available_monitors").await
}

pub async fn cursor_position() -> crate::Result<PhysicalPosition> {
    ipc::invoke_args("plugin:window|cursor_position").await
}
