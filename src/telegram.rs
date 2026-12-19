//! Thin Telegram Bot API client: just the handful of methods the bot needs.
//! Files are streamed from disk, never buffered in memory.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::TryStreamExt;
use reqwest::multipart::{Form, Part};
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;

use crate::config::Config;

const SHORT_TIMEOUT: Duration = Duration::from_secs(30);
/// Prefix returned by `getFile` when the local Bot API server runs with `--local`.
const LOCAL_API_DIR: &str = "/var/lib/telegram-bot-api";

/// Map a local Bot API `getFile` path to a path this process can read.
/// `--local` servers return absolute paths in their own filesystem; either the
/// data dir is mounted at the same path, or `API_LOCAL_FILES_DIR` maps it.
pub fn local_file_path(file_path: &str, files_dir: Option<&Path>) -> Option<PathBuf> {
    if !Path::new(file_path).is_absolute() {
        return None;
    }
    if let Some(dir) = files_dir {
        if let Some(rest) = file_path.strip_prefix(LOCAL_API_DIR) {
            return Some(dir.join(rest.trim_start_matches('/')));
        }
    }
    Path::new(file_path).is_file().then(|| PathBuf::from(file_path))
}

/// A private Telegram post link (`t.me/c/<chat>/[<topic>/]<message>`).
///
/// Only chats the bot can access can be copied; the link itself carries no
/// credentials. `[<topic>/]` is ignored because message ids are unique in a
/// supergroup and `copyMessage` has no source-thread parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TgLink {
    pub chat_id: i64,
    pub message_id: i64,
}

pub fn parse_private_link(url: &str) -> Option<TgLink> {
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let rest = rest.split(['?', '#']).next().unwrap_or("");
    let (host, path) = rest.split_once('/')?;
    let host = host.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    if !matches!(host, "t.me" | "telegram.me" | "telegram.dog") {
        return None;
    }
    let segs: Vec<&str> = path.trim_matches('/').split('/').filter(|s| !s.is_empty()).collect();
    if !(3..=4).contains(&segs.len()) || !segs[0].eq_ignore_ascii_case("c") {
        return None;
    }
    let channel: i64 = segs[1].parse().ok().filter(|n| *n > 0)?;
    let message_id: i64 = segs.last()?.parse().ok().filter(|n| *n > 0)?;
    let chat_id: i64 = format!("-100{channel}").parse().ok()?;
    Some(TgLink { chat_id, message_id })
}

pub fn file_stem(name: &str) -> String {
    Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or(name).to_string()
}

pub fn media_extension(
    file_path: &str,
    file_name: Option<&str>,
    mime_type: Option<&str>,
    kind: crate::types::Kind,
) -> String {
    let clean = |e: &str| !e.is_empty() && e.len() <= 10 && e.chars().all(|c| c.is_ascii_alphanumeric());
    let from =
        |p: &str| Path::new(p).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).filter(|e| clean(e));
    if let Some(ext) = file_name.and_then(from) {
        return ext;
    }
    if let Some(ext) = from(file_path) {
        return ext;
    }
    match mime_type.unwrap_or("").to_ascii_lowercase().as_str() {
        "video/mp4" => "mp4".into(),
        "video/webm" => "webm".into(),
        "video/quicktime" => "mov".into(),
        "video/x-matroska" => "mkv".into(),
        "audio/mpeg" => "mp3".into(),
        "audio/mp4" | "audio/x-m4a" | "audio/m4a" => "m4a".into(),
        "audio/ogg" | "audio/opus" => "ogg".into(),
        "audio/aac" => "aac".into(),
        "audio/flac" | "audio/x-flac" => "flac".into(),
        "audio/wav" | "audio/x-wav" => "wav".into(),
        "image/jpeg" => "jpg".into(),
        "image/png" => "png".into(),
        "image/webp" => "webp".into(),
        "image/gif" => "gif".into(),
        _ => match kind {
            crate::types::Kind::Audio => "m4a",
            crate::types::Kind::Video => "mp4",
        }
        .into(),
    }
}

#[derive(Debug)]
pub enum TgError {
    Api { code: i64, desc: String, retry_after: Option<u64> },
    Net(String),
}

