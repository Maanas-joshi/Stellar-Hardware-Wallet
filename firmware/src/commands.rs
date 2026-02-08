use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Command {
    Ping,
    GetPublicKey,
    ShowQr,
    Sign {
        tx: String,
        chain: String,
        #[serde(default)]
        amount: Option<String>,
        #[serde(default)]
        recipient: Option<String>,
        #[serde(default)]
        tx_type: Option<String>,
    },
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Response {
    Pong { status: &'static str },
    PublicKey { public_key: String },
    Signature { signature: String },
    Error { error: String },
}

impl Response {
    pub fn pong() -> Self {
        Response::Pong { status: "pong" }
    }

    pub fn public_key(pk: &str) -> Self {
        Response::PublicKey { public_key: pk.to_string() }
    }

    pub fn signature(sig: &str) -> Self {
        Response::Signature { signature: sig.to_string() }
    }

    pub fn error(msg: &str) -> Self {
        Response::Error { error: msg.to_string() }
    }
}
