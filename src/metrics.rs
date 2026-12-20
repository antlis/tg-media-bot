//! Prometheus metrics and a small opt-in HTTP endpoint for monitoring.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::app::App;

const HIST_BUCKETS: [f64; 10] = [1.0, 5.0, 15.0, 30.0, 60.0, 120.0, 300.0, 600.0, 1800.0, 3600.0];
const MAX_LABEL_CHARS: usize = 80;

/// Labels shared by per-job counters.
pub struct JobMeta<'a> {
    pub source: &'a str,
    pub quality: String,
}

#[derive(Default)]
struct Histogram {
    buckets: [u64; HIST_BUCKETS.len() + 1],
    sum: f64,
    count: u64,
}

pub struct Metrics {
    started: Instant,
    start_unix: f64,
    messages: Mutex<BTreeMap<String, u64>>,
    commands: Mutex<BTreeMap<String, u64>>,
    jobs_started: Mutex<BTreeMap<String, u64>>,
    jobs_finished: Mutex<BTreeMap<String, u64>>,
    job_errors: Mutex<BTreeMap<String, u64>>,
    denied: AtomicU64,
    cache_hits: AtomicU64,
    duration: Mutex<Histogram>,
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn label_value(value: &str) -> String {
    value
        .chars()
        .take(MAX_LABEL_CHARS)
        .collect::<String>()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace(['\n', '\r'], " ")
}

fn render_labels(pairs: &[(&str, &str)]) -> String {
    pairs.iter().map(|(key, value)| format!("{key}=\"{}\"", label_value(value))).collect::<Vec<_>>().join(",")
}

fn inc(map: &Mutex<BTreeMap<String, u64>>, labels: String) {
    *lock(map).entry(labels).or_default() += 1;
}

fn write_counter(out: &mut String, name: &str, help: &str, map: &Mutex<BTreeMap<String, u64>>) {
    let _ = writeln!(out, "# HELP {name} {help}");
    let _ = writeln!(out, "# TYPE {name} counter");
    for (labels, value) in lock(map).iter() {
        let _ = writeln!(out, "{name}{{{labels}}} {value}");
    }
}

fn write_gauge(out: &mut String, name: &str, help: &str, value: impl std::fmt::Display) {
    let _ = writeln!(out, "# HELP {name} {help}");
    let _ = writeln!(out, "# TYPE {name} gauge");
    let _ = writeln!(out, "{name} {value}");
}

impl Metrics {
    pub fn new() -> Self {
        let start_unix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64();
        Self {
            started: Instant::now(),
            start_unix,
            messages: Mutex::new(BTreeMap::new()),
            commands: Mutex::new(BTreeMap::new()),
            jobs_started: Mutex::new(BTreeMap::new()),
            jobs_finished: Mutex::new(BTreeMap::new()),
            job_errors: Mutex::new(BTreeMap::new()),
            denied: AtomicU64::new(0),
            cache_hits: AtomicU64::new(0),
            duration: Mutex::new(Histogram::default()),
        }
    }

    pub fn record_message(&self, chat_type: &str) {
        inc(&self.messages, render_labels(&[("chat_type", chat_type)]));
    }

