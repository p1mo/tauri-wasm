//! Filesystem plugin. Paths must be allowed by the plugin scope.
//!
//! `write_file` and `write_text_file` send a raw byte body, matching the guest API.

use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

use crate::BaseDirectory;
use crate::ipc::{self, Channel, InvokeOptions, Resource};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum SeekMode {
    Start = 0,
    Current = 1,
    End = 2,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_dir: Option<BaseDirectory>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub write: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub append: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncate: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_new: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_dir: Option<BaseDirectory>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteFileOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub append: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_new: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_dir: Option<BaseDirectory>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInfo {
    pub is_file: bool,
    pub is_directory: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub mtime: Option<u64>,
    pub atime: Option<u64>,
    pub birthtime: Option<u64>,
    pub readonly: bool,
    pub file_attributes: Option<u32>,
    pub dev: Option<u64>,
    pub ino: Option<u64>,
    pub mode: Option<u32>,
    pub nlink: Option<u64>,
    pub uid: Option<u32>,
    pub gid: Option<u32>,
    pub rdev: Option<u64>,
    pub blksize: Option<u64>,
    pub blocks: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirEntry {
    pub name: String,
    pub is_directory: bool,
    pub is_file: bool,
    pub is_symlink: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recursive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_dir: Option<BaseDirectory>,
    /// Debounce window in milliseconds. Omit it for `watchImmediate` behavior by passing `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay_ms: Option<u64>,
}

pub struct FileHandle {
    resource: Resource,
}

impl FileHandle {
    pub fn rid(&self) -> u32 {
        self.resource.rid()
    }

    /// Reads up to `len` bytes. `None` is end of file.
    pub async fn read(&self, len: usize) -> crate::Result<Option<Vec<u8>>> {
        if len == 0 {
            return Ok(Some(Vec::new()));
        }
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            len: usize,
        }
        let data = load_bytes(
            "plugin:fs|read",
            &Args {
                rid: self.rid(),
                len,
            },
        )
        .await?;
        if data.len() < 8 {
            return Err(crate::Error::Command(
                "plugin:fs|read returned a short buffer".into(),
            ));
        }
        let (body, tail) = data.split_at(data.len() - 8);
        let mut nread = 0u64;
        for byte in tail {
            nread = nread * 256 + u64::from(*byte);
        }
        if nread == 0 {
            Ok(None)
        } else {
            Ok(Some(body.to_vec()))
        }
    }

    pub async fn seek(&self, offset: i64, whence: SeekMode) -> crate::Result<u64> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            offset: i64,
            whence: SeekMode,
        }
        ipc::invoke(
            "plugin:fs|seek",
            &Args {
                rid: self.rid(),
                offset,
                whence,
            },
        )
        .await
    }

    pub async fn stat(&self) -> crate::Result<FileInfo> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        ipc::invoke("plugin:fs|fstat", &Args { rid: self.rid() }).await
    }

    pub async fn truncate(&self, len: Option<u64>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            len: Option<u64>,
        }
        ipc::invoke_void(
            "plugin:fs|ftruncate",
            &Args {
                rid: self.rid(),
                len,
            },
        )
        .await
    }

    pub async fn write(&self, data: &[u8]) -> crate::Result<u64> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            data: &'a [u8],
        }
        ipc::invoke(
            "plugin:fs|write",
            &Args {
                rid: self.rid(),
                data,
            },
        )
        .await
    }

    pub async fn close(self) -> crate::Result<()> {
        self.resource.close().await
    }
}

pub async fn create(path: &str, options: Option<&BaseOptions>) -> crate::Result<FileHandle> {
    open_with("plugin:fs|create", path, options).await
}

pub async fn open(path: &str, options: Option<&OpenOptions>) -> crate::Result<FileHandle> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        options: Option<&'a OpenOptions>,
    }
    let rid: f64 = ipc::invoke("plugin:fs|open", &Args { path, options }).await?;
    Ok(FileHandle {
        resource: Resource::from_rid(rid as u32),
    })
}

async fn open_with(
    cmd: &str,
    path: &str,
    options: Option<&BaseOptions>,
) -> crate::Result<FileHandle> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        options: Option<&'a BaseOptions>,
    }
    let rid: f64 = ipc::invoke(cmd, &Args { path, options }).await?;
    Ok(FileHandle {
        resource: Resource::from_rid(rid as u32),
    })
}

