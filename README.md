# warden

Group management bot for Telegram supergroups.

## Run

1. Copy `.env.example` to `.env` and fill it in. Get `API_ID` and `API_HASH` from my.telegram.org, the token from @BotFather.
2. Make the bot an admin in your supergroup (delete, ban, pin, invite rights as needed).
3. `cargo run --release`

The process exits if the update stream ends. Run it under Docker `--restart always` or systemd.

## Troubleshooting

- `mongodb+srv://` fails with a DNS error (where `/etc/resolv.conf` does not exist): the bot now retries with Cloudflare, Google and Quad9 resolvers on its own. The plain `mongodb://` string from Atlas also works.
- Run `cargo run --release` for normal use. Debug builds use much larger stack frames.
- The runtime uses 16 MB worker stacks.
- If it still crashes, run `RUST_LOG=debug RUST_BACKTRACE=full cargo run --release 2>&1 | tail -40` and look at the last lines before the crash.


## Menus

`/help` opens a nested button menu: pick a topic to read its commands, then jump from there to the matching settings panel. `/settings` (admins) opens the settings browser directly. Panels cover welcome, locks, flood, captcha, raid, warns, night mode and join approval, plus a read-only overview of everything. Each press checks the presser's admin right for that panel, and button clicks have their own rate limit.

## Connections

Manage groups from a private chat.

- `/connect` inside a group links it. In DM use `/connect <group id | @username | group name>`. Name search covers groups where the bot has already seen a command. If several match you get buttons.
- `/connections` or `/switch_connection` opens a paged list (4 per page) with name and id. Tap one to make it primary, use Previous and Next to page, Disconnect primary to drop it, Home to go back to the help menu.
- `/disconnect [id]` removes one.
- In DM, `/settings`, `/help` and the settings commands (welcome, filters, locks, antiflood, night, silence, repeat, export, import, joinlink, autoapprove, captcha, raid, warn limit and action) act on the primary group only. Every command still checks your live admin right in that group.

Connecting requires you to be an admin of the group and the bot to be a member. Up to 20 connections per user.

## Commands

See `/help` in the bot. Highlights:

- `/ban /unban /kick /mute /unmute [time] [reason]`
- `/promote [+right -right] [title text]`, `/demote`, `/title`, `/tag`
- `/pin /unpin /unpinall`
- `/purge` (reply), `/purge from` then `/purge to`, `/purge <id> <id>`, `/del`
- `/gmute /ungmute /gmuted` (sudo), `/addsudo /rmsudo` (owner)
- `/setwelcome`, `/filter`, `/blacklist`, `/lock`, `/allow`, `/antiflood`
- `/night 23:00 06:00 +5:30`, `/night mode lock`, `/silence 2h`
- `/repeat 6h [wipe] text`, `/export`, `/import`, `/joinlink`
- `/warn /unwarn /warns /resetwarns`, `/warnlimit 3`, `/warnaction mute 1d`
- `/captcha on`, `/captcha mode math`, `/captcha time 2m`
- `/raid on`, `/raid limit 8 30`, `/raid hold 10m`, `/raid act kick`, `/raid start|stop`
- `/report [reason]` (reply, any member)

Welcome, filters and repeat messages can carry a photo, sticker, gif, voice note, video, video note, audio or file. Reply to the media message with `/setwelcome` or `/filter text`, or send the media with the command as its caption. Any caption becomes the reply text (up to 1000 characters with media), and `{btn:...}` buttons still work. Stored media is re-sent by file id. If Telegram says the file reference expired, the bot re-reads the original message to refresh it, so keep the source message if you can.

Filters: `/filter text reply`, `/filter "two words" reply`, or reply to any message with `/filter text`. The text matches as a whole word inside any message or caption (use `*` for partial). The bot replies to the matching message instantly. It only holds back during a burst: more than 4 triggers from one user, or 8 in a chat, within a few seconds. `/remove text` deletes one, `/filters` lists them.

`/staff` lists the owner and admins with their titles. `/reload` (admins) refreshes the admin cache and group title. `/id` shows your user id and the group id, or in reply to a message the sender's id, the message id and the group id. In private chat there is no group id.

Welcome and filter text accepts HTML from Telegram formatting, or start with `md` for Markdown.
Buttons: `{btn:Label|https://url}`. Same line, same row.

## Stability

- Commands pass a per-user token bucket. Repeat offenders are ignored for 30s, 2m, 10m, 1h, 6h. Bans survive restarts.
- Handlers run under a 128 worker cap and a 45s timeout. Overflow is dropped and counted in `/status`.
- Settings are cached in memory and written through to MongoDB.
- Captcha challenges live in MongoDB with a due time. A sweeper kicks users who never answer, even across restarts.
- Warn counts are incremented atomically in MongoDB.
- Raid detection counts distinct joins per chat. At the limit it acts on every joiner in the window and blocks new joins and join requests for the hold time. Joins added by an admin skip it.
- Repeat messages are claimed atomically in MongoDB, so restarts and duplicates are safe.
- FLOOD_WAIT is handled by ferogram's retry policy.

## Things to know

- Supergroups only. Basic groups get a notice asking to upgrade.
- Purge deletes up to 1000 messages per command, one by one.
- `/pin` is silent, since loud pinning is not exposed.
- Media in welcome messages and filters is stored by file id. If the file reference expires, the bot re-reads the original message, so avoid deleting it.
- Unit tests cover the pure logic. The Telegram side is not covered by tests.

If `mongodb+srv://` fails on Termux, the bot retries with public DNS resolvers on its own. Use `--release`; debug builds are much heavier.

## Ideas / TODO

Notes, rules command, log channel, per-topic rules.

## License

Dual licensed under [MIT](LICENSE-MIT.txt) or [Apache-2.0](LICENSE-APACHE.txt), at your option.
