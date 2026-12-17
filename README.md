# warden

A Rust-based Telegram supergroup management bot built with Ferogram and MongoDB.

It handles the usual group chores: bans, mutes, warns, purges, welcome and goodbye messages, filters, locks, captcha, raid protection, anti-spam, night mode, repeating messages, and an action log channel. Everything is stored in a database, so a restart loses nothing. You can also manage any group you admin from a private chat with the bot, using `/connect`.

## Run

Copy `.env.example` to `.env` and fill it in. `API_ID` and `API_HASH` come from my.telegram.org, the token from @BotFather, and and the storage is one of two:

- `DATABASE_URL`: any PostgreSQL, including Neon. Use the connection string from the Neon dashboard (keep `sslmode=require`). Tables are created on first start.
- `MONGODB_URI`: MongoDB Atlas or your own server (`mongodb+srv://` and plain `mongodb://` both work).

If both are set, `DATABASE_URL` wins. The bot only touches the database when something changes or something is due, so a Neon database can still auto-suspend while the bot is idle.

Set `PORT` if your host wants an open port. The bot then answers `GET /health` with 200.

Prebuilt binaries for Linux, Android (Termux), macOS and Windows come from the Releases page. Maintainers publish one by running the `release` workflow manually.

Or build it yourself. Add the bot to a supergroup as an admin, then:

```
cargo run --release
```

The process exits if Telegram's update stream ends, so run it under Docker with `--restart always` or systemd. A `Dockerfile` is included.

## Using it

Send `/help` to the bot. It opens a button menu that explains every command and links to a settings browser, so you can change most things without typing. `/settings` opens the browser directly.

Welcome messages, filters and repeating messages take HTML, Markdown (start the text with `md`) or any media. Placeholders are `{first} {last} {full} {username} {mention} {id} {group} {link} {count} {date}`, and buttons are written as `{btn:Label|https://url}`, with buttons on the same line forming one row.

A filter matches as a whole word anywhere in a message. Use `*` for partial matches, and quotes for several words: `/filter "good morning" hello`.

## Moderation extras

- `/setlog @channel` sends bans, mutes, warns, purges, spam hits, raids and similar events to a channel. `/history @user` lists the last actions on someone, with the admin and reason. `/unsetlog` turns it off.
- `/spam` turns on repeat detection, emoji and mention limits and forward bursts, with a choice of action: delete, warn, mute or ban.
- `/setgoodbye` works like `/setwelcome`. Kicks and bans done by the bot or its admins do not trigger it.
- `/disable report id` hides commands from non-admins; `/enable` brings them back.
- `/zombies` counts deleted accounts, `/zombies clean` removes them. It scans the 2000 most recent members, so very large groups need a few runs.
- `/settitle` and `/setdescription` change the group info.

## Layout

```
src/
  cmd/     commands, one file per group
  guard/   message filters: gmute, quiet, locks, words, flood, replies
  menu/    help and settings buttons
  conn/    group connections for private chat
  core/    caches, limiters, roles, helpers
  store/   storage trait with MongoDB and Postgres backends
  model/   settings and message types
  rich/    placeholders and sending
  event/   joins, welcome, captcha, raid
  sched/   repeats, night mode, captcha timeouts
```

## Things to know

- Supergroups only. Basic groups get a notice asking to upgrade.
- Purge deletes up to 1000 messages per command, one by one. Ferogram 0.6.8 has no public bulk delete that keeps its update state correct.
- `/pin` is silent, since loud pinning is not exposed.
- Media in welcome messages and filters is stored by file id. If the file reference expires, the bot re-reads the original message, so avoid deleting it.
- Unit tests cover the pure logic, and the Postgres backend has integration tests (run with `TEST_PG_URL` set and `cargo test -- --ignored`). The Telegram side and TLS to Neon are not covered by tests.

If `mongodb+srv://` fails on Termux, the bot retries with public DNS resolvers on its own. Use `--release`; debug builds are much heavier.

## Ideas / TODO
Notes, rules command, log channel, per-topic rules.

## License

Dual licensed under [MIT](LICENSE-MIT.txt) or [Apache-2.0](LICENSE-APACHE.txt), at your option.
