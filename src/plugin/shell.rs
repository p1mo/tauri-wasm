//! Spawn scoped child processes and open paths.
//!
//! `program` is the command name configured in the shell plugin scope, not a raw executable path.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

use crate::ipc::Channel;

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoding: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub process_group: Option<bool>,
    #[serde(skip_serializing_if = "is_false")]
    pub sidecar: bool,
}

impl SpawnOptions {
    pub fn sidecar() -> Self {
        Self {
            sidecar: true,
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Output {
    pub code: Option<i32>,
    pub signal: Option<i32>,
    pub stdout: Value,
    pub stderr: Value,
}

pub struct Command {
    program: String,
    args: Vec<String>,
    options: SpawnOptions,
}

impl Command {
    pub fn new(
        program: impl Into<String>,
        args: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            options: SpawnOptions::default(),
        }
    }

    pub fn sidecar(
        program: impl Into<String>,
        args: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            options: SpawnOptions::sidecar(),
        }
    }

    pub fn options(mut self, options: SpawnOptions) -> Self {
        let sidecar = self.options.sidecar || options.sidecar;
        self.options = options;
        self.options.sidecar = sidecar;
        self
    }

    pub async fn execute(&self) -> crate::Result<Output> {
        #[derive(Serialize)]
        struct Args<'a> {
            program: &'a str,
            args: &'a [String],
            options: &'a SpawnOptions,
        }
        crate::ipc::invoke(
            "plugin:shell|execute",
            &Args {
                program: &self.program,
                args: &self.args,
                options: &self.options,
            },
        )
        .await
    }

    pub async fn spawn<F>(self, mut on_event: F) -> crate::Result<Child>
    where
        F: FnMut(Value) + 'static,
    {
        let events = Channel::new(move |event| on_event(event))?;
        #[derive(Serialize)]
        struct Args<'a> {
            program: &'a str,
            args: &'a [String],
            options: &'a SpawnOptions,
            #[serde(rename = "onEvent")]
            on_event: &'a str,
        }
        let pid: f64 = crate::ipc::invoke(
            "plugin:shell|spawn",
            &Args {
                program: &self.program,
                args: &self.args,
                options: &self.options,
                on_event: events.token(),
            },
        )
        .await?;
        Ok(Child {
            pid: pid as u32,
            _events: events,
        })
    }
}

pub struct Child {
    pub pid: u32,
    _events: Channel<Value>,
}

impl Child {
    pub async fn write<B: Serialize>(&self, buffer: &B) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a, B> {
            pid: u32,
            buffer: &'a B,
        }
        crate::ipc::invoke_void(
            "plugin:shell|stdin_write",
            &Args {
                pid: self.pid,
                buffer,
            },
        )
        .await
    }

    pub async fn kill(self) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            cmd: &'a str,
            pid: u32,
        }
        crate::ipc::invoke_void(
            "plugin:shell|kill",
            &Args {
                cmd: "killChild",
                pid: self.pid,
            },
        )
        .await
    }
}

pub async fn open(path: &str, open_with: Option<&str>) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
        #[serde(rename = "with", skip_serializing_if = "Option::is_none")]
        open_with: Option<&'a str>,
    }
    crate::ipc::invoke_void("plugin:shell|open", &Args { path, open_with }).await
}
