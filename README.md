# tg-media-bot

[![CI](https://github.com/antlis/tg-media-bot/actions/workflows/ci.yml/badge.svg)](https://github.com/antlis/tg-media-bot/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

**🌐 [Website & overview](https://antlis.is-a.dev/tg-media-bot/)**

[**English**](README.md) · [Русский](docs/README.ru.md) · [Українська](docs/README.uk.md) · [Español](docs/README.es.md)

![Demo](assets/demo.gif)

A fast, lightweight and reliable self-hosted Telegram bot written in **Rust** that downloads video and audio from social networks and video hosting sites, also accepts Telegram attachments forwarded or sent directly to it, and sends the result straight back into the chat.

The bot is built for maximum performance and minimal resource use: it idles at around **4.5 MB RAM**, strictly supervises child processes, protects the server from overload and OOM, and supports sending files up to **2 GB per message** — larger media is split into parts automatically.

---

## Features

- ⚡ **High speed, low memory** — Rust core with an async runtime. The bot stays stable even on the cheapest VPS plans.
- 📦 **Files up to 2 GB per message** — a bundled local Telegram Bot API server bypasses the standard 50 MB limit; larger videos and audio are split into parts and sent as separate messages.
- 🎯 **Quality picker** — interactive buttons for links (max, 1080p, 720p, 480p, 360p, or audio-only; set `MAX_HEIGHT=1440` for 2K) and forwarded video/audio (best quality or audio-only). Forwarded photos download immediately. Pin a default for links with `/quality`.
- 📎 **Direct Telegram forwarding & replies** — in private chats, send or forward a photo, video, audio file, voice message or document straight to the bot and it downloads automatically. In groups, reply to the media message while mentioning the bot (or address the bot) to download it. You can also reply to an existing media message with an `@` mention to grab its attachment. No link is needed; generic/opaque attachment names are omitted from captions.
- 🚀 **Smart cache (instant delivery)** — previously downloaded media is resent instantly by `file_id`, with no re-download. Links are normalized (YouTube Shorts, X/Twitter posts, …) so duplicates are detected before a download even starts.
- 🧹 **Clean chat** — service messages ("Downloading…"), the quality menu and the original link message are deleted after a successful upload; the source link and title stay in the file caption.
- 🏷️ **Optional attribution** — append a configurable promo line beneath media captions (`ATTRIBUTION_ENABLED`, `ATTRIBUTION_TEXT`), including cached downloads; hidden in minimal mode.
- 👥 **Fair queueing** — a personal queue per user, so one spammer can't lock everyone else out.
- 🌐 **Multilingual** — English, Russian, Ukrainian, Spanish, Portuguese, Indonesian, Hindi, Arabic, Turkish and Persian, auto-detected from the Telegram client and switchable via `/lang`.
- 🛡️ **Security** — user allowlist (`ALLOWED_USERS`), SSRF protection (requests to private networks and `localhost` are blocked).

---

## Supported sites

Thanks to the `yt-dlp` engine the bot supports **1000+ services**, including:

- **YouTube** (videos, Shorts, playlists, YouTube Music)
- **TikTok** (video and sound)
- **Instagram** (Reels, posts, stories)
- **X (Twitter)** (video and GIFs)
- **Reddit** (video with sound)
- **Telegram** (public post links, private `t.me/c/...` links for chats the bot belongs to, and media forwarded directly to the bot — private links require the bot to be a member and the message to still exist)
- **VK & Rutube** (including VK audio track links via `vk.ru`/`vk.com`)
- **Spotify** (track links resolved by searching the title on YouTube; DRM-free audio is not available from Spotify itself)
- **Twitch** (clips and VODs)
- **Vimeo, SoundCloud, Pinterest** and many more

*If a site isn't supported by yt-dlp, the bot can be extended with external plugins.*

---

## Quick start on a VPS (Docker)

Any server running Linux (Ubuntu / Debian) is fine.

### Install in 5 steps

1. **Connect to your server over SSH:**
   ```bash
   ssh root@your.server.ip
   ```

2. **Install Docker** (if not installed yet):
   ```bash
   curl -fsSL https://get.docker.com | sh
   ```

3. **Create a bot directory and download the configs:**
   ```bash
   mkdir -p tg-media-bot && cd tg-media-bot
   curl -fSL https://raw.githubusercontent.com/antlis/tg-media-bot/master/docker-compose.yml -o docker-compose.yml
   curl -fSL https://raw.githubusercontent.com/antlis/tg-media-bot/master/.env.example -o .env
   ```

4. **Fill in `.env`:**
   ```bash
   nano .env
   ```
   Minimum required settings:
   - `BOT_TOKEN` — bot token from [@BotFather](https://t.me/BotFather).
   - `ALLOWED_USERS` — your Telegram ID(s), comma-separated (find yours via [@userinfobot](https://t.me/userinfobot)), so only you or your friends can use the bot. Leave empty to open access to everyone.
   - `TELEGRAM_API_ID` and `TELEGRAM_API_HASH` — from [my.telegram.org/apps](https://my.telegram.org/apps). Needed for uploads up to **2 GB per message** via the local Bot API server (larger media is split into parts).

   > 💡 **Simplified run without API ID/Hash (50 MB per-message limit):**
   > If you don't need 2 GB messages, remove the `telegram-bot-api` service and the `API_SERVER_URL` / `LOCAL_API_SHARED_FILES` lines from `docker-compose.yml`. Only `BOT_TOKEN` and `ALLOWED_USERS` are required then; larger media is still split into 50 MB parts.

5. **Start the bot:**
   ```bash
   docker compose up -d
   docker compose logs -f bot
   ```

### Alternative ways to run

<details>
<summary><b>Build locally from source (Docker)</b></summary>

```bash
git clone https://github.com/antlis/tg-media-bot.git
cd tg-media-bot
cp .env.example .env
nano .env
docker compose up -d --build
docker compose logs -f bot
```
</details>

<details>
<summary><b>Run without Docker (systemd)</b></summary>

Requires `yt-dlp`, `ffmpeg`, `ffprobe` on `PATH`, plus `deno` for YouTube:

```bash
cargo build --release
sudo install -m755 target/release/tg-media-bot /usr/local/bin/
sudo install -Dm600 .env /etc/tg-media-bot/env
sudo cp packaging/tg-media-bot.service /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now tg-media-bot
```
</details>

<details>
<summary><b>Install with Nix</b></summary>

```bash
nix run github:antlis/tg-media-bot        # BOT_TOKEN etc. come from the environment
nix develop                              # dev shell: cargo + yt-dlp + ffmpeg + deno
devenv shell                             # same, via the devenv CLI
devenv tasks run cargo:fmt               # format; also cargo:lint / cargo:test
devenv tasks run cargo:check             # fmt --check + clippy + tests
```

For home-manager, import `homeManagerModules.default` and enable
`services.tg-media-bot` — it runs a user service, keeps state under
`~/.local/state/tg-media-bot`, and reads `BOT_TOKEN` from `environmentFile`
(extra env vars go in `settings`). Don't run the Nix bot and the Docker `bot`
container on the same token at once — they'd poll the same token.
</details>


---

## Updating the bot

If the bot runs via **Docker Compose** (the standard way):

```bash
cd tg-media-bot
docker compose pull && docker compose up -d
```

> *Note: the `yt-dlp` engine inside the container also updates itself automatically once a day (when no downloads are active).*

<details>
<summary><b>When installed from source</b></summary>

**Docker (local build):**
```bash
cd tg-media-bot
git pull
docker compose up -d --build
```

**systemd:**
```bash
cd tg-media-bot
git pull
cargo build --release
sudo install -m755 target/release/tg-media-bot /usr/local/bin/
sudo systemctl restart tg-media-bot
```

**Nix:**
```bash
nix run github:antlis/tg-media-bot   # flakes pin nixpkgs; `nix flake update` bumps them
```

</details>

---

## Localized bot profile

Telegram can show a localized bot name, About text and description based on the user's client language. Apply the bundled profile (default English plus RU, UK, ES, PT, ID, HI, AR, TR and FA) with:

```bash
BOT_TOKEN=123:abc python3 scripts/localize-bot.py
```

Edit `PROFILES` in the script to customize metadata for your deployment, or run it with `--dry-run` to validate lengths. This only changes Telegram profile metadata; the bot interface and command menu use the same 10 languages and follow `/lang`.

---

## Bot commands

| Command | Description |
|---|---|
| *a media link* | The bot offers a quality choice and queues the download |
| *a forwarded, sent, or replied-to attachment* | Photos are downloaded immediately; video, audio, voice messages and documents offer best quality or audio-only |
| `/start`, `/lang` | Pick the interface language (EN, RU, UK, ES, PT, ID, HI, AR, TR, FA) |
| `/help` | Overview of features and the server's current limits |
| `/support` | Open the configured support community link (when `SUPPORT_URL` is set) |
| `/quality` | Pin a default quality (or go back to asking per message) |
| `/formats <link>` | Force a quality choice (even if a default is saved) |
| `/status` | Your queue state and active download IDs |
| `/cancel [id]` / `/cancel all` | Cancel one download or your whole queue |
| `/clear [n]` | Delete the bot's last `n` messages in the chat (default 100) |
| `/minimal on\|off` | Minimalist mode (no progress statuses, verbose captions or titles in the quality picker) |
| `/topic lock\|unlock\|status` | Restrict the bot to one forum topic in a supergroup |
| `/stats`, `/admin` | CPU, memory, disk and queue monitoring *(admins only)* |
| `/cleancache` | Force-clear the saved `file_id` cache *(admins only)* |
| `/broadcast <text>` | Send a system message to all active chats *(admins only)* |

### Groups

When an allowed user (`ALLOWED_USERS`) messages the bot in a group, the group is activated and all its members can use the bot. So the bot reacts to plain links without an `@` mention, turn off **Group Privacy** in the bot's settings via [@BotFather](https://t.me/BotFather). In groups, forwarded messages and direct media are only handled when you reply to the bot or mention it with `@`; you can also reply to an existing media message while mentioning the bot to download that attachment. Plain links in active groups still work as before.

---

## Main configuration (`.env`)

Detailed comments for every option live in [.env.example](.env.example).

| Variable | Default | Description |
|---|---|---|
| `BOT_TOKEN` | — | Telegram bot token |
| `ALLOWED_USERS` | — | Comma-separated user IDs with access |
| `ADMIN_USERS` | — | Bot admin IDs (stats, broadcast) |
| `MAX_PARALLEL_DOWNLOADS` | `1` | Simultaneous downloads for the whole bot |
| `USER_QUEUE_SIZE` | `100` | Max personal queue size per user |
| `RATE_LIMIT_PER_USER` | `1` | How many of one user's links download at once |
| `MAX_QUEUE_SIZE` | `1000` | Max size of the shared bot-wide queue |
| `MAX_FILE_SIZE_MB` | API limit | Max size of one uploaded part in MB; larger video/audio is split into parts (capped by Telegram: 50 public / 2000 local) |
| `API_LOCAL_FILES_DIR` | — | Host path of the local Bot API server's `/var/lib/telegram-bot-api` dir; required for private `t.me/c` links when the server runs in `--local` mode (Docker Compose mounts it at the same path automatically) |
| `MAX_DURATION_MIN` | `180` | Longest media duration in minutes (0 — no limit) |
| `MAX_HEIGHT` | `1080` | Max video height (`1440` for 2K; picker shows heights up to this) |
| `MIN_FREE_DISK_MB` | `300` | Minimum free disk before a download may start |
| `CHILD_NICE` | `10` | `yt-dlp`/`ffmpeg` process priority (0 — normal, 19 — lowest) |
| `BLOCK_PRIVATE_URLS` | `true` | Block links to private networks and `localhost` |
| `ATTRIBUTION_ENABLED` | `false` | Append a promo line beneath delivered media captions, including cached media (hidden in minimal mode) |
| `ATTRIBUTION_TEXT` | `📥 Downloaded via @media_dlx_bot` | Text appended when attribution is enabled |
| `SUPPORT_URL` | — | Optional support community URL; enables `/support` and the support button in `/start` |
| `METRICS_ENABLED` | `false` | Expose Prometheus metrics at `METRICS_ADDR/metrics` and `/healthz` |
| `METRICS_ADDR` | `127.0.0.1:9091` | Listen address for the metrics HTTP endpoint (keep on loopback unless Prometheus is remote) |
| `ALLOWED_DOMAINS` | built-in popular list | Domains the bot reacts to in unsolicited group messages. Comma-separated extras are added on top of defaults; `*` allows any URL. DMs and @mention/reply/command bypass the filter. |
| `MEDIA_PROXY_URL` | — | Proxy for yt-dlp downloads only; `PROXY_URL` still works as an alias |
| `TELEGRAM_API_PROXY_TYPE` | `http` | TDLib proxy type for the local Bot API server (`http` / `socks5` / `mtproto`) |
| `TELEGRAM_API_PROXY_SERVER` | — | Proxy host for the local Bot API server (no scheme) |
| `TELEGRAM_API_PROXY_PORT` | — | Proxy port for the local Bot API server (required with the host) |
| `TELEGRAM_API_PROXY_LOGIN` | — | Optional proxy login (unused for `mtproto`) |
| `TELEGRAM_API_PROXY_PASSWORD` | — | Optional proxy password (unused for `mtproto`) |
| `TELEGRAM_API_PROXY_SECRET` | — | Secret for `mtproto`, copied from a `t.me/proxy?server=…&port=…&secret=…` link |

An MTProto proxy link like `https://t.me/proxy?server=proxy.example.com&port=8888&secret=<secret>` maps to `TELEGRAM_API_PROXY_TYPE=mtproto`, `TELEGRAM_API_PROXY_SERVER=proxy.example.com`, `TELEGRAM_API_PROXY_PORT=8888` and `TELEGRAM_API_PROXY_SECRET=<secret>`.

---

## Monitoring & analytics

The bot exposes Prometheus-compatible metrics and a readiness check. The endpoint is disabled by default.

### 1. Enable the metrics endpoint

Add to `.env`:

```env
METRICS_ENABLED=true
METRICS_ADDR=127.0.0.1:9091
```

`METRICS_ADDR` is a `host:port` listen address. Keep the loopback address when Prometheus runs on the same host. After restarting the bot:

```bash
curl http://127.0.0.1:9091/metrics
curl http://127.0.0.1:9091/healthz
```

- `/metrics` returns Prometheus text format (`text/plain; version=0.0.4`).
- `/healthz` returns `200 OK` with `ok` while the metrics server is running.

**Docker Compose:** if Prometheus runs on the host, publish the port and listen on all interfaces inside the container. In the `bot` service, keep `METRICS_ENABLED=true` in `.env` and add:

```yaml
services:
  bot:
    ports:
      - "127.0.0.1:9091:9091"
    environment:
      METRICS_ADDR: "0.0.0.0:9091"
```

If Prometheus is another container on the same Compose network, it can scrape `http://bot:9091/metrics` directly. A systemd/Nix/bare-metal install can use the default loopback address without any port forwarding.

### 2. Scrape it with Prometheus

Add a static job to `prometheus.yml`:

```yaml
scrape_configs:
  - job_name: tg-media-bot
    scrape_interval: 15s
    static_configs:
      - targets: ["127.0.0.1:9091"]
```

Reload Prometheus and check **Status → Targets**; `up{job="tg-media-bot"}` should be `1`. For a remote bot host, scrape its Tailscale/VPN address instead of exposing the port publicly.

### 3. Build Grafana panels

Add your Prometheus instance as a Grafana data source and create panels with the queries below. The maintainer's homelab provisions a dashboard with these panels:

- **Overview:** bot up, active jobs, uptime, RSS memory, free temp-disk space, cache entries
- **Usage:** messages by chat type, commands
- **Downloads:** jobs started by source & quality, jobs finished by result, success rate
- **Health:** job errors by reason, job duration p50/p95, cache hits, denied messages, known chats
- **Logs:** recent download requests and results from Loki (job ID, user/chat IDs, URL or filename, result)

Useful PromQL queries:

```promql
# Messages per second, split by chat type (private / group / supergroup / channel)
sum by (chat_type) (rate(tg_media_bot_messages_total[5m]))

# Command usage
sum by (command) (rate(tg_media_bot_commands_total[5m]))

# Jobs started, split by source (link / telegram) and quality
sum by (source, quality) (rate(tg_media_bot_jobs_started_total[5m]))

# Finished jobs by result
sum by (result) (rate(tg_media_bot_jobs_finished_total[5m]))

# 24h success rate
sum(increase(tg_media_bot_jobs_finished_total{result="success"}[24h]))
/
sum(increase(tg_media_bot_jobs_finished_total[24h]))

# Errors by category
sum by (reason) (rate(tg_media_bot_job_errors_total[5m]))

# Job duration percentiles
histogram_quantile(0.50, sum by (le) (rate(tg_media_bot_job_duration_seconds_bucket[5m])))
histogram_quantile(0.95, sum by (le) (rate(tg_media_bot_job_duration_seconds_bucket[5m])))

# Cache hit count in the last 24h
sum(increase(tg_media_bot_cache_hits_total[24h]))

# Runtime gauges
tg_media_bot_active_jobs
tg_media_bot_uptime_seconds
tg_media_bot_memory_bytes
tg_media_bot_temp_free_bytes
tg_media_bot_cache_entries
tg_media_bot_known_chats
```

### Metrics reference

| Metric | Type | Labels / meaning |
|---|---|---|
| `tg_media_bot_info` | gauge | `version`; value is always `1` |
| `tg_media_bot_uptime_seconds` | gauge | Process uptime in seconds |
| `tg_media_bot_start_time_seconds` | gauge | Unix timestamp when the bot process started |
| `tg_media_bot_active_jobs` | gauge | Jobs currently queued or running |
| `tg_media_bot_cache_entries` | gauge | Entries in the persistent `file_id` cache |
| `tg_media_bot_known_chats` | gauge | Chats known to the persistent store |
| `tg_media_bot_allowed_users` | gauge | Number of configured allowlisted users (`0` = public) |
| `tg_media_bot_memory_bytes` | gauge | Resident memory (RSS) in bytes |
| `tg_media_bot_temp_free_bytes` | gauge | Free space in `TEMP_DIR` in bytes |
| `tg_media_bot_messages_total` | counter | `chat_type`; allowed incoming messages |
| `tg_media_bot_commands_total` | counter | `command`; allowed bot commands |
| `tg_media_bot_denied_total` | counter | Incoming messages from unauthorized users |
| `tg_media_bot_jobs_started_total` | counter | `source`, `quality` |
| `tg_media_bot_jobs_finished_total` | counter | Same labels as started plus `result` (`success` / `failed` / `cancelled`) |
| `tg_media_bot_job_errors_total` | counter | `reason` (`rejected`, `download`, `probe_timeout`, `download_timeout`, `internal`, `no_space`, `too_big`, `upload`) |
| `tg_media_bot_cache_hits_total` | counter | Cached `file_id` deliveries |
| `tg_media_bot_job_duration_seconds` | histogram | Time from job start to completion; buckets 1s, 5s, 15s, 30s, 60s, 120s, 300s, 600s, 1800s, 3600s |

### Logs in Grafana / Loki

The bot writes logs to **stderr** by default. Under systemd they go to the journal; in Docker Compose use `docker compose logs -f bot`. `LOG_FILE` is optional and only adds a local rotated copy (5 MB, 3 backups).

To search and chart job logs in Grafana, ship journald to Loki through Grafana Alloy and label user units. Add a rule for `__journal__systemd_user_unit`:

```alloy
loki.relabel "journal" {
  forward_to = []
  rule {
    source_labels = ["__journal__systemd_unit"]
    target_label  = "unit"
  }
  rule {
    source_labels = ["__journal__systemd_user_unit"]
    target_label  = "user_unit"
  }
}

loki.source.journal "journal" {
  relabel_rules = loki.relabel.journal.rules
  forward_to    = [loki.write.local.receiver]
}

loki.write "local" {
  endpoint {
    url = "http://127.0.0.1:3100/loki/api/v1/push"
  }
}
```

Job logs include the job ID, user/chat IDs, quality, URL or `<telegram>`, and the delivered filename:

```text
job 6260d5 queued: user=418870313 chat=-1001234567890 quality=max url=https://example.com/video
job 6260d5 downloaded: video.mp4 (1.6 MB, Video)
job 6260d5 done in 8s
```

The exact media/URL is intentionally kept out of Prometheus labels because it would create unbounded series cardinality. Use Loki for that level of detail and join the two log panels by **job ID**:

```logql
# Requests with user, chat, quality and URL
{user_unit="tg-media-bot.service"} |= "queued:"

# Downloaded filename, cache hits, failures and completion times
{user_unit="tg-media-bot.service"} |~ "(downloaded:|served from cache|failed:|upload failed:|done in )"
```

Extract the queue fields in Grafana Explore:

```logql
{user_unit="tg-media-bot.service"} |= "queued:"
| regexp `job (?P<job>\S+) queued: user=(?P<user>-?\d+) chat=(?P<chat>-?\d+) quality=(?P<quality>\S+) url=(?P<url>.+)`
```

Forwarded/direct attachments use `url=<telegram>`, with the actual filename in the `downloaded:` line. For a single job, filter both panels or Explore by `job <id>`. The homelab-provisioned dashboard includes **Recent download requests (Loki)** and **Download results (Loki)** panels.

### Alerting

Prometheus can watch the scrape and notify through Alertmanager (for example Telegram). Example rules:

```yaml
groups:
  - name: tg-media-bot
    rules:
      - alert: TelegramBotDown
        expr: up{job="tg-media-bot"} == 0
        for: 2m
        labels:
          severity: critical
        annotations:
          summary: "tg-media-bot is down: {{ $labels.instance }}"
          description: "Prometheus cannot scrape tg-media-bot for 2 minutes."

      - alert: TelegramBotHighFailureRate
        expr: |
          sum(rate(tg_media_bot_jobs_finished_total{result="failed"}[15m]))
          /
          sum(rate(tg_media_bot_jobs_finished_total[15m]))
          > 0.25
        for: 15m
        labels:
          severity: warning
        annotations:
          summary: "tg-media-bot job failure rate is above 25%"
```

### Security & privacy

The metrics endpoint has no authentication. It exposes aggregate counts by chat type, command, source and quality plus runtime gauges. Keep `METRICS_ADDR` on loopback, protect it with a firewall/VPN/reverse-proxy auth if Prometheus is remote, and avoid exposing it on a public interface. Loki logs are more detailed — they include user/chat IDs, source URLs and delivered filenames — so protect Loki/Grafana access and configure retention accordingly.

---

## Auth & cookies

To download from private accounts or services that require login (e.g. Instagram or age-restricted YouTube):

1. Export cookies in Netscape format (`cookies.txt`) with a browser extension (e.g. *Get cookies.txt LOCALLY*).
2. Put the file at `./cookies/cookies.txt` next to `docker-compose.yml`.
3. The container picks it up on the next download.

---

## Plugins for unsupported sites

If you need media from a site `yt-dlp` doesn't support, drop an executable script into `./plugins`:

- A plugin can be written in any language (Python, Bash, Node.js, Go, …).
- It receives the link as its first CLI argument and prints a direct stream URL or JSON with headers.
 - See [examples/plugin-example.py](examples/plugin-example.py).

This repo ships two plugins in `plugins/`:

- `vk_audio.py` resolves `vk.ru/audio...` and `vk.com/audio...` links via VK's web API. VK audio requires a logged-in session: provide VK cookies in `COOKIES_FILE` (or `VK_COOKIES_FILE`), or enable `USE_BROWSER_COOKIES=true` with `BROWSER_NAME=firefox` to read them from Firefox.
- `spotify.py` resolves `open.spotify.com/track/...` links by looking up the track title on YouTube via `yt-dlp`.
- Audio-only Spotify track and VK audio links download straight as audio without showing the quality picker.

---

## Testing & diagnostics

You can test extraction and download right from the container console, without touching Telegram:

```bash
docker compose run --rm bot fetch "https://youtu.be/..."        # video
docker compose run --rm bot fetch "https://youtu.be/..." audio   # audio
docker compose run --rm bot fetch "https://youtu.be/..." 480     # resolution cap
```

---

## License

Released under the [MIT](LICENSE) license.