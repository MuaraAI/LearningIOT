// Rust — src/community.rs — immutable snapshots and atomic publishing quota.
use axum::{
    Json,
    body::to_bytes,
    extract::{ConnectInfo, Request},
    http::{
        StatusCode,
        header::{self, HeaderMap},
    },
    response::{IntoResponse, Response},
};
use hmac::{Hmac, Mac};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::Sha256;
use sqlx::postgres::PgPoolOptions;
use std::{
    collections::{HashMap, HashSet},
    env,
    net::{IpAddr, SocketAddr},
    sync::{LazyLock, OnceLock},
    time::Duration,
};

const PAGE: usize = 12;
const MAX: usize = 32 * 1024;
const BOARDS: &[&str] = &[
    "ESP32",
    "ESP32-S2",
    "ESP32-S3",
    "ESP32-C3",
    "ESP32-C6",
    "ESP32-H2",
    "Arduino Uno",
];
const KINDS: &[&str] = &[
    "led",
    "rgb-led",
    "buzzer",
    "servo",
    "oled",
    "relay",
    "resistor",
    "button",
    "switch",
    "pot",
    "hc-sr04",
    "dht22",
    "pir",
    "ldr",
    "breadboard",
];
static PART_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[a-zA-Z][a-zA-Z0-9_-]{0,39}\z").unwrap());
static PIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[a-zA-Z][a-zA-Z0-9_-]{0,39}:[a-zA-Z0-9_+.-]{1,32}\z").unwrap());
static AUTHOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[\p{L}\p{N}][\p{L}\p{N}_.-]{1,31}\z").unwrap());
static DB: OnceLock<sqlx::PgPool> = OnceLock::new();

#[derive(Serialize, Deserialize)]
struct Position {
    x: i32,
    y: i32,
    #[serde(default)]
    rotate: i32,
}
impl Position {
    fn valid(&self) -> bool {
        (-20000..=20000).contains(&self.x)
            && (-20000..=20000).contains(&self.y)
            && matches!(self.rotate, 0 | 90 | 180 | 270)
    }
}
#[derive(Serialize, Deserialize)]
struct Part {
    id: String,
    kind: String,
    label: String,
    color: String,
    #[serde(flatten)]
    pos: Position,
}
#[derive(Serialize, Deserialize)]
struct Wire {
    from_pin: String,
    to_pin: String,
    color: String,
}
#[derive(Serialize, Deserialize)]
struct Snapshot {
    code: String,
    parts: Vec<Part>,
    wires: Vec<Wire>,
    #[serde(
        rename = "boardPos",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "position"
    )]
    board_pos: Option<Position>,
}
fn position<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Position>, D::Error> {
    Position::deserialize(d).map(Some)
}
#[derive(Deserialize)]
struct Project {
    title: String,
    author: String,
    notes: String,
    board: String,
    #[serde(flatten)]
    snapshot: Snapshot,
}
fn validate(mut p: Project) -> Option<Project> {
    let text = |s: &str, max| {
        s.encode_utf16().count() <= max
            && !s
                .chars()
                .any(|c| matches!(c,'\0'..='\u{8}'|'\u{b}'|'\u{c}'|'\u{e}'..='\u{1f}'|'\u{7f}'))
    };
    let mut ids = HashSet::new();
    let s = &p.snapshot;
    if !text(&p.title, 80)
        || p.title.trim().is_empty()
        || !text(&p.author, 32)
        || !AUTHOR.is_match(p.author.trim())
        || !text(&p.notes, 200)
        || !text(&s.code, 16000)
        || !BOARDS.contains(&p.board.as_str())
        || s.parts.len() > 100
        || s.wires.len() > 200
        || s.board_pos.as_ref().is_some_and(|p| !p.valid())
    {
        return None;
    }
    if !s.parts.iter().all(|p| {
        PART_ID.is_match(&p.id)
            && ids.insert(&p.id)
            && KINDS.contains(&p.kind.as_str())
            && matches!(
                p.color.as_str(),
                "standard" | "red" | "amber" | "green" | "blue" | "white" | "yellow"
            )
            && text(&p.label, 80)
            && p.pos.valid()
    }) {
        return None;
    }
    if !s.wires.iter().all(|w| {
        PIN.is_match(&w.from_pin)
            && PIN.is_match(&w.to_pin)
            && matches!(w.color.as_str(), "signal" | "ground" | "power" | "input")
    }) {
        return None;
    }
    p.title = p.title.trim().into();
    p.author = p.author.trim().into();
    p.notes = p.notes.trim().into();
    Some(p)
}
fn id(value: &str) -> Option<i32> {
    (!value.starts_with('0') && value.bytes().all(|b| b.is_ascii_digit()))
        .then(|| value.parse::<i32>().ok())
        .flatten()
}
fn reply(status: StatusCode, value: Value, cache: &'static str) -> Response {
    (status, [(header::CACHE_CONTROL, cache)], Json(value)).into_response()
}
fn error(status: StatusCode, reason: &str) -> Response {
    reply(status, json!({"error":reason}), "no-store")
}
fn db_error(e: sqlx::Error) -> Response {
    tracing::warn!(code = ?e.as_database_error().and_then(|e| e.code()), "community database request failed");
    error(StatusCode::SERVICE_UNAVAILABLE, "unavailable")
}
fn db(url: &str) -> Result<&sqlx::PgPool, sqlx::Error> {
    if let Some(db) = DB.get() {
        return Ok(db);
    }
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .acquire_timeout(Duration::from_secs(5))
        .connect_lazy(url)?;
    Ok(DB.get_or_init(|| pool))
}

