// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::Client;

pub struct Who {
    pub first: String,
    pub last: String,
    pub user: Option<String>,
    pub bot: bool,
}

impl Who {
    pub fn bare(id: i64) -> Who {
        Who { first: id.to_string(), last: String::new(), user: None, bot: false }
    }
}

pub async fn lookup(cl: &Client, id: i64) -> Who {
    let found = cl.get_users_by_id(&[id]).await.ok().and_then(|v| v.into_iter().next().flatten());
    match found {
        Some(u) => Who {
            first: u.first_name().unwrap_or_default().to_string(),
            last: u.last_name().unwrap_or_default().to_string(),
            user: u.username().map(str::to_string),
            bot: u.bot(),
        },
        None => Who::bare(id),
    }
}
