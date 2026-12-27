//! Menus and menu items. Each item is a resource id plus a kind tag.

use serde::Serialize;

use crate::ipc::{self, Channel, Resource};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum MenuKind {
    Menu,
    Submenu,
    MenuItem,
    Predefined,
    Check,
    Icon,
}

impl MenuKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Menu => "Menu",
            Self::Submenu => "Submenu",
            Self::MenuItem => "MenuItem",
            Self::Predefined => "Predefined",
            Self::Check => "Check",
            Self::Icon => "Icon",
        }
    }
}

/// Existing item passed to `append` / `new`: `[rid, kind]`.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct MenuRef(pub u32, pub &'static str);

#[derive(Clone, Debug)]
pub struct MenuItem {
    resource: Resource,
    kind: &'static str,
    id: String,
}

impl MenuItem {
    pub fn from_parts(rid: u32, kind: &'static str, id: impl Into<String>) -> Self {
        Self {
            resource: Resource::from_rid(rid),
            kind,
            id: id.into(),
        }
    }

    pub fn rid(&self) -> u32 {
        self.resource.rid()
    }

    pub fn kind(&self) -> &'static str {
        self.kind
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn as_ref(&self) -> MenuRef {
        MenuRef(self.rid(), self.kind)
    }

    pub async fn close(self) -> crate::Result<()> {
        self.resource.close().await
    }