impl TgError {
    pub fn retry_after(&self) -> Option<u64> {
        match self {
            TgError::Api { retry_after, .. } => *retry_after,
            TgError::Net(_) => None,
        }
    }

    pub fn code(&self) -> Option<i64> {
        match self {
            TgError::Api { code, .. } => Some(*code),
            TgError::Net(_) => None,
        }
    }
}

impl fmt::Display for TgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TgError::Api { code, desc, .. } => write!(f, "Telegram API {code}: {desc}"),
            TgError::Net(e) => write!(f, "network: {e}"),
        }
    }
}

/// reqwest errors embed the request URL, which contains the bot token.
fn net(e: reqwest::Error) -> TgError {
    let e = e.without_url();
    let mut msg = e.to_string();
    let mut source = std::error::Error::source(&e);
    while let Some(s) = source {
        msg.push_str(": ");
        msg.push_str(&s.to_string());
        source = s.source();
    }
    TgError::Net(msg)
}

#[derive(Deserialize)]
struct Envelope<T> {
    ok: bool,
    result: Option<T>,
    description: Option<String>,
    error_code: Option<i64>,
    parameters: Option<Parameters>,
}

#[derive(Deserialize)]
struct Parameters {
    retry_after: Option<u64>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct User {
    pub id: i64,
    #[serde(default)]
    pub is_bot: bool,
    pub username: Option<String>,
    pub language_code: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Chat {
    pub id: i64,
    #[serde(rename = "type", default)]
    pub kind: String,
}

impl Chat {
    pub fn is_group(&self) -> bool {
        self.kind == "group" || self.kind == "supergroup"
    }
}

#[derive(Deserialize, Debug)]
pub struct Entity {
    #[serde(rename = "type")]
    pub kind: String,
    pub url: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct PhotoSize {
    pub file_id: String,
    pub file_size: Option<u64>,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
}

#[derive(Deserialize, Debug, Clone)]
pub struct FileRef {
    pub file_id: String,
    pub file_size: Option<u64>,
    pub duration: Option<u32>,
    pub height: Option<u32>,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub title: Option<String>,
    pub performer: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct TgFile {
    pub file_size: Option<u64>,
    pub file_path: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct Message {
    pub message_id: i64,
    pub from: Option<User>,
    pub chat: Chat,
    pub text: Option<String>,
    pub caption: Option<String>,
    #[serde(default)]
    pub entities: Vec<Entity>,
    #[serde(default)]
    pub caption_entities: Vec<Entity>,
    pub message_thread_id: Option<i64>,
    #[serde(default)]
    pub is_topic_message: bool,
    pub reply_to_message: Option<Box<Message>>,
    pub video: Option<FileRef>,
    pub animation: Option<FileRef>,
    pub audio: Option<FileRef>,
    pub voice: Option<FileRef>,
    pub document: Option<FileRef>,
    pub photo: Option<Vec<PhotoSize>>,
    #[serde(default)]
    pub forward_origin: Option<Value>,
    #[serde(default)]
    pub forward_from_chat: Option<Value>,
    #[serde(default)]
    pub forward_from: Option<User>,
    #[serde(default)]
    pub forward_sender_name: Option<String>,
}

impl Message {
    /// Forum topic this message belongs to (None for "General" / non-forums).
    pub fn thread(&self) -> Option<i64> {
        if self.is_topic_message {
            self.message_thread_id
        } else {
            None
        }
    }

    pub fn is_forwarded(&self) -> bool {
        self.forward_origin.is_some()
            || self.forward_from_chat.is_some()
            || self.forward_from.is_some()
            || self.forward_sender_name.as_deref().is_some_and(|s| !s.is_empty())
    }
}

#[derive(Deserialize, Debug)]
pub struct CallbackQuery {
    pub id: String,
    pub from: User,
    pub message: Option<Message>,
    pub data: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct Update {
    pub message: Option<Message>,
    pub callback_query: Option<CallbackQuery>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MediaKind {
    Video,
    Audio,
    Photo,
    Document,
}

impl MediaKind {
    fn method(self) -> &'static str {
        match self {
            MediaKind::Video => "sendVideo",
            MediaKind::Audio => "sendAudio",
            MediaKind::Photo => "sendPhoto",
            MediaKind::Document => "sendDocument",
        }
    }

    fn field(self) -> &'static str {
        match self {
            MediaKind::Video => "video",
            MediaKind::Audio => "audio",
            MediaKind::Photo => "photo",
            MediaKind::Document => "document",
        }
    }
}

pub enum Source<'a> {
    /// Re-send something Telegram already has.
    FileId(&'a str),
    /// Stream the file over HTTP.
    Upload(&'a Path),
    /// Local Bot API server only: let the server read the file from disk.
    LocalUri(&'a Path),
}

pub struct Media<'a> {
    pub kind: MediaKind,
    pub chat_id: i64,
    pub thread_id: Option<i64>,
    pub source: Source<'a>,
    pub file_name: &'a str,
    pub caption: Option<&'a str>,
    pub duration: Option<u32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub title: Option<&'a str>,
    pub performer: Option<&'a str>,
    pub thumb: Option<&'a Path>,
}

#[derive(Clone)]
pub struct Bot {
    http: reqwest::Client,
    base: String,
    file_base: String,
    pub id: i64,
    pub username: String,
}

impl Bot {
    pub fn new(cfg: &Config) -> Result<Bot, String> {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(15))
            .pool_idle_timeout(Duration::from_secs(90))
            .pool_max_idle_per_host(16)
            .tcp_keepalive(Duration::from_secs(60))
            .tcp_nodelay(true)
            .user_agent(concat!("tg-media-bot/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| format!("http client: {e}"))?;
        Ok(Bot {
            http,
            base: format!("{}/bot{}", cfg.api_url, cfg.bot_token),
            file_base: format!("{}/file/bot{}", cfg.api_url, cfg.bot_token),
            id: 0,
            username: String::new(),
        })
    }

    async fn finish<T: DeserializeOwned>(resp: Result<reqwest::Response, reqwest::Error>) -> Result<T, TgError> {
        let bytes = resp.map_err(net)?.bytes().await.map_err(net)?;
        let env: Envelope<T> =
            serde_json::from_slice(&bytes).map_err(|e| TgError::Net(format!("unexpected response: {e}")))?;
        if env.ok {
            env.result.ok_or_else(|| TgError::Net("response without result".into()))
        } else {
            Err(TgError::Api {
                code: env.error_code.unwrap_or(0),
                desc: crate::util::redact_paths(&env.description.unwrap_or_default()),
                retry_after: env.parameters.and_then(|p| p.retry_after),
            })
        }
    }

    async fn call<T: DeserializeOwned>(&self, method: &str, body: &Value, timeout: Duration) -> Result<T, TgError> {
        let req = self.http.post(format!("{}/{method}", self.base)).json(body).timeout(timeout);
        Self::finish(req.send().await).await
    }

    /// Fetch our own identity; must be called once before polling.
    pub async fn init(&mut self) -> Result<(), TgError> {
        let me: User = self.call("getMe", &json!({}), SHORT_TIMEOUT).await?;
        self.id = me.id;
        self.username = me.username.unwrap_or_default();
        Ok(())
    }

    /// Long-poll for updates. Returns `(next_offset, updates)`; updates that
    /// fail to parse are skipped rather than wedging the queue.
    pub async fn get_updates(&self, offset: i64, wait_secs: u64) -> Result<(i64, Vec<Update>), TgError> {
        let body = json!({
            "offset": offset,
            "timeout": wait_secs,
            "limit": 50,
            "allowed_updates": ["message", "callback_query"],
        });
        let raw: Vec<Value> = self.call("getUpdates", &body, Duration::from_secs(wait_secs + 15)).await?;
        let mut next = offset;
        let mut updates = Vec::with_capacity(raw.len());
        for value in raw {
            if let Some(id) = value.get("update_id").and_then(Value::as_i64) {
                next = next.max(id + 1);
            }
            match serde_json::from_value::<Update>(value) {
                Ok(u) => updates.push(u),
                Err(e) => log::warn!("skipping unparsable update: {e}"),
            }
        }
        Ok((next, updates))
    }

    /// Forward a message into `chat_id` and return the resulting message, used
    /// to obtain a `file_id` for a private post link. Callers delete the copy.
    pub async fn forward_message(
        &self,
        chat_id: i64,
        from_chat_id: i64,
        message_id: i64,
        thread_id: Option<i64>,
    ) -> Result<Message, TgError> {
        let mut body = json!({
            "chat_id": chat_id,
            "from_chat_id": from_chat_id,
            "message_id": message_id,
            "disable_notification": true,
        });
        if let Some(t) = thread_id {
            body["message_thread_id"] = json!(t);
        }
        self.call("forwardMessage", &body, Duration::from_secs(60)).await
    }

    pub async fn get_file(&self, file_id: &str, timeout: Duration) -> Result<TgFile, TgError> {
        self.call("getFile", &json!({ "file_id": file_id }), timeout).await
    }

    /// Stream a Bot API file (from `getFile`) to `dest`. Calls `on_progress`
    /// after each written chunk with `(bytes_written, total_bytes)`.
    pub async fn download_file(
        &self,
        file_path: &str,
        dest: &Path,
        timeout: Duration,
        total_hint: Option<u64>,
        mut on_progress: impl FnMut(u64, Option<u64>),
    ) -> Result<u64, TgError> {
        let url = format!("{}/{}", self.file_base, file_path.trim_start_matches('/'));
        let resp = self.http.get(url).timeout(timeout).send().await.map_err(net)?;
        if !resp.status().is_success() {
            return Err(TgError::Net(format!("file download failed: HTTP {}", resp.status())));
        }
        let total = resp.content_length().or(total_hint);
        let mut file =
            tokio::fs::File::create(dest).await.map_err(|e| TgError::Net(format!("{}: {e}", dest.display())))?;
        let mut stream = resp.bytes_stream();
        let mut written = 0u64;
        while let Some(chunk) = stream.try_next().await.map_err(net)? {
            file.write_all(&chunk).await.map_err(|e| TgError::Net(format!("{}: {e}", dest.display())))?;
            written += chunk.len() as u64;
            on_progress(written, total);
        }
        file.flush().await.map_err(|e| TgError::Net(format!("{}: {e}", dest.display())))?;
        Ok(written)
    }

    pub async fn send_message(
        &self,
        chat_id: i64,
        thread_id: Option<i64>,
        text: &str,
        markup: Option<Value>,
        reply_to: Option<i64>,
    ) -> Result<Message, TgError> {
        let mut body = json!({
            "chat_id": chat_id,
            "text": text,
            "parse_mode": "HTML",
            "link_preview_options": { "is_disabled": true },
        });
        if let Some(t) = thread_id {
            body["message_thread_id"] = json!(t);
        }
        if let Some(m) = markup {
            body["reply_markup"] = m;
        }
        if let Some(r) = reply_to {
            body["reply_parameters"] = json!({
                "message_id": r,
                "allow_sending_without_reply": true,
            });
        }
        self.call("sendMessage", &body, SHORT_TIMEOUT).await
    }

    pub async fn send_photo(
        &self,
        chat_id: i64,
        thread_id: Option<i64>,
        photo: &str,
        caption: &str,
        markup: Option<Value>,
        reply_to: Option<i64>,
    ) -> Result<Message, TgError> {
        let mut body = json!({
            "chat_id": chat_id,
            "photo": photo,
            "caption": caption,
            "parse_mode": "HTML",
        });
        if let Some(t) = thread_id {
            body["message_thread_id"] = json!(t);
        }
        if let Some(m) = markup {
            body["reply_markup"] = m;
        }
        if let Some(r) = reply_to {
            body["reply_parameters"] = json!({
                "message_id": r,
                "allow_sending_without_reply": true,
            });
        }
        self.call("sendPhoto", &body, SHORT_TIMEOUT).await
    }

    /// Edit a message's text; passing no markup removes any inline keyboard.
    pub async fn edit_message(
        &self,
        chat_id: i64,
        message_id: i64,
        text: &str,
        markup: Option<Value>,
    ) -> Result<(), TgError> {
        let mut body = json!({
            "chat_id": chat_id,
            "message_id": message_id,
            "text": text,
            "parse_mode": "HTML",
            "link_preview_options": { "is_disabled": true },
        });
        if let Some(m) = markup {
            body["reply_markup"] = m;
        }
        match self.call::<IgnoredAny>("editMessageText", &body, SHORT_TIMEOUT).await {
            Ok(_) => Ok(()),
            // Same text as before — not an error for our purposes.
            Err(TgError::Api { desc, .. }) if desc.contains("message is not modified") => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Edit a media message's caption; passing no markup removes any inline keyboard.
    pub async fn edit_message_caption(
        &self,
        chat_id: i64,
        message_id: i64,
        caption: &str,
        markup: Option<Value>,
    ) -> Result<(), TgError> {
        let mut body = json!({
            "chat_id": chat_id,
            "message_id": message_id,
            "caption": caption,
            "parse_mode": "HTML",
        });
        if let Some(m) = markup {
            body["reply_markup"] = m;
        }
        match self.call::<IgnoredAny>("editMessageCaption", &body, SHORT_TIMEOUT).await {
            Ok(_) => Ok(()),
            Err(TgError::Api { desc, .. }) if desc.contains("message is not modified") => Ok(()),
            Err(e) => Err(e),
        }
    }

    pub async fn delete_message(&self, chat_id: i64, message_id: i64) -> Result<(), TgError> {
        let body = json!({ "chat_id": chat_id, "message_id": message_id });
        for _ in 0..=3 {
            match self.call::<IgnoredAny>("deleteMessage", &body, SHORT_TIMEOUT).await {
                Ok(_) => return Ok(()),
                Err(e) if e.retry_after().is_some_and(|s| s <= 30) => {
                    tokio::time::sleep(Duration::from_secs(e.retry_after().unwrap_or(1) + 1)).await;
                }
                Err(TgError::Api { desc, .. }) if desc.contains("message to delete not found") => return Ok(()),
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    pub async fn send_chat_action(&self, chat_id: i64, action: &str, thread_id: Option<i64>) -> Result<(), TgError> {
        let mut body = json!({
            "chat_id": chat_id,
            "action": action,
        });
        if let Some(t) = thread_id {
            body["message_thread_id"] = json!(t);
        }
        self.call::<IgnoredAny>("sendChatAction", &body, Duration::from_secs(5)).await.map(|_| ())
    }

    pub async fn delete_messages(&self, chat_id: i64, message_ids: &[i64]) -> Result<(), TgError> {
        if message_ids.is_empty() {
            return Ok(());
        }
        let body = json!({ "chat_id": chat_id, "message_ids": message_ids });
        match self.call::<IgnoredAny>("deleteMessages", &body, SHORT_TIMEOUT).await {
            Ok(_) => Ok(()),
            Err(e) => {
                log::debug!("deleteMessages failed ({e}), falling back to individual deleteMessage");
                for &id in message_ids {
                    let _ = self.delete_message(chat_id, id).await;
                }
                Ok(())
            }
        }
    }

    pub async fn answer_callback(&self, id: &str, text: Option<&str>, alert: bool) {
        let mut body = json!({ "callback_query_id": id });
        if let Some(t) = text {
            body["text"] = json!(t);
            body["show_alert"] = json!(alert);
        }
        if let Err(e) = self.call::<IgnoredAny>("answerCallbackQuery", &body, SHORT_TIMEOUT).await {
            log::debug!("answerCallbackQuery: {e}");
        }
    }

    /// `commands` is a list of `(command, description)`. `language` scopes the
    /// list to users with that Telegram UI language; `chat_id` to one chat.
    pub async fn set_commands(
        &self,
        commands: &[(&str, &str)],
        language: Option<&str>,
        chat_id: Option<i64>,
    ) -> Result<(), TgError> {
        let list: Vec<Value> = commands.iter().map(|(c, d)| json!({ "command": c, "description": d })).collect();
        let mut body = json!({ "commands": list });
        if let Some(l) = language {
            body["language_code"] = json!(l);
        }
        if let Some(c) = chat_id {
            body["scope"] = json!({ "type": "chat", "chat_id": c });
        }
        self.call::<IgnoredAny>("setMyCommands", &body, SHORT_TIMEOUT).await.map(|_| ())
    }

    /// Send a video/audio/document. `sent` (if given) is advanced as bytes of
    /// the main file leave the process, for upload progress.
    pub async fn send_media(&self, m: &Media<'_>, sent: Option<Arc<AtomicU64>>) -> Result<Message, TgError> {
        let mut form = Form::new().text("chat_id", m.chat_id.to_string());
        if let Some(t) = m.thread_id {
            form = form.text("message_thread_id", t.to_string());
        }
        if let Some(c) = m.caption {
            form = form.text("caption", c.to_string()).text("parse_mode", "HTML");
        }
        if let Some(d) = m.duration.filter(|_| matches!(m.kind, MediaKind::Video | MediaKind::Audio)) {
            form = form.text("duration", d.to_string());
        }
        if m.kind == MediaKind::Video {
            form = form.text("supports_streaming", "true");
            if let (Some(w), Some(h)) = (m.width, m.height) {
                form = form.text("width", w.to_string()).text("height", h.to_string());
            }
        }
        if m.kind == MediaKind::Audio {
            if let Some(t) = m.title {
                form = form.text("title", t.to_string());
            }
            if let Some(p) = m.performer {
                form = form.text("performer", p.to_string());
            }
        }

        let mut timeout = Duration::from_secs(120);
        match m.source {
            Source::FileId(id) => form = form.text(m.kind.field(), id.to_string()),
            Source::LocalUri(path) => {
                form = form.text(m.kind.field(), file_uri(path));
                if let Some(thumb) = m.thumb {
                    form = form.text("thumbnail", file_uri(thumb));
                }
                timeout = Duration::from_secs(4 * 3600);
            }
            Source::Upload(path) => {
                let (part, len) = file_part(path, m.file_name, sent).await?;
                form = form.part(m.kind.field(), part);
                if let Some(thumb) = m.thumb {
                    if let Ok((tpart, _)) = file_part(thumb, "thumb.jpg", None).await {
                        form = form.part("thumbnail", tpart);
                    }
                }
                // Local Bot API uploads through a proxy can queue for minutes.
                timeout = Duration::from_secs((900 + len / 65_536).min(4 * 3600));
            }
        }

        let req = self.http.post(format!("{}/{}", self.base, m.kind.method())).multipart(form).timeout(timeout);
        Self::finish(req.send().await).await
    }
}

fn file_uri(path: &Path) -> String {
    format!("file://{}", path.display())
}

async fn file_part(path: &Path, name: &str, sent: Option<Arc<AtomicU64>>) -> Result<(Part, u64), TgError> {
    let io = |e: std::io::Error| TgError::Net(format!("{name}: {e}"));
    let file = tokio::fs::File::open(path).await.map_err(io)?;
    let len = file.metadata().await.map_err(io)?.len();
    let stream = ReaderStream::with_capacity(file, 512 * 1024).inspect_ok(move |chunk| {
        if let Some(counter) = &sent {
            counter.fetch_add(chunk.len() as u64, Ordering::Relaxed);
        }
    });
    let part = Part::stream_with_length(reqwest::Body::wrap_stream(stream), len).file_name(name.to_string());
    Ok((part, len))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_private_post_links() {
        assert_eq!(
            parse_private_link("https://t.me/c/3753620582/667/9626"),
            Some(TgLink { chat_id: -1003753620582, message_id: 9626 })
        );
        assert_eq!(
            parse_private_link("http://www.t.me/c/123456/789?single"),
            Some(TgLink { chat_id: -100123456, message_id: 789 })
        );
        assert_eq!(parse_private_link("https://telegram.me/c/42/7"), Some(TgLink { chat_id: -10042, message_id: 7 }));
        assert_eq!(parse_private_link("https://t.me/somechannel/123"), None);
        assert_eq!(parse_private_link("https://t.me/c/abc/123"), None);
        assert_eq!(parse_private_link("https://youtube.com/c/123/456"), None);
    }

    #[test]
    fn maps_local_api_file_paths() {
        assert_eq!(local_file_path("videos/file_0.mp4", Some(Path::new("/srv/data"))), None);
        assert_eq!(
            local_file_path("/var/lib/telegram-bot-api/123:abc/videos/file_0.mp4", Some(Path::new("/srv/data"))),
            Some(PathBuf::from("/srv/data/123:abc/videos/file_0.mp4"))
        );
        assert_eq!(local_file_path("/var/lib/telegram-bot-api/x", None), None);
    }
}
