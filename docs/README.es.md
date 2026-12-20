# tg-media-bot

[![CI](https://github.com/antlis/tg-media-bot/actions/workflows/ci.yml/badge.svg)](https://github.com/antlis/tg-media-bot/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

**🌐 [Sitio web y descripción](https://antlis.is-a.dev/tg-media-bot/)**

[English](../README.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [**Español**](README.es.md)

![Demo](../assets/demo.gif)

Un bot de Telegram autohospedado, rápido y ligero, escrito en **Rust**, que descarga vídeo y audio de redes sociales y plataformas de vídeo y los envía directamente al chat.

El bot está diseñado para el máximo rendimiento y el mínimo consumo de recursos: consume unos **4,5 MB de RAM** en reposo, supervisa estrictamente los procesos hijos, protege el servidor de sobrecargas y OOM, y permite enviar archivos de hasta **2 GB por mensaje** — los archivos más grandes se dividen en partes automáticamente.

---

## Características

- ⚡ **Alta velocidad, bajo consumo de memoria** — núcleo en Rust con runtime asíncrono. El bot se mantiene estable incluso en los VPS más baratos.
- 📦 **Archivos de hasta 2 GB por mensaje** — un servidor local de Telegram Bot API integrado evita el límite estándar de 50 MB; los vídeos y audios más grandes se dividen en partes y se envían como mensajes separados.
- 🎯 **Selector de calidad** — botones interactivos para enlaces (máximo, 1080p, 720p, 480p, 360p o solo audio) y medios reenviados (mejor calidad o solo audio). Las fotos reenviadas se descargan al instante. Fija una opción por defecto para enlaces con `/quality`.
- 📎 **Reenvío directo y respuestas de Telegram** — en privado, envía o reenvía al bot una foto, vídeo, audio, nota de voz o documento y lo descargará automáticamente. En grupos, responde al mensaje multimedia mencionando al bot (o dirígete al bot) para descargar el adjunto. No hace falta enlace; los nombres técnicos o poco informativos de los adjuntos no aparecen en las descripciones.
- 🚀 **Caché inteligente (entrega instantánea)** — los medios descargados antes se reenvían al instante por `file_id`, sin redescargar. Los enlaces se normalizan (YouTube Shorts, publicaciones de X/Twitter, …) y los duplicados se detectan antes de iniciar la descarga.
- 🧹 **Chat limpio** — los mensajes de servicio («Descargando…»), el menú de calidad y el mensaje original con el enlace se eliminan tras un envío correcto; el enlace de origen y el título quedan en la descripción del archivo.
- 👥 **Cola justa** — una cola personal por usuario, para que un spammer no bloquee al resto.
- 🌐 **Multilingüe** — inglés, ruso, ucraniano, español, portugués, indonesio, hindi, árabe, turco y persa, detectados automáticamente del cliente de Telegram y cambiables con `/lang`.
- 🛡️ **Seguridad** — lista blanca de usuarios (`ALLOWED_USERS`), protección SSRF (las peticiones a redes privadas y `localhost` se bloquean).

---

## Sitios soportados

Gracias al motor `yt-dlp` el bot soporta **más de 1000 servicios**, incluidos:

- **YouTube** (vídeos, Shorts, listas de reproducción, YouTube Music)
- **TikTok** (vídeo y sonido)
- **Instagram** (Reels, publicaciones, historias)
- **X (Twitter)** (vídeo y GIF)
- **Reddit** (vídeo con sonido)
- **Telegram** (enlaces públicos a publicaciones, enlaces privados `t.me/c/...` de chats donde está el bot y medios reenviados directamente al bot — los enlaces privados requieren que el bot sea miembro y que el mensaje siga existiendo)
- **VK & Rutube**
- **Twitch** (clips y VOD)
- **Vimeo, SoundCloud, Pinterest** y muchos más

*Si un sitio no está soportado por yt-dlp, el bot se puede ampliar con plugins externos.*

---

## Inicio rápido en un VPS (Docker)

Sirve cualquier servidor con Linux (Ubuntu / Debian).

### Instalación en 5 pasos

1. **Conéctate al servidor por SSH:**
   ```bash
   ssh root@ip.de.tu.servidor
   ```

2. **Instala Docker** (si aún no está instalado):
   ```bash
   curl -fsSL https://get.docker.com | sh
   ```

3. **Crea un directorio para el bot y descarga la configuración:**
   ```bash
   mkdir -p tg-media-bot && cd tg-media-bot
   curl -fSL https://raw.githubusercontent.com/antlis/tg-media-bot/master/docker-compose.yml -o docker-compose.yml
   curl -fSL https://raw.githubusercontent.com/antlis/tg-media-bot/master/.env.example -o .env
   ```

4. **Rellena `.env`:**
   ```bash
   nano .env
   ```
   Ajustes mínimos necesarios:
   - `BOT_TOKEN` — token del bot de [@BotFather](https://t.me/BotFather).
   - `ALLOWED_USERS` — tus IDs de Telegram, separados por comas (consíguelos con [@userinfobot](https://t.me/userinfobot)), para que solo tú o tus amigos usen el bot. Déjalo vacío para abrir el acceso a todos.
   - `TELEGRAM_API_ID` y `TELEGRAM_API_HASH` — de [my.telegram.org/apps](https://my.telegram.org/apps). Necesarios para enviar archivos de hasta **2 GB por mensaje** vía el Bot API local (los medios más grandes se dividen en partes).

   > 💡 **Arranque simplificado sin API ID/Hash (límite de 50 MB por mensaje):**
   > Si te bastan mensajes de 50 MB, elimina del `docker-compose.yml` el servicio `telegram-bot-api` y las líneas `API_SERVER_URL` / `LOCAL_API_SHARED_FILES`. Entonces bastan `BOT_TOKEN` y `ALLOWED_USERS`; los medios más grandes se dividirán igualmente en partes de 50 MB.

5. **Inicia el bot:**
   ```bash
   docker compose up -d
   docker compose logs -f bot
   ```

### Formas alternativas de ejecutarlo

<details>
<summary><b>Compilar localmente desde el código (Docker)</b></summary>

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
<summary><b>Ejecutar sin Docker (systemd)</b></summary>

Requiere `yt-dlp`, `ffmpeg`, `ffprobe` en el `PATH`, además de `deno` para YouTube:

```bash
cargo build --release
sudo install -m755 target/release/tg-media-bot /usr/local/bin/
sudo install -Dm600 .env /etc/tg-media-bot/env
sudo cp packaging/tg-media-bot.service /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now tg-media-bot
```
</details>

<details>
<summary><b>Instalar con Nix</b></summary>

```bash
nix run github:antlis/tg-media-bot        # BOT_TOKEN etc. se toman del entorno
nix develop                              # shell de desarrollo: cargo + yt-dlp + ffmpeg + deno
devenv shell                             # lo mismo con el CLI de devenv
devenv tasks run cargo:fmt               # formatear; también cargo:lint / cargo:test
devenv tasks run cargo:check             # comprobar fmt + clippy + tests
```

Para home-manager, importa `homeManagerModules.default` y activa
`services.tg-media-bot` — se ejecuta como servicio de usuario, guarda el
estado en `~/.local/state/tg-media-bot` y lee `BOT_TOKEN` de
`environmentFile` (variables extra van en `settings`). No ejecutes a la vez
el bot de Nix y el contenedor Docker `bot` sobre el mismo token — ambos
harían polling del mismo token.
</details>

---

## Actualizar el bot

Si el bot corre con **Docker Compose** (la forma estándar):

```bash
cd tg-media-bot
docker compose pull && docker compose up -d
```

> *Nota: el motor `yt-dlp` dentro del contenedor también se actualiza solo una vez al día (cuando no hay descargas activas).*

<details>
<summary><b>Si lo instalaste desde el código</b></summary>

**Docker (compilación local):**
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
nix run github:antlis/tg-media-bot   # los flakes fijan nixpkgs; `nix flake update` los actualiza
```
</details>

---

## Perfil localizado del bot

Telegram puede mostrar un nombre, una sección About y una descripción del bot según el idioma del cliente. Aplica el perfil incluido (inglés por defecto, además de RU, UK, ES, PT, ID, HI, AR, TR y FA):

```bash
BOT_TOKEN=123:abc python3 scripts/localize-bot.py
```

Edita `PROFILES` en el script para personalizar los metadatos de tu despliegue, o ejecútalo con `--dry-run` para comprobar las longitudes. El script solo cambia los metadatos del perfil de Telegram; la interfaz del bot y el menú de comandos usan los mismos 10 idiomas y siguen a `/lang`.

---

## Comandos del bot

| Comando | Descripción |
|---|---|
| *un enlace de medios* | El bot ofrece elegir calidad y encola la descarga |
| *un adjunto reenviado o enviado* | Las fotos se descargan al instante; los vídeos, audios, notas de voz y documentos ofrecen mejor calidad o solo audio |
| `/start`, `/lang` | Elegir idioma de la interfaz (EN, RU, UK, ES, PT, ID, HI, AR, TR, FA) |
| `/help` | Resumen de funciones y límites actuales del servidor |
| `/support` | Abrir el enlace configurado de la comunidad de soporte (cuando se define `SUPPORT_URL`) |
| `/quality` | Fijar una calidad por defecto (o volver a preguntar en cada mensaje) |
| `/formats <enlace>` | Forzar la elección de calidad (aunque haya una guardada) |
| `/status` | Estado de tu cola e IDs de descargas activas |
| `/cancel [id]` / `/cancel all` | Cancelar una descarga o toda tu cola |
| `/clear [n]` | Borrar los últimos `n` mensajes del bot en el chat (100 por defecto) |
| `/minimal on\|off` | Modo minimalista (sin estados de progreso, descripciones largas ni títulos en el selector de calidad) |
| `/topic lock\|unlock\|status` | Restringir el bot a un tema del foro en un supergrupo |
| `/stats`, `/admin` | Monitorización de CPU, memoria, disco y colas *(solo admins)* |
| `/cleancache` | Forzar el borrado de la caché de `file_id` *(solo admins)* |
| `/broadcast <texto>` | Enviar un aviso a todos los chats activos *(solo admins)* |

### Grupos

Cuando un usuario permitido (`ALLOWED_USERS`) escribe al bot en un grupo, el grupo se activa y todos sus miembros pueden usarlo. Para que el bot reaccione a enlaces sueltos sin `@`, desactiva **Group Privacy** en los ajustes del bot vía [@BotFather](https://t.me/BotFather). En los grupos, los mensajes reenviados y los medios solo se procesan si respondes al bot o lo mencionas con `@`; también puedes responder a un mensaje multimedia existente mencionando al bot para descargar ese adjunto. Los enlaces sueltos en grupos activos siguen funcionando igual.

---

## Configuración principal (`.env`)

Los comentarios detallados de cada opción están en [.env.example](../.env.example).

| Variable | Por defecto | Descripción |
|---|---|---|
| `BOT_TOKEN` | — | Token del bot de Telegram |
| `ALLOWED_USERS` | — | IDs de usuario con acceso (separados por comas) |
| `ADMIN_USERS` | — | IDs de administradores (estadísticas, avisos) |
| `MAX_PARALLEL_DOWNLOADS` | `1` | Descargas simultáneas de todo el bot |
| `USER_QUEUE_SIZE` | `100` | Tamaño máximo de la cola personal por usuario |
| `RATE_LIMIT_PER_USER` | `1` | Cuántos enlaces de un usuario se descargan a la vez |
| `MAX_QUEUE_SIZE` | `1000` | Tamaño máximo de la cola común del bot |
| `MAX_FILE_SIZE_MB` | límite del API | Tamaño máximo de cada parte en MB; el vídeo/audio más grande se divide en partes (límite de Telegram: 50 público / 2000 local) |
| `API_LOCAL_FILES_DIR` | — | Ruta del host al directorio `/var/lib/telegram-bot-api` del servidor Bot API local; necesaria para enlaces privados `t.me/c` en modo `--local` (Docker Compose lo monta en la misma ruta) |
| `MAX_DURATION_MIN` | `180` | Duración máxima de vídeo en minutos (0 — sin límite) |
| `MAX_HEIGHT` | `1080` | Altura máxima de vídeo (`1440` para 2K) |
| `MIN_FREE_DISK_MB` | `300` | Espacio libre mínimo antes de iniciar una descarga |
| `CHILD_NICE` | `10` | Prioridad de los procesos `yt-dlp`/`ffmpeg` (0 — normal, 19 — mínima) |
| `BLOCK_PRIVATE_URLS` | `true` | Bloquear enlaces a redes privadas y `localhost` |
| `ATTRIBUTION_ENABLED` | `false` | Añadir una línea promocional bajo las descripciones de los medios enviados, incluidos los cacheados (oculta en modo mínimo) |
| `ATTRIBUTION_TEXT` | `📥 Downloaded via @media_dlx_bot` | Texto añadido cuando la atribución está activada |
| `SUPPORT_URL` | — | URL opcional de la comunidad de soporte; activa `/support` y el botón en `/start` |
| `METRICS_ENABLED` | `false` | Expone métricas de Prometheus en `METRICS_ADDR/metrics` y `/healthz` |
| `METRICS_ADDR` | `127.0.0.1:9091` | Dirección del endpoint HTTP de métricas (déjalo en loopback si Prometheus no es remoto) |
| `MEDIA_PROXY_URL` | — | Proxy solo para descargas de yt-dlp; `PROXY_URL` sigue funcionando como alias |
| `TELEGRAM_API_PROXY_TYPE` | `http` | Tipo de proxy para el servidor local de Bot API (TDLib): `http` / `socks5` / `mtproto` |
| `TELEGRAM_API_PROXY_SERVER` | — | Host del proxy para el servidor local de Bot API (sin esquema) |
| `TELEGRAM_API_PROXY_PORT` | — | Puerto del proxy (obligatorio si se indica el host) |
| `TELEGRAM_API_PROXY_LOGIN` | — | Usuario del proxy (opcional, no se usa con `mtproto`) |
| `TELEGRAM_API_PROXY_PASSWORD` | — | Contraseña del proxy (opcional, no se usa con `mtproto`) |
| `TELEGRAM_API_PROXY_SECRET` | — | Secreto para `mtproto`, copiado de un enlace `t.me/proxy?server=…&port=…&secret=…` |

Un enlace MTProto como `https://t.me/proxy?server=proxy.example.com&port=8888&secret=<secret>` corresponde a `TELEGRAM_API_PROXY_TYPE=mtproto`, `TELEGRAM_API_PROXY_SERVER=proxy.example.com`, `TELEGRAM_API_PROXY_PORT=8888` y `TELEGRAM_API_PROXY_SECRET=<secret>`.

---

## Monitorización y analítica

El bot expone métricas de Prometheus y una comprobación de salud; el endpoint está desactivado por defecto. Actívalo en `.env`:

```env
METRICS_ENABLED=true
METRICS_ADDR=127.0.0.1:9091
```

Comprueba con `curl http://127.0.0.1:9091/metrics` y `curl http://127.0.0.1:9091/healthz`. En Docker Compose publica el puerto (`127.0.0.1:9091:9091`) y usa `METRICS_ADDR=0.0.0.0:9091` dentro del contenedor.

Ejemplo de `prometheus.yml`:

```yaml
scrape_configs:
  - job_name: tg-media-bot
    static_configs:
      - targets: ["127.0.0.1:9091"]
```

Añade Prometheus como fuente de datos en Grafana. Consultas útiles:

```promql
sum by (chat_type) (rate(tg_media_bot_messages_total[5m]))
sum by (source, quality) (rate(tg_media_bot_jobs_started_total[5m]))
sum by (result) (rate(tg_media_bot_jobs_finished_total[5m]))
```

Las métricas incluyen mensajes por tipo de chat, comandos, trabajos por origen/calidad/resultado, errores, caché, duración de trabajos y gauges de trabajos activos, uptime, memoria, espacio libre, caché y chats conocidos. Alerta de caída: `up{job="tg-media-bot"} == 0`. El endpoint no tiene autenticación: mantenlo en loopback o protégelo a nivel de red. La referencia completa de métricas está en el [README en inglés](../README.md#monitoring--analytics).

### Logs en Grafana / Loki

El bot escribe logs en **stderr**: en systemd van al journal y en Docker usa `docker compose logs -f bot`. `LOG_FILE` es opcional y solo añade una copia local rotada (5 MB, 3 copias).

Para buscar y mostrar logs de trabajos en Grafana, envía el journal a Loki mediante Grafana Alloy y añade una etiqueta para las unidades systemd de usuario `__journal__systemd_user_unit` → `user_unit`. Consultas:

```logql
# Solicitudes con ID de usuario, chat, calidad y URL
{user_unit="tg-media-bot.service"} |= "queued:"

# Archivo descargado, caché y finalización
{user_unit="tg-media-bot.service"} |~ "(downloaded:|served from cache|failed:|upload failed:|done in )"
```

Cruza las líneas por `job <id>`: la línea `queued` incluye ID de usuario y chat, calidad y URL (o `<telegram>`), y `downloaded` incluye el nombre del archivo. Loki contiene el detalle y Prometheus mantiene métricas agregadas; protege el acceso a Loki/Grafana y configura la retención.

---

## Autenticación y cookies

Para descargar de cuentas privadas o servicios que requieren inicio de sesión (p. ej. Instagram o vídeos de YouTube con restricción de edad):

1. Exporta las cookies en formato Netscape (`cookies.txt`) con una extensión del navegador (p. ej. *Get cookies.txt LOCALLY*).
2. Coloca el archivo en `./cookies/cookies.txt` junto al `docker-compose.yml`.
3. El contenedor lo tomará automáticamente en la siguiente descarga.

---

## Plugins para sitios no soportados

Si necesitas un sitio que `yt-dlp` no soporta, añade un script ejecutable en `./plugins`:

- Un plugin puede escribirse en cualquier lenguaje (Python, Bash, Node.js, Go, …).
- Recibe el enlace como primer argumento y muestra una URL directa del stream o un JSON con cabeceras.
- Ejemplo: [examples/plugin-example.py](../examples/plugin-example.py).

---

## Pruebas y diagnóstico

Puedes probar la extracción y descarga directamente desde la consola del contenedor, sin tocar Telegram:

```bash
docker compose run --rm bot fetch "https://youtu.be/..."        # vídeo
docker compose run --rm bot fetch "https://youtu.be/..." audio   # audio
docker compose run --rm bot fetch "https://youtu.be/..." 480     # límite de resolución
```

---

## Licencia

Publicado bajo la licencia [MIT](../LICENSE).