pub async fn copy_file(
    from_path: &str,
    to_path: &str,
    from_base: Option<BaseDirectory>,
    to_base: Option<BaseDirectory>,
) -> crate::Result<()> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Options {
        #[serde(skip_serializing_if = "Option::is_none")]
        from_path_base_dir: Option<BaseDirectory>,
        #[serde(skip_serializing_if = "Option::is_none")]
        to_path_base_dir: Option<BaseDirectory>,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Args<'a> {
        from_path: &'a str,
        to_path: &'a str,
        options: Options,
    }
    ipc::invoke_void(
        "plugin:fs|copy_file",
        &Args {
            from_path,
            to_path,
            options: Options {
                from_path_base_dir: from_base,
                to_path_base_dir: to_base,
            },
        },
    )
    .await
}

pub async fn mkdir(
    path: &str,
    recursive: bool,
    base_dir: Option<BaseDirectory>,
) -> crate::Result<()> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Options {
        recursive: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        base_dir: Option<BaseDirectory>,
    }
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        options: Options,
    }
    ipc::invoke_void(
        "plugin:fs|mkdir",
        &Args {
            path,
            options: Options {
                recursive,
                base_dir,
            },
        },
    )
    .await
}

pub async fn read_dir(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<Vec<DirEntry>> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        options: BaseOptions,
    }
    ipc::invoke(
        "plugin:fs|read_dir",
        &Args {
            path,
            options: BaseOptions { base_dir },
        },
    )
    .await
}

pub async fn read_file(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<Vec<u8>> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        options: BaseOptions,
    }
    load_bytes(
        "plugin:fs|read_file",
        &Args {
            path,
            options: BaseOptions { base_dir },
        },
    )
    .await
}

pub async fn read_text_file(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<String> {
    let bytes = read_text_bytes(path, base_dir).await?;
    String::from_utf8(bytes).map_err(|err| crate::Error::Command(err.to_string()))
}

async fn read_text_bytes(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<Vec<u8>> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        options: BaseOptions,
    }
    load_bytes(
        "plugin:fs|read_text_file",
        &Args {
            path,
            options: BaseOptions { base_dir },
        },
    )
    .await
}

/// Reads every line. The file resource is closed when the iterator finishes or this future is dropped after the last line.
pub async fn read_text_file_lines(
    path: &str,
    base_dir: Option<BaseDirectory>,
) -> crate::Result<Vec<String>> {
    #[derive(Serialize)]
    struct Start<'a> {
        path: &'a str,
        options: BaseOptions,
    }
    let rid: f64 = ipc::invoke(
        "plugin:fs|read_text_file_lines",
        &Start {
            path,
            options: BaseOptions { base_dir },
        },
    )
    .await?;
    let rid = rid as u32;
    let mut lines = Vec::new();
    loop {
        #[derive(Serialize)]
        struct Next {
            rid: u32,
        }
        let bytes = load_bytes("plugin:fs|read_text_file_lines_next", &Next { rid }).await?;
        if bytes.is_empty() {
            break;
        }
        let done = *bytes.last().unwrap() == 1;
        if done {
            break;
        }
        let line = String::from_utf8_lossy(&bytes[..bytes.len() - 1]).into_owned();
        lines.push(line);
    }
    Ok(lines)
}

pub async fn remove(
    path: &str,
    recursive: bool,
    base_dir: Option<BaseDirectory>,
) -> crate::Result<()> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Options {
        recursive: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        base_dir: Option<BaseDirectory>,
    }
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        options: Options,
    }
    ipc::invoke_void(
        "plugin:fs|remove",
        &Args {
            path,
            options: Options {
                recursive,
                base_dir,
            },
        },
    )
    .await
}

pub async fn rename(
    old_path: &str,
    new_path: &str,
    old_base: Option<BaseDirectory>,
    new_base: Option<BaseDirectory>,
) -> crate::Result<()> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Options {
        #[serde(skip_serializing_if = "Option::is_none")]
        old_path_base_dir: Option<BaseDirectory>,
        #[serde(skip_serializing_if = "Option::is_none")]
        new_path_base_dir: Option<BaseDirectory>,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Args<'a> {
        old_path: &'a str,
        new_path: &'a str,
        options: Options,
    }
    ipc::invoke_void(
        "plugin:fs|rename",
        &Args {
            old_path,
            new_path,
            options: Options {
                old_path_base_dir: old_base,
                new_path_base_dir: new_base,
            },
        },
    )
    .await
}

