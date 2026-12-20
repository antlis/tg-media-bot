# tg-media-bot

[![CI](https://github.com/antlis/tg-media-bot/actions/workflows/ci.yml/badge.svg)](https://github.com/antlis/tg-media-bot/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

**🌐 [Сайт и обзор](https://antlis.is-a.dev/tg-media-bot/)**

[English](../README.md) · [**Русский**](README.ru.md) · [Українська](README.uk.md) · [Español](README.es.md)

![Demo](../assets/demo.gif)

Быстрый, легковесный и надежный self-hosted Telegram-бот на **Rust** для скачивания видео и аудио из социальных сетей и видеохостингов с отправкой прямо в чат Telegram.

Бот спроектирован с упором на максимальную производительность и бережное отношение к ресурсам: потребляет около **4,5 МБ RAM** в простое, строго контролирует дочерние процессы, защищает сервер от перегрузок и OOM, а также поддерживает отправку файлов размером до **2 ГБ на сообщение** — большие медиафайлы автоматически делятся на части.

---

## Возможности

- ⚡ **Высокая скорость и низкое потребление памяти** — ядро на Rust с асинхронным рантаймом. Бот работает стабильно даже на самых дешевых VPS.
- 📦 **Файлы до 2 ГБ на сообщение** — встроенный локальный сервер Telegram Bot API обходит стандартное ограничение в 50 МБ; большие видео и аудио автоматически делятся на части и приходят отдельными сообщениями.
- 🎯 **Выбор качества** — интерактивные кнопки для ссылок (максимум, 1080p, 720p, 480p, 360p или только аудио) и пересланных видео/аудио (лучшее качество или только аудио). Пересланные фото скачиваются сразу. Выбор для ссылок можно зафиксировать командой `/quality`.
- 📎 **Прямая пересылка и ответы из Telegram** — в личку отправляйте или пересылайте боту фото, видео, аудио, голосовое сообщение или документ, и он скачает автоматически. В группах ответьте на сообщение с медиа, упомянув бота (или обратитесь к боту), чтобы скачать вложение. Ссылка не нужна; типовые и технические имена вложений не попадают в подписи.
- 🚀 **Умный кэш (мгновенная отдача)** — ранее скачанные медиа отправляются мгновенно по `file_id`, без повторного скачивания. Ссылки нормализуются (YouTube Shorts, посты X/Twitter и т.д.), и дубликаты определяются до старта загрузки.
- 🧹 **Чистая лента** — сервисные сообщения («Качаем…»), меню качества и исходное сообщение со ссылкой удаляются после успешной отправки; ссылка на источник и название остаются в описании к файлу.
- 👥 **Справедливая очередь** — личная очередь для каждого пользователя, чтобы один спамер не мог заблокировать остальных.
- 🌐 **Мультиязычность** — английский, русский, украинский, испанский, португальский, индонезийский, хинди, арабский, турецкий и персидский, автоопределение по клиенту Telegram и переключение через `/lang`.
- 🛡️ **Безопасность** — белый список пользователей (`ALLOWED_USERS`), защита от SSRF (запросы к локальным сетям и `localhost` блокируются).

---

## Поддерживаемые сайты

Благодаря движку `yt-dlp` бот поддерживает **1000+ сервисов**, включая:

- **YouTube** (видео, Shorts, плейлисты, YouTube Music)
- **TikTok** (видео и звук)
- **Instagram** (Reels, публикации, истории)
- **X (Twitter)** (видео и GIF)
- **Reddit** (видео со звуком)
- **Telegram** (публичные ссылки на посты, приватные ссылки `t.me/c/...` из чатов, где состоит бот, и медиа, пересланные боту напрямую — для приватных ссылок бот должен быть участником чата, а сообщение должно существовать)
- **VK & Rutube**
- **Twitch** (клипы и записи стримов)
- **Vimeo, SoundCloud, Pinterest** и многие другие

*Если сайт не поддерживается yt-dlp, бот расширяется внешними плагинами.*

---

## Быстрый старт на VPS (Docker)

Подойдет любой сервер с Linux (Ubuntu / Debian).

### Установка в 5 шагов

1. **Подключитесь к серверу по SSH:**
   ```bash
   ssh root@ip.вашего.сервера
   ```

2. **Установите Docker** (если еще не установлен):
   ```bash
   curl -fsSL https://get.docker.com | sh
   ```

3. **Создайте каталог бота и скачайте конфиги:**
   ```bash
   mkdir -p tg-media-bot && cd tg-media-bot
   curl -fSL https://raw.githubusercontent.com/antlis/tg-media-bot/master/docker-compose.yml -o docker-compose.yml
   curl -fSL https://raw.githubusercontent.com/antlis/tg-media-bot/master/.env.example -o .env
   ```

4. **Заполните `.env`:**
   ```bash
   nano .env
   ```
   Минимально необходимые параметры:
   - `BOT_TOKEN` — токен бота от [@BotFather](https://t.me/BotFather).
   - `ALLOWED_USERS` — ваши ID в Telegram через запятую (узнать в [@userinfobot](https://t.me/userinfobot)), чтобы ботом пользовались только вы и ваши друзья. Оставьте пустым — доступ открыт всем.
   - `TELEGRAM_API_ID` и `TELEGRAM_API_HASH` — с [my.telegram.org/apps](https://my.telegram.org/apps). Нужны для отправки файлов до **2 ГБ на сообщение** через локальный Bot API (большие медиафайлы делятся на части).

   > 💡 **Упрощенный запуск без API ID/Hash (лимит 50 МБ на сообщение):**
   > Если сообщений до 50 МБ хватит, удалите из `docker-compose.yml` сервис `telegram-bot-api` и строки `API_SERVER_URL` / `LOCAL_API_SHARED_FILES`. Тогда понадобятся только `BOT_TOKEN` и `ALLOWED_USERS`; большие медиафайлы всё равно будут делиться на части по 50 МБ.

5. **Запустите бота:**
   ```bash
   docker compose up -d
   docker compose logs -f bot
   ```

### Альтернативные способы запуска

<details>
<summary><b>Локальная сборка из исходников (Docker)</b></summary>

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
<summary><b>Запуск без Docker (systemd)</b></summary>

Требуются `yt-dlp`, `ffmpeg`, `ffprobe` в `PATH`, а также `deno` для YouTube:

```bash
cargo build --release
sudo install -m755 target/release/tg-media-bot /usr/local/bin/
sudo install -Dm600 .env /etc/tg-media-bot/env
sudo cp packaging/tg-media-bot.service /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now tg-media-bot
```
</details>

<details>
<summary><b>Установка через Nix</b></summary>

```bash
nix run github:antlis/tg-media-bot        # BOT_TOKEN и др. берутся из окружения
nix develop                              # dev-окружение: cargo + yt-dlp + ffmpeg + deno
devenv shell                             # то же через devenv CLI
devenv tasks run cargo:fmt               # форматирование; также cargo:lint / cargo:test
devenv tasks run cargo:check             # проверка fmt + clippy + тесты
```

Для home-manager импортируйте `homeManagerModules.default` и включите
`services.tg-media-bot` — бот запускается как пользовательский сервис, хранит
состояние в `~/.local/state/tg-media-bot` и читает `BOT_TOKEN` из
`environmentFile` (дополнительные переменные — в `settings`). Не запускайте
Nix-бота и Docker-контейнер `bot` на одном токене одновременно — они будут
поллить один и тот же токен.
</details>

---

## Обновление бота

При запуске через **Docker Compose** (стандартный способ):

```bash
cd tg-media-bot
docker compose pull && docker compose up -d
```

> *Примечание: движок `yt-dlp` внутри контейнера также обновляется автоматически раз в сутки (когда нет активных загрузок).*

<details>
<summary><b>При установке из исходников</b></summary>

**Docker (локальная сборка):**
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
nix run github:antlis/tg-media-bot   # flakes фиксируют nixpkgs; `nix flake update` обновляет их
```
</details>

---

## Локализованный профиль бота

Telegram может показывать локализованные имя бота, описание и раздел About в зависимости от языка клиента. Применить встроенный профиль (английский по умолчанию, а также RU, UK, ES, PT, ID, HI, AR, TR и FA):

```bash
BOT_TOKEN=123:abc python3 scripts/localize-bot.py
```

Отредактируйте `PROFILES` в скрипте, чтобы изменить метаданные для своего развёртывания, или запустите его с `--dry-run` для проверки длины. Скрипт меняет только метаданные профиля Telegram; интерфейс бота и меню команд используют те же 10 языков и следуют выбранному `/lang`.

---

## Команды бота

| Команда | Описание |
|---|---|
| *ссылка на медиа* | Бот предложит выбрать качество и добавит задачу в очередь |
| *пересланное или отправленное вложение* | Фото скачиваются сразу; для видео, аудио, голосовых сообщений и документов доступны лучшее качество или только аудио |
| `/start`, `/lang` | Выбор языка интерфейса (EN, RU, UK, ES, PT, ID, HI, AR, TR, FA) |
| `/help` | Справка по возможностям и текущим лимитам сервера |
| `/support` | Открыть настроенную ссылку сообщества поддержки (если задан `SUPPORT_URL`) |
| `/quality` | Зафиксировать качество по умолчанию (или вернуть запрос на каждое сообщение) |
| `/formats <ссылка>` | Запросить выбор качества принудительно (даже если сохранено качество по умолчанию) |
| `/status` | Состояние вашей очереди и ID активных загрузок |
| `/cancel [id]` / `/cancel all` | Отменить конкретную загрузку или всю свою очередь |
| `/clear [n]` | Удалить последние `n` сообщений бота в чате (по умолчанию 100) |
| `/minimal on\|off` | Минималистичный режим (без статусов прогресса, подробных подписей и заголовков в меню выбора качества) |
| `/topic lock\|unlock\|status` | Привязать работу бота к конкретной теме супергруппы (форума) |
| `/stats`, `/admin` | Мониторинг потребления CPU, памяти, диска и очередей *(только для админов)* |
| `/cleancache` | Принудительная очистка кэша сохраненных `file_id` *(только для админов)* |
| `/broadcast <текст>` | Рассылка системного сообщения по всем активным чатам *(только для админов)* |

### Работа в группах

Когда разрешенный пользователь (`ALLOWED_USERS`) пишет боту в группе, группа активируется, и ботом могут пользоваться все ее участники. Чтобы бот реагировал на обычные ссылки без `@`-упоминания, отключите **Group Privacy** в настройках бота у [@BotFather](https://t.me/BotFather). В группах пересланные сообщения и медиа обрабатываются только при ответе боту или упоминании через `@`; вы также можете ответить на существующее сообщение с медиа, упомянув бота, чтобы скачать это вложение. Обычные ссылки в активных группах работают как раньше.

---

## Основные параметры конфигурации (`.env`)

Подробные комментарии ко всем опциям — в файле [.env.example](../.env.example).

| Переменная | По умолчанию | Описание |
|---|---|---|
| `BOT_TOKEN` | — | Токен Telegram-бота |
| `ALLOWED_USERS` | — | ID пользователей с доступом (через запятую) |
| `ADMIN_USERS` | — | ID администраторов бота (статистика, рассылки) |
| `MAX_PARALLEL_DOWNLOADS` | `1` | Число одновременных загрузок на весь бот |
| `USER_QUEUE_SIZE` | `100` | Максимальный размер персональной очереди пользователя |
| `RATE_LIMIT_PER_USER` | `1` | Сколько ссылок одного пользователя качаются параллельно |
| `MAX_QUEUE_SIZE` | `1000` | Максимальный размер общей очереди бота |
| `MAX_FILE_SIZE_MB` | лимит API | Максимальный размер одной части в МБ; большое видео/аудио делится на части (лимит Telegram: 50 публичный / 2000 локальный) |
| `API_LOCAL_FILES_DIR` | — | Путь на хосте к каталогу `/var/lib/telegram-bot-api` локального Bot API сервера; нужен для приватных ссылок `t.me/c` в режиме `--local` (Docker Compose монтирует его по тому же пути) |
| `MAX_DURATION_MIN` | `180` | Максимальная длительность видео в минутах (0 — без лимита) |
| `MAX_HEIGHT` | `1080` | Ограничение максимальной высоты видео (`1440` для 2K) |
| `MIN_FREE_DISK_MB` | `300` | Минимальный остаток свободного диска для старта загрузки |
| `CHILD_NICE` | `10` | Приоритет процессов `yt-dlp`/`ffmpeg` (0 — обычный, 19 — минимальный) |
| `BLOCK_PRIVATE_URLS` | `true` | Блокировать ссылки на локальные сети и `localhost` |
| `ATTRIBUTION_ENABLED` | `false` | Добавлять промо-строку в подписи отправленных медиафайлов, включая кэшированные (скрыта в минимальном режиме) |
| `ATTRIBUTION_TEXT` | `📥 Downloaded via @media_dlx_bot` | Текст промо-строки при включённой атрибуции |
| `SUPPORT_URL` | — | Необязательная ссылка на сообщество поддержки; включает `/support` и кнопку в `/start` |
| `METRICS_ENABLED` | `false` | Включает Prometheus-метрики по адресу `METRICS_ADDR/metrics` и `/healthz` |
| `METRICS_ADDR` | `127.0.0.1:9091` | Адрес HTTP-эндпоинта метрик (оставьте loopback, если Prometheus не удалённый) |
| `MEDIA_PROXY_URL` | — | Прокси только для загрузок yt-dlp; `PROXY_URL` работает как псевдоним |
| `TELEGRAM_API_PROXY_TYPE` | `http` | Тип прокси для локального Bot API сервера (TDLib): `http` / `socks5` / `mtproto` |
| `TELEGRAM_API_PROXY_SERVER` | — | Хост прокси для локального Bot API сервера (без схемы) |
| `TELEGRAM_API_PROXY_PORT` | — | Порт прокси (обязателен при указании хоста) |
| `TELEGRAM_API_PROXY_LOGIN` | — | Логин прокси (необязательно, не используется для `mtproto`) |
| `TELEGRAM_API_PROXY_PASSWORD` | — | Пароль прокси (необязательно, не используется для `mtproto`) |
| `TELEGRAM_API_PROXY_SECRET` | — | Секрет для `mtproto` из ссылки `t.me/proxy?server=…&port=…&secret=…` |

Ссылка MTProto вида `https://t.me/proxy?server=proxy.example.com&port=8888&secret=<secret>` соответствует `TELEGRAM_API_PROXY_TYPE=mtproto`, `TELEGRAM_API_PROXY_SERVER=proxy.example.com`, `TELEGRAM_API_PROXY_PORT=8888` и `TELEGRAM_API_PROXY_SECRET=<secret>`.

---

## Мониторинг и аналитика

Бот отдаёт Prometheus-метрики и проверку готовности; по умолчанию эндпоинт выключен. Включите в `.env`:

```env
METRICS_ENABLED=true
METRICS_ADDR=127.0.0.1:9091
```

Проверка: `curl http://127.0.0.1:9091/metrics` и `curl http://127.0.0.1:9091/healthz`. Для Docker Compose опубликуйте порт (`127.0.0.1:9091:9091`) и задайте внутри контейнера `METRICS_ADDR=0.0.0.0:9091`.

Пример `prometheus.yml`:

```yaml
scrape_configs:
  - job_name: tg-media-bot
    static_configs:
      - targets: ["127.0.0.1:9091"]
```

В Grafana добавьте Prometheus как источник данных. Полезные запросы:

```promql
sum by (chat_type) (rate(tg_media_bot_messages_total[5m]))
sum by (source, quality) (rate(tg_media_bot_jobs_started_total[5m]))
sum by (result) (rate(tg_media_bot_jobs_finished_total[5m]))
```

Метрики включают сообщения по типам чатов, команды, задачи по источнику/качеству/результату, ошибки, кэш, длительность задач и gauges активных задач, uptime, памяти, свободного места, кэша и известных чатов. Алерт недоступности: `up{job="tg-media-bot"} == 0`. Эндпоинт не имеет аутентификации — держите его на loopback или защитите сетью. Полный справочник метрик — в [английском README](../README.md#monitoring--analytics).

### Логи в Grafana / Loki

Бот пишет логи в **stderr**: в systemd они попадают в журнал, в Docker используйте `docker compose logs -f bot`. `LOG_FILE` необязателен и добавляет только локальную ротацию (5 МБ, 3 копии).

Чтобы искать и показывать логи задач в Grafana, передавайте журнал в Loki через Grafana Alloy и добавьте метку для пользовательских systemd-юнитов `__journal__systemd_user_unit` → `user_unit`. Запросы:

```logql
# Запросы с ID пользователя, чата, качеством и URL
{user_unit="tg-media-bot.service"} |= "queued:"

# Скачанный файл, кэш и завершение
{user_unit="tg-media-bot.service"} |~ "(downloaded:|served from cache|failed:|upload failed:|done in )"
```

Сопоставляйте строки по `job <id>`: в строке `queued` есть ID пользователя и чата, качество и URL (или `<telegram>`), а в `downloaded` — имя файла. Детали хранятся в Loki, а в Prometheus остаются агрегированные метрики; защищайте доступ к Loki/Grafana и настройте retention.

---

## Авторизация и Cookies

Для скачивания контента из закрытых аккаунтов или сервисов, требующих авторизацию (например, Instagram или 18+ ролики на YouTube):

1. Экспортируйте cookies в формате Netscape (`cookies.txt`) с помощью расширения браузера (например, *Get cookies.txt LOCALLY*).
2. Поместите файл в `./cookies/cookies.txt` рядом с `docker-compose.yml`.
3. Контейнер автоматически подхватит файл при следующей загрузке.

---

## Плагины для нестандартных сайтов

Если нужен сайт, который не поддерживается `yt-dlp`, добавьте исполняемый скрипт в каталог `./plugins`:

- Плагин может быть написан на любом языке (Python, Bash, Node.js, Go и др.).
- Он получает ссылку первым аргументом командной строки и выводит прямую ссылку на поток либо JSON с заголовками.
- Пример: [examples/plugin-example.py](../examples/plugin-example.py).

---

## Тестирование и диагностика

Можно протестировать извлечение и загрузку прямо в консоли контейнера, без Telegram:

```bash
docker compose run --rm bot fetch "https://youtu.be/..."        # видео
docker compose run --rm bot fetch "https://youtu.be/..." audio   # аудио
docker compose run --rm bot fetch "https://youtu.be/..." 480     # ограничение разрешения
```

---

## Лицензия

Проект распространяется под лицензией [MIT](../LICENSE).