    pub fn record_denied(&self) {
        self.denied.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_command(&self, command: &str) {
        inc(&self.commands, render_labels(&[("command", command)]));
    }

    pub fn record_job_started(&self, job: &JobMeta<'_>) {
        let labels = render_labels(&[("source", job.source), ("quality", job.quality.as_str())]);
        inc(&self.jobs_started, labels);
    }

    pub fn record_job_finished(&self, job: &JobMeta<'_>, result: &str) {
        let labels = render_labels(&[("source", job.source), ("quality", job.quality.as_str()), ("result", result)]);
        inc(&self.jobs_finished, labels);
    }

    pub fn record_job_error(&self, reason: &str) {
        inc(&self.job_errors, render_labels(&[("reason", reason)]));
    }

    pub fn record_cache_hit(&self) {
        self.cache_hits.fetch_add(1, Ordering::Relaxed);
    }

    pub fn observe_duration(&self, seconds: f64) {
        if !seconds.is_finite() || seconds < 0.0 {
            return;
        }
        let index = HIST_BUCKETS.iter().position(|bucket| seconds <= *bucket).unwrap_or(HIST_BUCKETS.len());
        let mut hist = lock(&self.duration);
        hist.buckets[index] += 1;
        hist.sum += seconds;
        hist.count += 1;
    }

    pub fn render(&self, app: &App) -> String {
        let mut out = String::with_capacity(4096);

        let _ = writeln!(out, "# HELP tg_media_bot_info Build information.");
        let _ = writeln!(out, "# TYPE tg_media_bot_info gauge");
        let _ = writeln!(out, "tg_media_bot_info{{version=\"{}\"}} 1", env!("CARGO_PKG_VERSION"));

        write_gauge(
            &mut out,
            "tg_media_bot_uptime_seconds",
            "Process uptime in seconds.",
            format!("{:.3}", self.started.elapsed().as_secs_f64()),
        );
        write_gauge(
            &mut out,
            "tg_media_bot_start_time_seconds",
            "Unix timestamp when the bot started.",
            format!("{:.3}", self.start_unix),
        );
        write_gauge(&mut out, "tg_media_bot_active_jobs", "Jobs currently queued or running.", app.active_jobs());
        write_gauge(
            &mut out,
            "tg_media_bot_cache_entries",
            "Entries in the persistent file_id cache.",
            app.store.cache_count(),
        );
        write_gauge(
            &mut out,
            "tg_media_bot_known_chats",
            "Chats known to the persistent store.",
            app.store.known_chats().len(),
        );
        write_gauge(
            &mut out,
            "tg_media_bot_allowed_users",
            "Configured allowlisted users (0 means public).",
            app.cfg.allowed_users.len(),
        );
        if let Some(mb) = crate::sys::process_memory_mb() {
            write_gauge(&mut out, "tg_media_bot_memory_bytes", "Resident memory usage in bytes.", mb * 1_048_576);
        }
        if let Some(mb) = crate::sys::free_space_mb(&app.cfg.temp_dir) {
            write_gauge(
                &mut out,
                "tg_media_bot_temp_free_bytes",
                "Free disk space in the temp directory in bytes.",
                mb * 1_048_576,
            );
        }

        write_counter(
            &mut out,
            "tg_media_bot_messages_total",
            "Allowed incoming Telegram messages by chat type.",
            &self.messages,
        );
        write_counter(&mut out, "tg_media_bot_commands_total", "Allowed bot commands by command name.", &self.commands);
        write_counter(
            &mut out,
            "tg_media_bot_jobs_started_total",
            "Queued download jobs by source and quality.",
            &self.jobs_started,
        );
        write_counter(
            &mut out,
            "tg_media_bot_jobs_finished_total",
            "Finished download jobs by result, source and quality.",
            &self.jobs_finished,
        );
        write_counter(
            &mut out,
            "tg_media_bot_job_errors_total",
            "Failed download jobs by error category.",
            &self.job_errors,
        );

        let denied = self.denied.load(Ordering::Relaxed);
        let _ = writeln!(out, "# HELP tg_media_bot_denied_total Incoming messages from unauthorized users.");
        let _ = writeln!(out, "# TYPE tg_media_bot_denied_total counter");
        let _ = writeln!(out, "tg_media_bot_denied_total {denied}");

        let cache_hits = self.cache_hits.load(Ordering::Relaxed);
        let _ = writeln!(out, "# HELP tg_media_bot_cache_hits_total Cached file_id deliveries.");
        let _ = writeln!(out, "# TYPE tg_media_bot_cache_hits_total counter");
        let _ = writeln!(out, "tg_media_bot_cache_hits_total {cache_hits}");

        let hist = lock(&self.duration);
        let _ = writeln!(out, "# HELP tg_media_bot_job_duration_seconds Time from job start to completion.");
        let _ = writeln!(out, "# TYPE tg_media_bot_job_duration_seconds histogram");
        let mut cumulative = 0u64;
        for (index, bucket) in HIST_BUCKETS.iter().enumerate() {
            cumulative += hist.buckets[index];
            let _ = writeln!(out, "tg_media_bot_job_duration_seconds_bucket{{le=\"{bucket}\"}} {cumulative}");
        }
        cumulative += hist.buckets[HIST_BUCKETS.len()];
        let _ = writeln!(out, "tg_media_bot_job_duration_seconds_bucket{{le=\"+Inf\"}} {cumulative}");
        let _ = writeln!(out, "tg_media_bot_job_duration_seconds_sum {:.6}", hist.sum);
        let _ = writeln!(out, "tg_media_bot_job_duration_seconds_count {}", hist.count);

        out
    }
}

/// Serve `/metrics` and `/healthz` over HTTP. Intended for a loopback listener.
pub async fn serve(app: Arc<App>, addr: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    let bound = listener.local_addr().map(|a| a.to_string()).unwrap_or_else(|_| addr.to_string());
    log::info!("metrics: listening on http://{bound}/metrics");
    serve_listener(app, listener).await
}

async fn serve_listener(app: Arc<App>, listener: TcpListener) -> std::io::Result<()> {
    loop {
        let (mut stream, _) = listener.accept().await?;
        let app = app.clone();
        tokio::spawn(async move {
            let _ = tokio::time::timeout(Duration::from_secs(5), async {
                let mut buf = [0u8; 2048];
                let n = match stream.read(&mut buf).await {
                    Ok(n) if n > 0 => n,
                    _ => return,
                };
                let request = String::from_utf8_lossy(&buf[..n]);
                let path = request.lines().next().and_then(|line| line.split_whitespace().nth(1)).unwrap_or("");
                let (status, content_type, body) = match path {
                    "/metrics" | "/" => ("200 OK", "text/plain; version=0.0.4; charset=utf-8", app.metrics.render(&app)),
                    "/healthz" => ("200 OK", "text/plain; charset=utf-8", "ok\n".to_string()),
                    _ => ("404 Not Found", "text/plain; charset=utf-8", "not found\n".to_string()),
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes()).await;
                let _ = stream.shutdown().await;
            })
            .await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::plugins::Plugins;
    use crate::state::Store;
    use crate::telegram::Bot;

    fn test_app() -> App {
        let env = crate::config::Env::from_pairs(&[("BOT_TOKEN", "1:x")]);
        let cfg = Config::from_env(&env).unwrap();
        let bot = Bot::new(&cfg).unwrap();
        let store = Store::load(&cfg.data_dir);
        App::new(cfg, bot, store, Plugins::load(None))
    }

    #[test]
    fn render_includes_usage_and_escaped_labels() {
        let app = test_app();
        let meta = JobMeta { source: "link", quality: "audio".to_string() };
        app.metrics.record_message("supergroup");
        app.metrics.record_command("status");
        app.metrics.record_job_started(&meta);
        app.metrics.record_job_finished(&meta, "success");
        app.metrics.record_job_error("download");
        app.metrics.record_cache_hit();
        app.metrics.observe_duration(2.5);

        let text = app.metrics.render(&app);
        assert!(text.contains("tg_media_bot_info{version=\""));
        assert!(text.contains("tg_media_bot_messages_total{chat_type=\"supergroup\"} 1"));
        assert!(text.contains("tg_media_bot_commands_total{command=\"status\"} 1"));
        assert!(text.contains("tg_media_bot_jobs_started_total{source=\"link\",quality=\"audio\"} 1"));
        assert!(
            text.contains("tg_media_bot_jobs_finished_total{source=\"link\",quality=\"audio\",result=\"success\"} 1")
        );
        assert!(text.contains("tg_media_bot_job_errors_total{reason=\"download\"} 1"));
        assert!(text.contains("tg_media_bot_cache_hits_total 1"));
        assert!(text.contains("tg_media_bot_job_duration_seconds_count 1"));
        assert!(text.contains("tg_media_bot_job_duration_seconds_bucket{le=\"5\"} 1"));
    }

    #[tokio::test]
    async fn http_endpoint_serves_metrics_and_health() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpStream;

        let app = Arc::new(test_app());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(serve_listener(app, listener));

        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream.write_all(b"GET /metrics HTTP/1.1\r\nHost: localhost\r\n\r\n").await.unwrap();
        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).await.unwrap();
        let response = String::from_utf8_lossy(&buf);
        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert!(response.contains("tg_media_bot_info"));

        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream.write_all(b"GET /healthz HTTP/1.1\r\nHost: localhost\r\n\r\n").await.unwrap();
        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).await.unwrap();
        let response = String::from_utf8_lossy(&buf);
        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert!(response.ends_with("ok\n"));
    }
}
