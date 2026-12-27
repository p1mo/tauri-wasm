//! OS notifications. Sending goes through `plugin:notification|notify`, not the browser API.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_repr::{Deserialize_repr, Serialize_repr};

use crate::ipc::{self, PluginListener};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(i32)]
pub enum Importance {
    None = 0,
    Min = 1,
    Low = 2,
    Default = 3,
    High = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(i32)]
pub enum Visibility {
    Secret = -1,
    Private = 0,
    Public = 1,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleAt {
    pub date: String,
    pub repeating: bool,
    pub allow_while_idle: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ScheduleInterval {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub month: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekday: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hour: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minute: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second: Option<i32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleEvery {
    pub interval: String,
    pub count: u32,
    pub allow_while_idle: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Schedule {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<ScheduleAt>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<ScheduleIntervalBody>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every: Option<ScheduleEvery>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleIntervalBody {
    pub interval: ScheduleInterval,
    pub allow_while_idle: bool,
}

impl Schedule {
    pub fn at(date: impl Into<String>, repeating: bool, allow_while_idle: bool) -> Self {
        Self {
            at: Some(ScheduleAt {
                date: date.into(),
                repeating,
                allow_while_idle,
            }),
            interval: None,
            every: None,
        }
    }

    pub fn every(interval: impl Into<String>, count: u32, allow_while_idle: bool) -> Self {
        Self {
            at: None,
            interval: None,
            every: Some(ScheduleEvery {
                interval: interval.into(),
                count,
                allow_while_idle,
            }),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationOptions {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Schedule>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_summary: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbox_lines: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ongoing: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_cancel: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silent: Option<bool>,
}

impl NotificationOptions {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            id: None,
            channel_id: None,
            body: None,
            schedule: None,
            large_body: None,
            summary: None,
            action_type_id: None,
            group: None,
            group_summary: None,
            sound: None,
            inbox_lines: None,
            icon: None,
            large_icon: None,
            icon_color: None,
            extra: None,
            ongoing: None,
            auto_cancel: None,
            silent: None,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Action {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_authentication: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreground: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destructive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_button_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_placeholder: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionType {
    pub id: String,
    pub actions: Vec<Action>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Channel {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lights: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vibration: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub importance: Option<Importance>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<Visibility>,
}

pub async fn is_permission_granted() -> crate::Result<bool> {
    ipc::invoke_args("plugin:notification|is_permission_granted").await
}

pub async fn request_permission() -> crate::Result<String> {
    ipc::invoke_args("plugin:notification|request_permission").await
}

pub async fn send(options: &NotificationOptions) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        options: &'a NotificationOptions,
    }
    ipc::invoke_void("plugin:notification|notify", &Args { options }).await
}

pub async fn register_action_types(types: &[ActionType]) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        types: &'a [ActionType],
    }
    ipc::invoke_void("plugin:notification|register_action_types", &Args { types }).await
}

pub async fn pending() -> crate::Result<Vec<Value>> {
    ipc::invoke_args("plugin:notification|get_pending").await
}

pub async fn cancel(ids: &[i32]) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        notifications: &'a [i32],
    }
    ipc::invoke_void("plugin:notification|cancel", &Args { notifications: ids }).await
}

pub async fn cancel_all() -> crate::Result<()> {
    ipc::invoke_unit("plugin:notification|cancel").await
}

pub async fn active() -> crate::Result<Vec<Value>> {
    ipc::invoke_args("plugin:notification|get_active").await
}

pub async fn remove_active(notifications: &[Value]) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        notifications: &'a [Value],
    }
    ipc::invoke_void("plugin:notification|remove_active", &Args { notifications }).await
}

pub async fn remove_all_active() -> crate::Result<()> {
    ipc::invoke_unit("plugin:notification|remove_active").await
}

pub async fn create_channel(channel: &Channel) -> crate::Result<()> {
    ipc::invoke_void("plugin:notification|create_channel", channel).await
}

pub async fn remove_channel(id: &str) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        id: &'a str,
    }
    ipc::invoke_void("plugin:notification|delete_channel", &Args { id }).await
}

pub async fn channels() -> crate::Result<Vec<Value>> {
    ipc::invoke_args("plugin:notification|list_channels").await
}

pub async fn on_notification<F>(handler: F) -> crate::Result<PluginListener<Value>>
where
    F: FnMut(Value) + 'static,
{
    ipc::add_plugin_listener("notification", "notification", handler).await
}

pub async fn on_action<F>(handler: F) -> crate::Result<PluginListener<Value>>
where
    F: FnMut(Value) + 'static,
{
    ipc::add_plugin_listener("notification", "actionPerformed", handler).await
}