pub async fn read(req: Request) -> Response {
    let Ok(url) = env::var("DATABASE_URL") else {
        return error(StatusCode::SERVICE_UNAVAILABLE, "unavailable");
    };
    let Ok(q) = serde_urlencoded::from_str::<HashMap<String, String>>(
        req.uri().query().unwrap_or_default(),
    ) else {
        return error(StatusCode::BAD_REQUEST, "invalid");
    };
    let pool = match db(&url) {
        Ok(pool) => pool,
        Err(e) => return db_error(e),
    };
    if let Some(project) = q.get("id") {
        let Some(id) = id(project) else {
            return error(StatusCode::BAD_REQUEST, "invalid");
        };
        return match sqlx::query_scalar::<_,Value>("SELECT jsonb_build_object('id',id,'title',title,'author',author,'board',board,'notes',notes) || snapshot FROM learningiot_projects WHERE id=$1").bind(id).fetch_optional(pool).await {
            Ok(Some(project))=>reply(StatusCode::OK,project,"public, s-maxage=3600"),
            Ok(None)=>error(StatusCode::NOT_FOUND,"missing"), Err(e)=>db_error(e),
        };
    }
    let before = match q.get("cursor").map(|s| id(s)) {
        None => i32::MAX,
        Some(Some(id)) => id,
        Some(None) => return error(StatusCode::BAD_REQUEST, "invalid"),
    };
    let board = q.get("board").map(String::as_str);
    if board.is_some_and(|b| !BOARDS.contains(&b)) {
        return error(StatusCode::BAD_REQUEST, "invalid");
    }
    match sqlx::query_as::<_,(i32,Value)>("SELECT id, to_jsonb(summary) FROM (SELECT id, title, author, board, notes, part_count, wire_count FROM learningiot_projects WHERE id < $1 AND ($2::text IS NULL OR board = $2) ORDER BY id DESC LIMIT $3) AS summary ORDER BY id DESC").bind(before).bind(board).bind((PAGE+1) as i64).fetch_all(pool).await {
        Ok(rows)=>{
            let next=(rows.len()>PAGE).then(||rows[PAGE-1].0);
            let projects:Vec<_>=rows.into_iter().take(PAGE).map(|(_,v)|v).collect();
            reply(StatusCode::OK,json!({"projects":projects,"next":next}),"public, s-maxage=30, stale-while-revalidate=60")
        }
        Err(e)=>db_error(e),
    }
}

