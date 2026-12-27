//! WebSocket client backed by the Rust plugin.

use serde::{Deserialize, Serialize};

use crate::ipc::Channel;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_buffer_size: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub write_buffer_size: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_write_buffer_size: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_message_size: Option<MessageLimit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_frame_size: Option<MessageLimit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_unmasked_frames: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Vec<(String, String)>>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum MessageLimit {
    Bytes(usize),
    None(&'static str),
}

impl MessageLimit {
    pub fn none() -> Self {
        Self::None("none")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CloseFrame {
    pub code: u16,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "PascalCase")]
pub enum Message {
    Text { data: String },
    Binary { data: Vec<u8> },
    Ping { data: Vec<u8> },
    Pong { data: Vec<u8> },
    Close { data: Option<CloseFrame> },
}

impl Message {
    pub fn text(data: impl Into<String>) -> Self {
        Self::Text { data: data.into() }
    }

    pub fn binary(data: impl Into<Vec<u8>>) -> Self {
        Self::Binary { data: data.into() }
    }
}

pub struct WebSocket {
    id: u32,
    _messages: Channel<Message>,
}

impl WebSocket {
    pub fn id(&self) -> u32 {
        self.id
    }

    pub async fn connect<F>(
        url: &str,
        config: Option<&ConnectionConfig>,
        on_message: F,
    ) -> crate::Result<Self>
    where
        F: FnMut(Message) + 'static,
    {
        let messages = Channel::new(on_message)?;
        #[derive(Serialize)]
        struct Args<'a> {
            url: &'a str,
            #[serde(rename = "onMessage")]
            on_message: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            config: Option<&'a ConnectionConfig>,
        }
        let id: f64 = crate::ipc::invoke(
            "plugin:websocket|connect",
            &Args {
                url,
                on_message: messages.token(),
                config,
            },
        )
        .await?;
        Ok(Self {
            id: id as u32,
            _messages: messages,
        })
    }

    pub async fn send(&self, message: &Message) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            id: u32,
            message: &'a Message,
        }
        crate::ipc::invoke_void(
            "plugin:websocket|send",
            &Args {
                id: self.id,
                message,
            },
        )
        .await
    }

    pub async fn send_text(&self, text: &str) -> crate::Result<()> {
        self.send(&Message::text(text)).await
    }

    pub async fn disconnect(&self) -> crate::Result<()> {
        self.send(&Message::Close {
            data: Some(CloseFrame {
                code: 1000,
                reason: "Disconnected by client".into(),
            }),
        })
        .await
    }
}