pub async fn stat(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<FileInfo> {
    meta("plugin:fs|stat", path, base_dir).await
}

pub async fn lstat(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<FileInfo> {
    meta("plugin:fs|lstat", path, base_dir).await
}

async fn meta(cmd: &str, path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<FileInfo> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        options: BaseOptions,
    }
    ipc::invoke(
        cmd,
        &Args {
            path,
            options: BaseOptions { base_dir },
        },
    )
    .await
}

pub async fn truncate(path: &str, len: u64, base_dir: Option<BaseDirectory>) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        len: u64,
        options: BaseOptions,
    }
    ipc::invoke_void(
        "plugin:fs|truncate",
        &Args {
            path,
            len,
            options: BaseOptions { base_dir },
        },
    )
    .await
}

pub async fn write_file(
    path: &str,
    data: &[u8],
    options: Option<&WriteFileOptions>,
) -> crate::Result<()> {
    write_raw("plugin:fs|write_file", path, data, options).await
}

pub async fn write_text_file(
    path: &str,
    data: &str,
    options: Option<&WriteFileOptions>,
) -> crate::Result<()> {
    write_raw("plugin:fs|write_text_file", path, data.as_bytes(), options).await
}

async fn write_raw(
    cmd: &str,
    path: &str,
    data: &[u8],
    options: Option<&WriteFileOptions>,
) -> crate::Result<()> {
    let encoded = js_sys::encode_uri_component(path)
        .as_string()
        .unwrap_or_else(|| path.to_string());
    let options_header = match options {
        Some(options) => {
            serde_json::to_string(options).map_err(|err| crate::Error::Serde(err.to_string()))?
        }
        None => "undefined".into(),
    };
    let headers = InvokeOptions {
        headers: vec![("path".into(), encoded), ("options".into(), options_header)],
    };
    ipc::invoke_raw(cmd, data, Some(&headers)).await?;
    Ok(())
}

pub async fn exists(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<bool> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        options: BaseOptions,
    }
    ipc::invoke(
        "plugin:fs|exists",
        &Args {
            path,
            options: BaseOptions { base_dir },
        },
    )
    .await
}

pub async fn size(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<u64> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        options: BaseOptions,
    }
    ipc::invoke(
        "plugin:fs|size",
        &Args {
            path,
            options: BaseOptions { base_dir },
        },
    )
    .await
}

pub struct Watcher {
    resource: Resource,
    _events: Channel<serde_json::Value>,
}

impl Watcher {
    pub fn rid(&self) -> u32 {
        self.resource.rid()
    }

    pub async fn close(self) -> crate::Result<()> {
        self.resource.close().await
    }
}

pub async fn watch<F>(
    paths: &[&str],
    options: &WatchOptions,
    mut on_event: F,
) -> crate::Result<Watcher>
where
    F: FnMut(serde_json::Value) + 'static,
{
    let events = Channel::new(move |event| on_event(event))?;
    #[derive(Serialize)]
    struct Args<'a> {
        paths: &'a [&'a str],
        options: &'a WatchOptions,
        #[serde(rename = "onEvent")]
        on_event: &'a str,
    }
    let rid: f64 = ipc::invoke(
        "plugin:fs|watch",
        &Args {
            paths,
            options,
            on_event: events.token(),
        },
    )
    .await?;
    Ok(Watcher {
        resource: Resource::from_rid(rid as u32),
        _events: events,
    })
}

pub async fn start_accessing_security_scoped_resource(path: &str) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
    }
    ipc::invoke_void(
        "plugin:fs|start_accessing_security_scoped_resource",
        &Args { path },
    )
    .await
}

pub async fn stop_accessing_security_scoped_resource(path: &str) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
    }
    ipc::invoke_void(
        "plugin:fs|stop_accessing_security_scoped_resource",
        &Args { path },
    )
    .await
}

async fn load_bytes<A: Serialize>(cmd: &str, args: &A) -> crate::Result<Vec<u8>> {
    let value = ipc::invoke_js(cmd, args).await?;
    ipc::js_bytes(&value)
}