fn header_str<'a>(headers: &'a HeaderMap, key: &str) -> Option<&'a str> {
    headers.get(key).and_then(|h| h.to_str().ok())
}
fn check_origin(headers: &HeaderMap, uri: &axum::http::Uri, on_vercel: bool) -> bool {
    let Some(origin) = headers.get(header::ORIGIN) else {
        return true;
    };
    let Some(host) = header_str(headers, "host").or_else(|| uri.authority().map(|a| a.as_str()))
    else {
        return false;
    };
    origin == format!("https://{host}").as_str()
        || (!on_vercel && origin == format!("http://{host}").as_str())
}
pub async fn publish(req: Request) -> Response {
    let Ok(url) = env::var("DATABASE_URL") else {
        return error(StatusCode::SERVICE_UNAVAILABLE, "unavailable");
    };
    let on_vercel = env::var("VERCEL").as_deref() == Ok("1");
    if !header_str(req.headers(), "content-type").is_some_and(|s| {
        s.split(';')
            .next()
            .unwrap_or_default()
            .eq_ignore_ascii_case("application/json")
    }) {
        return error(StatusCode::UNSUPPORTED_MEDIA_TYPE, "invalid");
    }
    if !check_origin(req.headers(), req.uri(), on_vercel) {
        return error(StatusCode::FORBIDDEN, "invalid");
    }
    let ip = if on_vercel {
        header_str(req.headers(), "x-vercel-forwarded-for")
            .and_then(|list| list.split(',').next()?.trim().parse::<IpAddr>().ok())
    } else {
        req.extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|addr| addr.0.ip())
    };
    let Ok(body) = to_bytes(req.into_body(), MAX).await else {
        return error(StatusCode::PAYLOAD_TOO_LARGE, "size");
    };
    let Some(project) = serde_json::from_slice(&body).ok().and_then(validate) else {
        return error(StatusCode::BAD_REQUEST, "invalid");
    };
    let Some(ip) = ip else {
        return error(StatusCode::SERVICE_UNAVAILABLE, "unavailable");
    };
    match insert(&url, &project, ip).await {
        Ok(Some(created)) => reply(StatusCode::CREATED, created, "no-store"),
        Ok(None) => error(StatusCode::TOO_MANY_REQUESTS, "limit"),
        Err(e) => db_error(e),
    }
}
async fn insert(url: &str, project: &Project, ip: IpAddr) -> Result<Option<Value>, sqlx::Error> {
    let pool = db(url)?;
    let day = sqlx::query_scalar::<_, String>("SELECT (now() AT TIME ZONE 'UTC')::date::text")
        .fetch_one(pool)
        .await?;
    let mut mac =
        Hmac::<Sha256>::new_from_slice(url.as_bytes()).expect("HMAC accepts any key length");
    mac.update(format!("community:{day}:{ip}").as_bytes());
    let peer = format!("{:x}", mac.finalize().into_bytes());
    let p = project;
    sqlx::query_scalar::<_, Value>(include_str!("../database/queries/publish_community.sql"))
        .bind(day)
        .bind(peer)
        .bind(&p.title)
        .bind(&p.author)
        .bind(&p.board)
        .bind(&p.notes)
        .bind(p.snapshot.parts.len() as i16)
        .bind(p.snapshot.wires.len() as i16)
        .bind(sqlx::types::Json(&p.snapshot))
        .fetch_optional(pool)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_and_sanitize() {
        let mut project = json!({"title":" LED ","author":"Kiw","notes":" Catatan ","code":"delay(10);","board":"ESP32","parts":[{"id":"led1","kind":"led","label":"LED","color":"red","x":0,"y":0,"extra":1}],"wires":[],"boardPos":{"x":1,"y":2}});
        let p = validate(serde_json::from_value(project.clone()).unwrap()).unwrap();
        assert_eq!(p.title, "LED");
        let snapshot = serde_json::to_value(p.snapshot).unwrap();
        assert_eq!(snapshot["boardPos"]["rotate"], 0);
        assert!(snapshot["parts"][0].get("extra").is_none());
        project["boardPos"] = Value::Null;
        assert!(serde_json::from_value::<Project>(project).is_err());
        assert_eq!(id("2147483647"), Some(i32::MAX));
        for s in ["0", "01", "+1", "2147483648", "-1", ""] {
            assert_eq!(id(s), None);
        }
    }
}
