//! RGBA images stored in the Tauri resource table.

use serde::Serialize;

use crate::ipc::{self, Resource};

/// An icon or image living in the Rust process.
#[derive(Clone, Debug)]
pub struct Image {
    resource: Resource,
}

impl Image {
    pub fn from_rid(rid: u32) -> Self {
        Self {
            resource: Resource::from_rid(rid),
        }
    }

    pub fn rid(&self) -> u32 {
        self.resource.rid()
    }

    pub async fn new(rgba: &[u8], width: u32, height: u32) -> crate::Result<Self> {
        #[derive(Serialize)]
        struct Args<'a> {
            rgba: &'a [u8],
            width: u32,
            height: u32,
        }
        let rid: f64 = ipc::invoke(
            "plugin:image|new",
            &Args {
                rgba,
                width,
                height,
            },
        )
        .await?;
        Ok(Self::from_rid(rid as u32))
    }

    pub async fn from_bytes(bytes: &[u8]) -> crate::Result<Self> {
        #[derive(Serialize)]
        struct Args<'a> {
            bytes: &'a [u8],
        }
        let rid: f64 = ipc::invoke("plugin:image|from_bytes", &Args { bytes }).await?;
        Ok(Self::from_rid(rid as u32))
    }

    pub async fn from_path(path: impl AsRef<str>) -> crate::Result<Self> {
        #[derive(Serialize)]
        struct Args<'a> {
            path: &'a str,
        }
        let rid: f64 = ipc::invoke(
            "plugin:image|from_path",
            &Args {
                path: path.as_ref(),
            },
        )
        .await?;
        Ok(Self::from_rid(rid as u32))
    }

    pub async fn rgba(&self) -> crate::Result<Vec<u8>> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        ipc::invoke("plugin:image|rgba", &Args { rid: self.rid() }).await
    }

    pub async fn size(&self) -> crate::Result<ImageSize> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        ipc::invoke("plugin:image|size", &Args { rid: self.rid() }).await
    }

    pub async fn close(self) -> crate::Result<()> {
        self.resource.close().await
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
pub struct ImageSize {
    pub width: u32,
    pub height: u32,
}