    async fn create(kind: MenuKind, options: &impl Serialize) -> crate::Result<Self> {
        let channel = Channel::<String>::new(|_| {})?;
        #[derive(Serialize)]
        struct Args<'a, T> {
            kind: &'a str,
            options: &'a T,
            handler: &'a str,
        }
        let (rid, id): (f64, String) = ipc::invoke(
            "plugin:menu|new",
            &Args {
                kind: kind.as_str(),
                options,
                handler: channel.token(),
            },
        )
        .await?;
        // The channel has to outlive the item. Leak it; `close` drops the resource, and the
        // callback is unregistered when the channel would drop. Keep it alive for the item.
        std::mem::forget(channel);
        Ok(Self::from_parts(rid as u32, kind.as_str(), id))
    }

    pub async fn text(&self) -> crate::Result<String> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            kind: &'a str,
        }
        ipc::invoke(
            "plugin:menu|text",
            &Args {
                rid: self.rid(),
                kind: self.kind,
            },
        )
        .await
    }

    pub async fn set_text(&self, text: impl AsRef<str>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            kind: &'a str,
            text: &'a str,
        }
        ipc::invoke_void(
            "plugin:menu|set_text",
            &Args {
                rid: self.rid(),
                kind: self.kind,
                text: text.as_ref(),
            },
        )
        .await
    }

    pub async fn is_enabled(&self) -> crate::Result<bool> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            kind: &'a str,
        }
        ipc::invoke(
            "plugin:menu|is_enabled",
            &Args {
                rid: self.rid(),
                kind: self.kind,
            },
        )
        .await
    }

    pub async fn set_enabled(&self, enabled: bool) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            kind: &'a str,
            enabled: bool,
        }
        ipc::invoke_void(
            "plugin:menu|set_enabled",
            &Args {
                rid: self.rid(),
                kind: self.kind,
                enabled,
            },
        )
        .await
    }

    pub async fn set_accelerator(&self, accelerator: Option<&str>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            kind: &'a str,
            accelerator: Option<&'a str>,
        }
        ipc::invoke_void(
            "plugin:menu|set_accelerator",
            &Args {
                rid: self.rid(),
                kind: self.kind,
                accelerator,
            },
        )
        .await
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct MenuItemOptions {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accelerator: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CheckMenuItemOptions {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accelerator: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MenuOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<MenuRef>>,
}

impl MenuItem {
    pub async fn menu_item(options: &MenuItemOptions) -> crate::Result<Self> {
        Self::create(MenuKind::MenuItem, options).await
    }

    pub async fn check(options: &CheckMenuItemOptions) -> crate::Result<Self> {
        Self::create(MenuKind::Check, options).await
    }

    pub async fn menu(options: &MenuOptions) -> crate::Result<Self> {
        Self::create(MenuKind::Menu, options).await
    }

    pub async fn submenu(text: impl Into<String>, items: &[MenuRef]) -> crate::Result<Self> {
        #[derive(Serialize)]
        struct Opts<'a> {
            text: String,
            items: &'a [MenuRef],
        }
        Self::create(
            MenuKind::Submenu,
            &Opts {
                text: text.into(),
                items,
            },
        )
        .await
    }

    pub async fn is_checked(&self) -> crate::Result<bool> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        ipc::invoke("plugin:menu|is_checked", &Args { rid: self.rid() }).await
    }

    pub async fn set_checked(&self, checked: bool) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            checked: bool,
        }
        ipc::invoke_void(
            "plugin:menu|set_checked",
            &Args {
                rid: self.rid(),
                checked,
            },
        )
        .await
    }

    pub async fn append(&self, item: &MenuItem) -> crate::Result<()> {
        self.insert_at("plugin:menu|append", None, item).await
    }

    pub async fn prepend(&self, item: &MenuItem) -> crate::Result<()> {
        self.insert_at("plugin:menu|prepend", None, item).await
    }

    pub async fn insert(&self, item: &MenuItem, position: usize) -> crate::Result<()> {
        self.insert_at("plugin:menu|insert", Some(position), item)
            .await
    }

    pub async fn remove(&self, item: &MenuItem) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            kind: &'a str,
            item: MenuRef,
        }
        ipc::invoke_void(
            "plugin:menu|remove",
            &Args {
                rid: self.rid(),
                kind: self.kind,
                item: item.as_ref(),
            },
        )
        .await
    }

    pub async fn popup(&self, window: Option<&str>, at: Option<(f64, f64)>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Position {
            x: f64,
            y: f64,
        }
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            kind: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            window: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            position: Option<Position>,
        }
        ipc::invoke_void(
            "plugin:menu|popup",
            &Args {
                rid: self.rid(),
                kind: self.kind,
                window,
                position: at.map(|(x, y)| Position { x, y }),
            },
        )
        .await
    }

    pub async fn set_as_app_menu(&self) -> crate::Result<Option<MenuItem>> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        let previous: Option<(f64, String)> =
            ipc::invoke("plugin:menu|set_as_app_menu", &Args { rid: self.rid() }).await?;
        Ok(previous.map(|(rid, id)| MenuItem::from_parts(rid as u32, MenuKind::Menu.as_str(), id)))
    }

    pub async fn set_as_window_menu(
        &self,
        window: Option<&str>,
    ) -> crate::Result<Option<MenuItem>> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            window: Option<&'a str>,
        }
        let previous: Option<(f64, String)> = ipc::invoke(
            "plugin:menu|set_as_window_menu",
            &Args {
                rid: self.rid(),
                window,
            },
        )
        .await?;
        Ok(previous.map(|(rid, id)| MenuItem::from_parts(rid as u32, MenuKind::Menu.as_str(), id)))
    }

    /// macOS: use this submenu as the application Window menu.
    pub async fn set_as_windows_menu_for_nsapp(&self) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        ipc::invoke_void(
            "plugin:menu|set_as_windows_menu_for_nsapp",
            &Args { rid: self.rid() },
        )
        .await
    }

    /// macOS: use this submenu as the application Help menu.
    pub async fn set_as_help_menu_for_nsapp(&self) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        ipc::invoke_void(
            "plugin:menu|set_as_help_menu_for_nsapp",
            &Args { rid: self.rid() },
        )
        .await
    }

    pub async fn set_icon(&self, icon: u32) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            kind: &'a str,
            icon: u32,
        }
        ipc::invoke_void(
            "plugin:menu|set_icon",
            &Args {
                rid: self.rid(),
                kind: self.kind,
                icon,
            },
        )
        .await
    }

    async fn insert_at(
        &self,
        cmd: &str,
        position: Option<usize>,
        item: &MenuItem,
    ) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            kind: &'a str,
            item: MenuRef,
            #[serde(skip_serializing_if = "Option::is_none")]
            position: Option<usize>,
        }
        ipc::invoke_void(
            cmd,
            &Args {
                rid: self.rid(),
                kind: self.kind,
                item: item.as_ref(),
                position,
            },
        )
        .await
    }
}
