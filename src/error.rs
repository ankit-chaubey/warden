// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::InvocationError;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Tg(#[from] InvocationError),
    #[error("storage: {0}")]
    Db(String),
    #[error("{0}")]
    User(String),
}

pub type Res<T> = Result<T, Error>;

pub fn user<T>(s: impl Into<String>) -> Res<T> {
    Err(Error::User(s.into()))
}

macro_rules! db_err {
    ($($t:ty),*) => {$(impl From<$t> for Error {
        fn from(e: $t) -> Self {
            Error::Db(e.to_string())
        }
    })*};
}

db_err!(mongodb::error::Error, tokio_postgres::Error, deadpool_postgres::PoolError, serde_json::Error);

const KNOWN: [(&str, &str); 10] = [
    ("CHAT_ADMIN_REQUIRED", "I need admin rights with that permission."),
    ("USER_ADMIN_INVALID", "I cannot act on that admin."),
    ("USER_NOT_PARTICIPANT", "That user is not in the chat."),
    ("PARTICIPANT_ID_INVALID", "I cannot find that user in this chat."),
    ("USER_ID_INVALID", "Unknown user."),
    ("CHAT_NOT_MODIFIED", "Nothing changed."),
    ("RIGHT_FORBIDDEN", "I am not allowed to grant that."),
    ("USER_CREATOR", "The owner cannot be targeted."),
    ("MESSAGE_ID_INVALID", "That message is gone."),
    ("CHANNEL_PRIVATE", "I cannot access this chat."),
];

impl Error {
    pub fn say(&self) -> Option<String> {
        match self {
            Error::User(s) => Some(s.clone()),
            Error::Tg(e) => KNOWN.iter().find(|(k, _)| e.is(k)).map(|(_, m)| (*m).to_string()),
            Error::Db(_) => Some("Storage is busy, try again.".into()),
        }
    }

    pub fn quiet(&self) -> bool {
        matches!(self, Error::Tg(e) if e.is("MESSAGE_NOT_MODIFIED") || e.is("MESSAGE_DELETE_FORBIDDEN"))
    }
}
