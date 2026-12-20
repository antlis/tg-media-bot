# tg-media-bot

[![CI](https://github.com/antlis/tg-media-bot/actions/workflows/ci.yml/badge.svg)](https://github.com/antlis/tg-media-bot/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

**🌐 [Сайт і огляд](https://antlis.is-a.dev/tg-media-bot/)**

[English](../README.md) · [Русский](README.ru.md) · [**Українська**](README.uk.md) · [Español](README.es.md)

![Demo](../assets/demo.gif)

Швидкий, легкий і надійний self-hosted Telegram-бот на **Rust** для завантаження відео та аудіо з соціальних мереж і відеохостингів з надсиланням прямо в чат Telegram.

Бот розроблений з акцентом на максимальну продуктивність та ощадне ставлення до ресурсів: споживає близько **4,5 МБ RAM** у простої, строго контролює дочірні процеси, захищає сервер від перевантажень і OOM, а також підтримує надсилання файлів розміром до **2 ГБ на повідомлення** — більші медіа автоматично діляться на частини.

---

## Можливості

- ⚡ **Висока швидкість і низьке споживання памʼяті** — ядро на Rust з асинхронним ран-таймом. Бот працює стабільно навіть на найдешевших VPS.
- 📦 **Файли до 2 ГБ на повідомлення** — вбудований локальний сервер Telegram Bot API обходить стандартне обмеження в 50 МБ; великі відео й аудіо автоматично діляться на частини й надходять окремими повідомленнями.
- 🎯 **Вибір якості** — інтерактивні кнопки для посилань (максимум, 1080p, 720p, 480p, 360p або лише аудіо) та пересланих відео/аудіо (найкраща якість або лише аудіо). Переслані фото завантажуються одразу. Вибір для посилань можна зафіксувати командою `/quality`.
- 📎 **Пряме пересилання й відповіді з Telegram** — в особистих повідомленнях надсилайте або перешліть боту фото, відео, аудіо, голосове повідомлення чи документ, і він завантажить його автоматично. У групах дайте відповідь на медіаповідомлення, згадавши бота (або зверніться до бота), щоб завантажити вкладення. Посилання не потрібне; технічні й неінформативні назви вкладень не потрапляють у підписи.
- 🚀 **Розумний кеш (миттєва видача)** — раніше завантажені медіа надсилаються миттєво за `file_id`, без повторного завантаження. Посилання нормалізуються (YouTube Shorts, пости X/Twitter тощо), і дублікати визначаються до старту завантаження.
- 🧹 **Чистий чат** — сервісні повідомлення («Завантажуємо…»), меню якості та початкове повідомлення з посиланням видаляються після успішного надсилання; посилання на джерело й назва лишаються в описі до файлу.
- 👥 **Справедлива черга** — особиста черга для кожного користувача, щоб один спамер не міг заблокувати решту.
- 🌐 **Багатомовність** — англійська, російська, українська, іспанська, португальська, індонезійська, гінді, арабська, турецька та перська, автовизначення за клієнтом Telegram і перемикання через `/lang`.
- 🛡️ **Безпека** — білий список користувачів (`ALLOWED_USERS`), захист від SSRF (запити до локальних мереж і `localhost` блокуються).

---

## Підтримувані сайти

Завдяки рушію `yt-dlp` бот підтримує **1000+ сервісів**, зокрема:

- **YouTube** (відео, Shorts, плейлісти, YouTube Music)
- **TikTok** (відео і звук)
- **Instagram** (Reels, публікації, сторіс)
- **X (Twitter)** (відео та GIF)
- **Reddit** (відео зі звуком)
- **Telegram** (публічні посилання на пости, приватні посилання `t.me/c/...` із чатів, де перебуває бот, і медіа, переслані боту напряму — для приватних посилань бот має бути учасником чату, а повідомлення — існувати)
- **VK & Rutube**
- **Twitch** (кліпи і записи стримів)
- **Vimeo, SoundCloud, Pinterest** та багато інших

*Якщо сайт не підтримується yt-dlp, бот розширюється зовнішніми плагінами.*

---

## Швидкий старт на VPS (Docker)

Підійде будь-який сервер з Linux (Ubuntu / Debian).

### Встановлення в 5 кроків

1. **Підключіться до сервера по SSH:**
   ```bash
   ssh root@ip.вашого.сервера
   ```

2. **Встановіть Docker** (якщо ще не встановлений):
   ```bash
   curl -fsSL https://get.docker.com | sh
   ```

3. **Створіть каталог бота і завантажте конфіги:**
   ```bash
   mkdir -p tg-media-bot && cd tg-media-bot
   curl -fSL https://raw.githubusercontent.com/antlis/tg-media-bot/master/docker-compose.yml -o docker-compose.yml
   curl -fSL https://raw.githubusercontent.com/antlis/tg-media-bot/master/.env.example -o .env
   ```

4. **Заповніть `.env`:**
   ```bash
   nano .env
   ```
   Мінімально необхідні параметри:
   - `BOT_TOKEN` — токен бота від [@BotFather](https://t.me/BotFather).
   - `ALLOWED_USERS` — ваші ID в Telegram через кому (дізнатися в [@userinfobot](https://t.me/userinfobot)), щоб ботом користувалися лише ви та ваші друзі. Залиште порожнім — доступ відкритий усім.
   - `TELEGRAM_API_ID` і `TELEGRAM_API_HASH` — з [my.telegram.org/apps](https://my.telegram.org/apps). Потрібні для надсилання файлів до **2 ГБ на повідомлення** через локальний Bot API (більші медіа діляться на частини).

   > 💡 **Спрощений запуск без API ID/Hash (ліміт 50 МБ на повідомлення):**
   > Якщо повідомлень до 50 МБ достатньо, видаліть з `docker-compose.yml` сервіс `telegram-bot-api` і рядки `API_SERVER_URL` / `LOCAL_API_SHARED_FILES`. Тоді знадобляться лише `BOT_TOKEN` і `ALLOWED_USERS`; більші медіа все одно ділитимуться на частини по 50 МБ.

5. **Запустіть бота:**
   ```bash
   docker compose up -d
   docker compose logs -f bot
   ```

### Альтернативні способи запуску

<details>
<summary><b>Локальна збірка з вихідників (Docker)</b></summary>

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

Потрібні `yt-dlp`, `ffmpeg`, `ffprobe` у `PATH`, а також `deno` для YouTube:

```bash
cargo build --release
sudo install -m755 target/release/tg-media-bot /usr/local/bin/
sudo install -Dm600 .env /etc/tg-media-bot/env
sudo cp packaging/tg-media-bot.service /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now tg-media-bot
```
</details>

<details>
<summary><b>Встановлення через Nix</b></summary>

```bash
nix run github:antlis/tg-media-bot        # BOT_TOKEN тощо беруться з середовища
nix develop                              # dev-середовище: cargo + yt-dlp + ffmpeg + deno
devenv shell                             # те саме через devenv CLI
devenv tasks run cargo:fmt               # форматування; також cargo:lint / cargo:test
devenv tasks run cargo:check             # перевірка fmt + clippy + тести
```

Для home-manager імпортуйте `homeManagerModules.default` і увімкніть
`services.tg-media-bot` — бот запускається як користувацький сервіс, зберігає
стан у `~/.local/state/tg-media-bot` і читає `BOT_TOKEN` з
`environmentFile` (додаткові змінні — у `settings`). Не запускайте
Nix-бота і Docker-контейнер `bot` на одному токені одночасно — вони будуть
поллити один і той самий токен.
</details>

---

## Оновлення бота

При запуску через **Docker Compose** (стандартний спосіб):

```bash
cd tg-media-bot
docker compose pull && docker compose up -d
```

> *Примітка: рушій `yt-dlp` всередині контейнера також оновлюється автоматично раз на добу (коли немає активних завантажень).*

<details>
<summary><b>При встановленні з вихідників</b></summary>

**Docker (локальна збірка):**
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
nix run github:antlis/tg-media-bot   # flakes фіксують nixpkgs; `nix flake update` їх оновлює
```
</details>

---

## Локалізований профіль бота

Telegram може показувати локалізовані ім'я бота, опис і розділ About залежно від мови клієнта. Застосувати вбудований профіль (англійська за замовчуванням, а також RU, UK, ES, PT, ID, HI, AR, TR і FA):

```bash
BOT_TOKEN=123:abc python3 scripts/localize-bot.py
```

Відредагуйте `PROFILES` у скрипті, щоб змінити метадані для свого розгортання, або запустіть його з `--dry-run` для перевірки довжини. Скрипт змінює лише метадані профілю Telegram; інтерфейс бота й меню команд використовують ті самі 10 мов і слідують вибраному `/lang`.

---

## Команди бота

| Команда | Опис |
|---|---|
| *посилання на медіа* | Бот запропонує вибрати якість і додасть задачу в чергу |
| *переслане або надіслане вкладення* | Фото завантажуються одразу; для відео, аудіо, голосових повідомлень і документів доступні найкраща якість або лише аудіо |
| `/start`, `/lang` | Вибір мови інтерфейсу (EN, RU, UK, ES, PT, ID, HI, AR, TR, FA) |
| `/help` | Довідка про можливості та поточні ліміти сервера |
| `/support` | Відкрити налаштоване посилання спільноти підтримки (якщо задано `SUPPORT_URL`) |
| `/quality` | Зафіксувати якість за замовчуванням (або повернути запит на кожне повідомлення) |
| `/formats <посилання>` | Запросити вибір якості примусово (навіть якщо збережена якість за замовчуванням) |
| `/status` | Стан вашої черги та ID активних завантажень |
| `/cancel [id]` / `/cancel all` | Скасувати конкретне завантаження або всю свою чергу |
| `/clear [n]` | Видалити останні `n` повідомлень бота в чаті (за замовчуванням 100) |
| `/minimal on\|off` | Мінімалістичний режим (без статусів прогресу, детальних підписів і заголовків у меню вибору якості) |
| `/topic lock\|unlock\|status` | Привʼязати роботу бота до конкретної теми супергрупи (форуму) |
| `/stats`, `/admin` | Моніторинг споживання CPU, памʼяті, диска та черг *(лише для адмінів)* |
| `/cleancache` | Примусове очищення кешу збережених `file_id` *(лише для адмінів)* |
| `/broadcast <текст>` | Розсилка системного повідомлення по всіх активних чатах *(лише для адмінів)* |

### Робота в групах

Коли дозволений користувач (`ALLOWED_USERS`) пише боту в групі, група активується, і ботом можуть користуватися всі її учасники. Щоб бот реагував на звичайні посилання без `@`-згадування, вимкніть **Group Privacy** у налаштуваннях бота у [@BotFather](https://t.me/BotFather). У групах переслані повідомлення й медіа обробляються лише у відповідь боту або при згадуванні через `@`; ви також можете відповісти на наявне медіаповідомлення, згадавши бота, щоб завантажити це вкладення. Звичайні посилання в активних групах працюють як раніше.

---

## Основні параметри конфігурації (`.env`)

Детальні коментарі до всіх опцій — у файлі [.env.example](../.env.example).

| Змінна | За замовчуванням | Опис |
|---|---|---|
| `BOT_TOKEN` | — | Токен Telegram-бота |
| `ALLOWED_USERS` | — | ID користувачів з доступом (через кому) |
| `ADMIN_USERS` | — | ID адміністраторів бота (статистика, розсилки) |
| `MAX_PARALLEL_DOWNLOADS` | `1` | Кількість одночасних завантажень на весь бот |
| `USER_QUEUE_SIZE` | `100` | Максимальний розмір персональної черги користувача |
| `RATE_LIMIT_PER_USER` | `1` | Скільки посилань одного користувача завантажуються паралельно |
| `MAX_QUEUE_SIZE` | `1000` | Максимальний розмір спільної черги бота |
| `MAX_FILE_SIZE_MB` | ліміт API | Максимальний розмір однієї частини в МБ; велике відео/аудіо ділиться на частини (ліміт Telegram: 50 публічний / 2000 локальний) |
| `API_LOCAL_FILES_DIR` | — | Шлях на хості до каталогу `/var/lib/telegram-bot-api` локального Bot API сервера; потрібен для приватних посилань `t.me/c` у режимі `--local` (Docker Compose монтує його за тим самим шляхом) |
| `MAX_DURATION_MIN` | `180` | Максимальна тривалість відео в хвилинах (0 — без ліміту) |
| `MAX_HEIGHT` | `1080` | Обмеження максимальної висоти відео (`1440` для 2K) |
| `MIN_FREE_DISK_MB` | `300` | Мінімальний залишок вільного диска для старту завантаження |
| `CHILD_NICE` | `10` | Пріоритет процесів `yt-dlp`/`ffmpeg` (0 — звичайний, 19 — мінімальний) |
| `BLOCK_PRIVATE_URLS` | `true` | Блокувати посилання на локальні мережі та `localhost` |
| `ATTRIBUTION_ENABLED` | `false` | Додавати промо-рядок у підписи надісланих медіафайлів, включно з кешованими (приховано в мінімальному режимі) |
| `ATTRIBUTION_TEXT` | `📥 Downloaded via @media_dlx_bot` | Текст промо-рядка при увімкненій атрибуції |
| `SUPPORT_URL` | — | Необов'язкове посилання на спільноту підтримки; вмикає `/support` і кнопку в `/start` |
| `METRICS_ENABLED` | `false` | Вмикає Prometheus-метрики за адресою `METRICS_ADDR/metrics` і `/healthz` |
| `METRICS_ADDR` | `127.0.0.1:9091` | Адреса HTTP-ендпоінта метрик (лишайте loopback, якщо Prometheus не віддалений) |
| `MEDIA_PROXY_URL` | — | Проксі лише для завантажень yt-dlp; `PROXY_URL` працює як псевдонім |
| `TELEGRAM_API_PROXY_TYPE` | `http` | Тип проксі для локального сервера Bot API (TDLib): `http` / `socks5` / `mtproto` |
| `TELEGRAM_API_PROXY_SERVER` | — | Хост проксі для локального сервера Bot API (без схеми) |
| `TELEGRAM_API_PROXY_PORT` | — | Порт проксі (обов'язковий, якщо вказано хост) |
| `TELEGRAM_API_PROXY_LOGIN` | — | Логін проксі (необов'язково, не використовується для `mtproto`) |
| `TELEGRAM_API_PROXY_PASSWORD` | — | Пароль проксі (необов'язково, не використовується для `mtproto`) |
| `TELEGRAM_API_PROXY_SECRET` | — | Секрет для `mtproto` із посилання `t.me/proxy?server=…&port=…&secret=…` |

Посилання MTProto вигляду `https://t.me/proxy?server=proxy.example.com&port=8888&secret=<secret>` відповідає `TELEGRAM_API_PROXY_TYPE=mtproto`, `TELEGRAM_API_PROXY_SERVER=proxy.example.com`, `TELEGRAM_API_PROXY_PORT=8888` та `TELEGRAM_API_PROXY_SECRET=<secret>`.

---

## Моніторинг і аналітика

Бот віддає Prometheus-метрики та перевірку готовності; за замовчуванням ендпоінт вимкнено. Увімкніть у `.env`:

```env
METRICS_ENABLED=true
METRICS_ADDR=127.0.0.1:9091
```

Перевірка: `curl http://127.0.0.1:9091/metrics` і `curl http://127.0.0.1:9091/healthz`. Для Docker Compose опублікуйте порт (`127.0.0.1:9091:9091`) і вкажіть у контейнері `METRICS_ADDR=0.0.0.0:9091`.

Приклад `prometheus.yml`:

```yaml
scrape_configs:
  - job_name: tg-media-bot
    static_configs:
      - targets: ["127.0.0.1:9091"]
```

У Grafana додайте Prometheus як джерело даних. Корисні запити:

```promql
sum by (chat_type) (rate(tg_media_bot_messages_total[5m]))
sum by (source, quality) (rate(tg_media_bot_jobs_started_total[5m]))
sum by (result) (rate(tg_media_bot_jobs_finished_total[5m]))
```

Метрики містять повідомлення за типами чатів, команди, завдання за джерелом/якістю/результатом, помилки, кеш, тривалість завдань і gauges активних завдань, uptime, пам'яті, вільного місця, кешу та відомих чатів. Алерт недоступності: `up{job="tg-media-bot"} == 0`. Ендпоінт без автентифікації — тримайте його на loopback або захищайте мережею. Повний довідник метрик — в [англійському README](../README.md#monitoring--analytics).

### Логи в Grafana / Loki

Бот пише логи в **stderr**: у systemd вони потрапляють до журналу, у Docker використовуйте `docker compose logs -f bot`. `LOG_FILE` необовʼязковий і додає лише локальну ротацію (5 МБ, 3 копії).

Щоб шукати й показувати логи завдань у Grafana, передавайте журнал до Loki через Grafana Alloy і додайте мітку для користувацьких systemd-юнітів `__journal__systemd_user_unit` → `user_unit`. Запити:

```logql
# Запити з ID користувача, чату, якістю й URL
{user_unit="tg-media-bot.service"} |= "queued:"

# Завантажений файл, кеш і завершення
{user_unit="tg-media-bot.service"} |~ "(downloaded:|served from cache|failed:|upload failed:|done in )"
```

Зіставляйте рядки за `job <id>`: у рядку `queued` є ID користувача й чату, якість і URL (або `<telegram>`), а в `downloaded` — імʼя файлу. Деталі зберігаються в Loki, а в Prometheus залишаються агреговані метрики; захищайте доступ до Loki/Grafana і налаштуйте retention.

---

## Авторизація та Cookies

Для завантаження контенту з закритих акаунтів або сервісів, що потребують авторизації (наприклад, Instagram або 18+ роліки на YouTube):

1. Експортуйте cookies у форматі Netscape (`cookies.txt`) за допомогою розширення браузера (наприклад, *Get cookies.txt LOCALLY*).
2. Покладіть файл у `./cookies/cookies.txt` поруч з `docker-compose.yml`.
3. Контейнер автоматично підхопить файл при наступному завантаженні.

---

## Плагіни для нестандартних сайтів

Якщо потрібен сайт, який не підтримується `yt-dlp`, додайте виконуваний скрипт у каталог `./plugins`:

- Плагін може бути написаний будь-якою мовою (Python, Bash, Node.js, Go тощо).
- Він отримує посилання першим аргументом командного рядка і виводить пряме посилання на потік або JSON із заголовками.
- Приклад: [examples/plugin-example.py](../examples/plugin-example.py).

---

## Тестування та діагностика

Можна протестувати вилучення і завантаження прямо в консолі контейнера, без Telegram:

```bash
docker compose run --rm bot fetch "https://youtu.be/..."        # відео
docker compose run --rm bot fetch "https://youtu.be/..." audio   # аудіо
docker compose run --rm bot fetch "https://youtu.be/..." 480     # обмеження роздільної здатності
```

---

## Ліцензія

Проект розповсюджується за ліцензією [MIT](../LICENSE).