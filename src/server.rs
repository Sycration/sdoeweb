//! HTTP server: the application page, static files and the help pages.

use crate::Args;
use crate::app::{self, Outcome};
use crate::ctx::{Form, Upload};
use axum::{
    Router,
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path, Query, Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::Response,
    routing::get,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tower_http::compression::CompressionLayer;

struct Shared {
    sem: Semaphore,
    timeout: Duration,
    queue_timeout: Duration,
    max_history: usize,
}

type App = Arc<Shared>;

pub async fn run(args: Args, cpus: usize) -> Result<(), String> {
    let slots = args.max_concurrent.unwrap_or(cpus).max(1);
    let shared = Arc::new(Shared {
        sem: Semaphore::new(slots),
        timeout: Duration::from_secs(args.timeout.max(1)),
        queue_timeout: Duration::from_secs(args.queue_timeout.max(1)),
        max_history: args.max_history_kib.max(64) * 1024,
    });
    let access_log = !args.no_access_log;
    let mut router = Router::new()
        .route("/", get(index).post(submit))
        .route("/style.css", get(style))
        .route("/favicon.svg", get(favicon))
        .route("/healthz", get(|| async { "ok\n" }))
        .route("/help", get(help_index))
        .route("/help/{page}", get(help_page))
        .fallback(not_found)
        .layer(DefaultBodyLimit::max(args.max_request_mib.max(1) * 1024 * 1024))
        .layer(CompressionLayer::new())
        .with_state(shared);
    if access_log {
        router = router.layer(middleware::from_fn(access));
    }
    let addr = std::net::SocketAddr::new(args.bind, args.port);
    let listener = tokio::net::TcpListener::bind(addr).await.map_err(|e| format!("cannot listen on {addr}: {e}"))?;
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        %addr,
        calculation_slots = slots,
        timeout_s = args.timeout,
        "listening on http://{addr}/"
    );
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown())
        .await
        .map_err(|e| format!("server error: {e}"))?;
    tracing::info!("stopped");
    Ok(())
}

async fn shutdown() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
    tracing::info!("shutting down");
}

/// Logs one line per request.
async fn access(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let started = Instant::now();
    let res = next.run(req).await;
    let status = res.status().as_u16();
    let ms = started.elapsed().as_millis() as u64;
    if status >= 500 {
        tracing::error!(%method, path, status, ms, "request");
    } else if status >= 400 {
        tracing::warn!(%method, path, status, ms, "request");
    } else {
        tracing::info!(%method, path, status, ms, "request");
    }
    res
}

fn html(body: String) -> Response {
    let mut r = Response::new(Body::from(body));
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    r
}

fn message(status: StatusCode, text: &str) -> Response {
    let body = format!(
        "<!doctype html><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>sdoe</title><link rel=\"stylesheet\" href=\"/style.css\"><main class=\"plain\"><h1>{}</h1><p>{}</p><p><a href=\"/\">Back to sdoe</a></p></main>",
        status.as_u16(),
        crate::ui::esc(text)
    );
    let mut r = html(body);
    *r.status_mut() = status;
    r
}

async fn not_found() -> Response {
    message(StatusCode::NOT_FOUND, "There is no such page.")
}

async fn style() -> Response {
    let mut r = Response::new(Body::from(crate::ui::CSS));
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/css; charset=utf-8"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=3600"));
    r
}

async fn favicon() -> Response {
    let mut r = Response::new(Body::from(include_str!("../static/favicon.svg")));
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/svg+xml"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400"));
    r
}

async fn help_index(Query(q): Query<HashMap<String, String>>) -> Response {
    help(String::new(), q)
}

async fn help_page(Path(page): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    help(page, q)
}

fn help(page: String, q: HashMap<String, String>) -> Response {
    match crate::docs::render(&page, q.get("q").map(String::as_str).unwrap_or("")) {
        Some(body) => html(body),
        None => message(StatusCode::NOT_FOUND, "There is no such help page."),
    }
}

async fn index(State(app): State<App>) -> Response {
    run_request(app, Form::default()).await
}

async fn submit(State(app): State<App>, mut mp: Multipart) -> Response {
    let mut form = Form::default();
    loop {
        match mp.next_field().await {
            Ok(Some(field)) => {
                let name = field.name().unwrap_or("").to_string();
                let file_name = field.file_name().map(String::from);
                match field.bytes().await {
                    Ok(bytes) => match file_name {
                        Some(f) => {
                            if !bytes.is_empty() {
                                let text = String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_string();
                                form.files.insert(name, Upload { name: f, text });
                            }
                        }
                        None => form.fields.push((name, String::from_utf8_lossy(&bytes).replace("\r\n", "\n"))),
                    },
                    Err(e) => return message(StatusCode::BAD_REQUEST, &format!("The form could not be read: {e}")),
                }
            }
            Ok(None) => break,
            Err(e) => return message(StatusCode::BAD_REQUEST, &format!("The form could not be read: {e}")),
        }
    }
    run_request(app, form).await
}

/// Runs the request on a blocking thread, within the calculation slots and the time limit.
async fn run_request(app: App, form: Form) -> Response {
    let action = form.get("do").unwrap_or("").to_string();
    let permit = match tokio::time::timeout(app.queue_timeout, app.sem.acquire()).await {
        Ok(Ok(p)) => p,
        _ => {
            tracing::warn!(action, "no free calculation slot");
            return message(StatusCode::SERVICE_UNAVAILABLE, "The server is busy. Try again in a moment.");
        }
    };
    let max_history = app.max_history;
    let started = Instant::now();
    let job = tokio::task::spawn_blocking(move || app::process(form, max_history));
    let res = tokio::time::timeout(app.timeout, job).await;
    drop(permit);
    let ms = started.elapsed().as_millis() as u64;
    match res {
        Ok(Ok(outcome)) => {
            tracing::debug!(action, ms, "processed");
            match outcome {
                Outcome::Page(body) => html(body),
                Outcome::File(f) => {
                    tracing::info!(file = f.name, bytes = f.data.len(), "download");
                    let mut r = Response::new(Body::from(f.data));
                    let h = r.headers_mut();
                    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(f.mime));
                    let ascii: String = f.name.chars().map(|c| if c.is_ascii_alphanumeric() || "._-".contains(c) { c } else { '_' }).collect();
                    let encoded: String = f.name.bytes().map(|b| if b.is_ascii_alphanumeric() || b"._-".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
                    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{encoded}")) {
                        h.insert(header::CONTENT_DISPOSITION, v);
                    }
                    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                    r
                }
            }
        }
        Ok(Err(e)) => {
            tracing::error!(action, "request failed: {e}");
            message(StatusCode::INTERNAL_SERVER_ERROR, "The request failed inside the server.")
        }
        Err(_) => {
            tracing::error!(action, ms, "request timed out");
            message(StatusCode::GATEWAY_TIMEOUT, "The calculation took too long. Try fewer runs or starts.")
        }
    }
}
