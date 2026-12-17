## Download and run

Native build of commit `@SHA@`. No Rust toolchain needed. Pick the archive for your system, extract it and start the binary.

| Platform | Archive |
| --- | --- |
| Linux x86_64 | `warden-x86_64-unknown-linux-musl.tar.gz` |
| Linux arm64 | `warden-aarch64-unknown-linux-musl.tar.gz` |
| Linux armv7 | `warden-armv7-unknown-linux-musleabihf.tar.gz` |
| Android arm64 (Termux) | `warden-aarch64-linux-android.tar.gz` |
| Android armv7 (Termux) | `warden-armv7-linux-androideabi.tar.gz` |
| macOS Intel | `warden-x86_64-apple-darwin.tar.gz` |
| macOS Apple silicon | `warden-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `warden-x86_64-pc-windows-msvc.zip` |
| Windows arm64 | `warden-aarch64-pc-windows-msvc.zip` |

You need `API_ID` and `API_HASH` from [my.telegram.org](https://my.telegram.org), a bot token from [@BotFather](https://t.me/BotFather), your own Telegram user id as `OWNER_ID`, and a database: `DATABASE_URL` for Postgres or Neon, or `MONGODB_URI` for MongoDB. The archive contains a `.env.example` with every setting.

### Linux, macOS and Termux

```bash
curl -LO https://github.com/@REPO@/releases/download/@TAG@/warden-x86_64-unknown-linux-musl.tar.gz
tar -xzf warden-*.tar.gz
cd warden-*/

export API_ID=12345 API_HASH=your_hash BOT_TOKEN=123:token OWNER_ID=111222333
export DATABASE_URL='postgresql://user:pass@host/db?sslmode=require'
./warden
```

Replace the archive name in the `curl` line with the one for your platform. If the file will not start, run `chmod +x warden`. On macOS, run `xattr -d com.apple.quarantine warden` if the download is blocked.

### Windows (PowerShell)

```powershell
Invoke-WebRequest https://github.com/@REPO@/releases/download/@TAG@/warden-x86_64-pc-windows-msvc.zip -OutFile warden.zip
Expand-Archive warden.zip .
cd warden-*

$env:API_ID = "12345"
$env:API_HASH = "your_hash"
$env:BOT_TOKEN = "123:token"
$env:OWNER_ID = "111222333"
$env:DATABASE_URL = "postgresql://user:pass@host/db?sslmode=require"
.\warden.exe
```

Add the bot to a supergroup as admin and send `/help`. The session file `warden.session` holds the login, so keep it private. Keep it on a persistent disk if you run in a container.

### Verify the download

Download `SHA256SUMS` from the assets below and run `sha256sum -c --ignore-missing SHA256SUMS` next to the archive.

## Changes
