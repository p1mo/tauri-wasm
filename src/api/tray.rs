//! System tray icons.

use serde::{Deserialize, Serialize};

use super::menu::MenuRef;
use crate::ipc::{self, Channel, Resource};

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "PascalCase")]
pub enum TrayIconEvent {
    Click {
        #[serde(default)]
        button: Option<String>,
        #[serde(rename = "buttonState", alias = "button_state", default)]
        button_state: Option<String>,
    },
    DoubleClick {
        #[serde(default)]
        button: Option<String>,
    },
    Enter,
    Move,
    Leave,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayIconOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub menu: Option<MenuRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_menu_on_left_click: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_menu_on_right_click: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_as_template: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temp_dir_path: Option<String>,
}

impl Default for TrayIconOptions {
    fn default() -> Self {
        Self {
            id: None,
            tooltip: None,
            title: None,
            icon: None,
            menu: None,
            show_menu_on_left_click: None,
            show_menu_on_right_click: None,
            icon_as_template: None,
            temp_dir_path: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TrayIcon {
    resource: Resource,
    pub id: String,
}

impl TrayIcon {
    pub fn rid(&self) -> u32 {
        self.resource.rid()
    }

    pub async fn get_by_id(id: impl Into<String>) -> crate::Result<Option<Self>> {
        let id = id.into();
        #[derive(Serialize)]
        struct Args<'a> {
            id: &'a str,
        }
        let rid: Option<f64> = ipc::invoke("plugin:tray|get_by_id", &Args { id: &id }).await?;
        Ok(rid.map(|rid| Self {
            resource: Resource::from_rid(rid as u32),
            id,
        }))
    }

    pub async fn remove_by_id(id: impl AsRef<str>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            id: &'a str,
        }
        ipc::invoke_void("plugin:tray|remove_by_id", &Args { id: id.as_ref() }).await
    }

    pub async fn new(options: TrayIconOptions) -> crate::Result<Self> {
        Self::with_action(options, |_| {}).await
    }

    pub async fn with_action<F>(options: TrayIconOptions, mut action: F) -> crate::Result<Self>
    where
        F: FnMut(TrayIconEvent) + 'static,
    {
        let channel = Channel::new(move |event| action(event))?;
        #[derive(Serialize)]
        struct Args<'a> {
            options: &'a TrayIconOptions,
            handler: &'a str,
        }
        let (rid, id): (f64, String) = ipc::invoke(
            "plugin:tray|new",
            &Args {
                options: &options,
                handler: channel.token(),
            },
        )
        .await?;
        std::mem::forget(channel);
        Ok(Self {
            resource: Resource::from_rid(rid as u32),
            id,
        })
    }

    pub async fn set_icon(&self, icon: Option<u32>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            icon: Option<u32>,
        }
        ipc::invoke_void(
            "plugin:tray|set_icon",
            &Args {
                rid: self.rid(),
                icon,
            },
        )
        .await
    }

    /// Sets a template icon. macOS recolors it for the menu bar. Tauri 2.13.
    pub async fn set_icon_templated(&self, icon: Option<u32>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            icon: Option<u32>,
        }
        ipc::invoke_void(
            "plugin:tray|set_icon_templated",
            &Args {
                rid: self.rid(),
                icon,
            },
        )
        .await
    }

    /// Sets the icon and its template flag together. macOS only. Deprecated upstream in favor of [`Self::set_icon_templated`].
    pub async fn set_icon_with_as_template(
        &self,
        icon: Option<u32>,
        as_template: bool,
    ) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            icon: Option<u32>,
            #[serde(rename = "asTemplate")]
            as_template: bool,
        }
        ipc::invoke_void(
            "plugin:tray|set_icon_with_as_template",
            &Args {
                rid: self.rid(),
                icon,
                as_template,
            },
        )
        .await
    }

    pub async fn set_native_icon(&self, icon: impl AsRef<str>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            icon: &'a str,
        }
        ipc::invoke_void(
            "plugin:tray|set_native_icon",
            &Args {
                rid: self.rid(),
                icon: icon.as_ref(),
            },
        )
        .await
    }

    pub async fn set_menu(&self, menu: Option<MenuRef>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            menu: Option<MenuRef>,
        }
        ipc::invoke_void(
            "plugin:tray|set_menu",
            &Args {
                rid: self.rid(),
                menu,
            },
        )
        .await
    }

    pub async fn set_tooltip(&self, tooltip: Option<&str>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            tooltip: Option<&'a str>,
        }
        ipc::invoke_void(
            "plugin:tray|set_tooltip",
            &Args {
                rid: self.rid(),
                tooltip,
            },
        )
        .await
    }

    pub async fn set_title(&self, title: Option<&str>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            title: Option<&'a str>,
        }
        ipc::invoke_void(
            "plugin:tray|set_title",
            &Args {
                rid: self.rid(),
                title,
            },
        )
        .await
    }

    pub async fn set_visible(&self, visible: bool) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            visible: bool,
        }
        ipc::invoke_void(
            "plugin:tray|set_visible",
            &Args {
                rid: self.rid(),
                visible,
            },
        )
        .await
    }

    pub async fn set_temp_dir_path(&self, path: Option<&str>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            path: Option<&'a str>,
        }
        ipc::invoke_void(
            "plugin:tray|set_temp_dir_path",
            &Args {
                rid: self.rid(),
                path,
            },
        )
        .await
    }

    pub async fn set_icon_as_template(&self, as_template: bool) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            #[serde(rename = "asTemplate")]
            as_template: bool,
        }
        ipc::invoke_void(
            "plugin:tray|set_icon_as_template",
            &Args {
                rid: self.rid(),
                as_template,
            },
        )
        .await
    }

    pub async fn set_show_menu_on_left_click(&self, show: bool) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            #[serde(rename = "showMenuOnLeftClick")]
            show_menu_on_left_click: bool,
        }
        ipc::invoke_void(
            "plugin:tray|set_show_menu_on_left_click",
            &Args {
                rid: self.rid(),
                show_menu_on_left_click: show,
            },
        )
        .await
    }

    pub async fn set_show_menu_on_right_click(&self, show: bool) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            #[serde(rename = "showMenuOnRightClick")]
            show_menu_on_right_click: bool,
        }
        ipc::invoke_void(
            "plugin:tray|set_show_menu_on_right_click",
            &Args {
                rid: self.rid(),
                show_menu_on_right_click: show,
            },
        )
        .await
    }

    pub async fn show_menu(&self) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        ipc::invoke_void("plugin:tray|show_menu", &Args { rid: self.rid() }).await
    }

    pub async fn close(self) -> crate::Result<()> {
        self.resource.close().await
    }
}
