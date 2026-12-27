//! Resolve filesystem paths known to the Tauri backend.

use serde::Serialize;

use crate::ipc;

pub use crate::BaseDirectory;

async fn directory(directory: BaseDirectory) -> crate::Result<String> {
    #[derive(Serialize)]
    struct Args {
        directory: BaseDirectory,
    }
    ipc::invoke("plugin:path|resolve_directory", &Args { directory }).await
}

pub async fn app_config_dir() -> crate::Result<String> {
    directory(BaseDirectory::AppConfig).await
}
pub async fn app_data_dir() -> crate::Result<String> {
    directory(BaseDirectory::AppData).await
}
pub async fn app_local_data_dir() -> crate::Result<String> {
    directory(BaseDirectory::AppLocalData).await
}
pub async fn app_cache_dir() -> crate::Result<String> {
    directory(BaseDirectory::AppCache).await
}
pub async fn app_log_dir() -> crate::Result<String> {
    directory(BaseDirectory::AppLog).await
}
pub async fn audio_dir() -> crate::Result<String> {
    directory(BaseDirectory::Audio).await
}
pub async fn cache_dir() -> crate::Result<String> {
    directory(BaseDirectory::Cache).await
}
pub async fn config_dir() -> crate::Result<String> {
    directory(BaseDirectory::Config).await
}
pub async fn data_dir() -> crate::Result<String> {
    directory(BaseDirectory::Data).await
}
pub async fn desktop_dir() -> crate::Result<String> {
    directory(BaseDirectory::Desktop).await
}
pub async fn document_dir() -> crate::Result<String> {
    directory(BaseDirectory::Document).await
}
pub async fn download_dir() -> crate::Result<String> {
    directory(BaseDirectory::Download).await
}
pub async fn executable_dir() -> crate::Result<String> {
    directory(BaseDirectory::Executable).await
}
pub async fn font_dir() -> crate::Result<String> {
    directory(BaseDirectory::Font).await
}
pub async fn home_dir() -> crate::Result<String> {
    directory(BaseDirectory::Home).await
}
pub async fn local_data_dir() -> crate::Result<String> {
    directory(BaseDirectory::LocalData).await
}
pub async fn picture_dir() -> crate::Result<String> {
    directory(BaseDirectory::Picture).await
}
pub async fn public_dir() -> crate::Result<String> {
    directory(BaseDirectory::Public).await
}
pub async fn resource_dir() -> crate::Result<String> {
    directory(BaseDirectory::Resource).await
}
pub async fn runtime_dir() -> crate::Result<String> {
    directory(BaseDirectory::Runtime).await
}
pub async fn template_dir() -> crate::Result<String> {
    directory(BaseDirectory::Template).await
}
pub async fn video_dir() -> crate::Result<String> {
    directory(BaseDirectory::Video).await
}
pub async fn temp_dir() -> crate::Result<String> {
    directory(BaseDirectory::Temp).await
}

pub async fn resolve_resource(resource_path: impl AsRef<str>) -> crate::Result<String> {
    #[derive(Serialize)]
    struct Args<'a> {
        directory: BaseDirectory,
        path: &'a str,
    }
    ipc::invoke(
        "plugin:path|resolve_directory",
        &Args {
            directory: BaseDirectory::Resource,
            path: resource_path.as_ref(),
        },
    )
    .await
}

/// Added in Tauri 2.1. Resolves a sidecar name declared in `tauri.conf.json`.
pub async fn resolve_external_bin(name: impl AsRef<str>) -> crate::Result<String> {
    #[derive(Serialize)]
    struct Args<'a> {
        name: &'a str,
    }
    ipc::invoke(
        "plugin:path|resolve_external_bin",
        &Args {
            name: name.as_ref(),
        },
    )
    .await
}

pub fn sep() -> crate::Result<String> {
    ipc::path_sep()
}

pub fn delimiter() -> crate::Result<String> {
    ipc::path_delimiter()
}

pub async fn resolve_paths<I, S>(paths: I) -> crate::Result<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let paths: Vec<String> = paths
        .into_iter()
        .map(|path| path.as_ref().to_string())
        .collect();
    #[derive(Serialize)]
    struct Args {
        paths: Vec<String>,
    }
    ipc::invoke("plugin:path|resolve", &Args { paths }).await
}

pub async fn normalize(path: impl AsRef<str>) -> crate::Result<String> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
    }
    ipc::invoke(
        "plugin:path|normalize",
        &Args {
            path: path.as_ref(),
        },
    )
    .await
}

pub async fn join<I, S>(paths: I) -> crate::Result<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let paths: Vec<String> = paths
        .into_iter()
        .map(|path| path.as_ref().to_string())
        .collect();
    #[derive(Serialize)]
    struct Args {
        paths: Vec<String>,
    }
    ipc::invoke("plugin:path|join", &Args { paths }).await
}

pub async fn dirname(path: impl AsRef<str>) -> crate::Result<String> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
    }
    ipc::invoke(
        "plugin:path|dirname",
        &Args {
            path: path.as_ref(),
        },
    )
    .await
}

pub async fn extname(path: impl AsRef<str>) -> crate::Result<String> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
    }
    ipc::invoke(
        "plugin:path|extname",
        &Args {
            path: path.as_ref(),
        },
    )
    .await
}

pub async fn basename(path: impl AsRef<str>, ext: Option<&str>) -> crate::Result<String> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        ext: Option<&'a str>,
    }
    ipc::invoke(
        "plugin:path|basename",
        &Args {
            path: path.as_ref(),
            ext,
        },
    )
    .await
}

pub async fn is_absolute(path: impl AsRef<str>) -> crate::Result<bool> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
    }
    ipc::invoke(
        "plugin:path|is_absolute",
        &Args {
            path: path.as_ref(),
        },
    )
    .await
}

/// Alias of [`resolve_paths`], matching the JavaScript `resolve` name.
pub async fn resolve<I, S>(paths: I) -> crate::Result<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    resolve_paths(paths).await
}
