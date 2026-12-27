//! Open URLs and paths with the system handler.

use serde::Serialize;

pub async fn open_url(url: &str, with: Option<&str>) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        url: &'a str,
        #[serde(rename = "with", skip_serializing_if = "Option::is_none")]
        open_with: Option<&'a str>,
    }
    crate::ipc::invoke_void(
        "plugin:opener|open_url",
        &Args {
            url,
            open_with: with,
        },
    )
    .await
}

pub async fn open_path(path: &str, with: Option<&str>) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        #[serde(rename = "with", skip_serializing_if = "Option::is_none")]
        open_with: Option<&'a str>,
    }
    crate::ipc::invoke_void(
        "plugin:opener|open_path",
        &Args {
            path,
            open_with: with,
        },
    )
    .await
}

pub async fn reveal_item_in_dir<S: AsRef<str>>(paths: &[S]) -> crate::Result<()> {
    let paths: Vec<&str> = paths.iter().map(AsRef::as_ref).collect();
    #[derive(Serialize)]
    struct Args<'a> {
        paths: &'a [&'a str],
    }
    crate::ipc::invoke_void("plugin:opener|reveal_item_in_dir", &Args { paths: &paths }).await
}
