//! `docslite studio` — a tiny local web UI (Mongo-Compass-lite) over the DB.
//! std-only HTTP server, one embedded HTML page, JSON API underneath.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use docslite::{Db, FindOpts};
use serde_json::{Value, json};

const PAGE: &str = include_str!("studio.html");
const MAX_BODY: usize = 1 << 20;

pub fn run(db: Db, port: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!("docslite studio listening on http://127.0.0.1:{port} (ctrl-c to stop)");
    let db = Arc::new(Mutex::new(db));
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let db = Arc::clone(&db);
        std::thread::spawn(move || {
            let _ = handle(stream, db);
        });
    }
    Ok(())
}

fn handle(mut stream: TcpStream, db: Arc<Mutex<Db>>) -> std::io::Result<()> {
    let Some((method, target, body)) = read_request(&mut stream)? else {
        return Ok(());
    };
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    let params = parse_query(query);
    let mut db = db.lock().unwrap();

    let (status, ctype, text) = route(&method, path, &params, &body, &mut db);
    let head = format!(
        "HTTP/1.1 {status}\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        text.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(text.as_bytes())
}

fn route(
    method: &str,
    path: &str,
    params: &BTreeMap<String, String>,
    body: &str,
    db: &mut Db,
) -> (&'static str, &'static str, String) {
    let json_out = |v: Value| ("200 OK", "application/json", v.to_string());
    match (method, path) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", PAGE.to_owned()),
        ("GET", "/api/collections") => json_out(Value::Array(
            db.collections().iter().map(|c| json!(c)).collect(),
        )),
        _ if path.starts_with("/api/colls/") => {
            let rest = pct(&path["/api/colls/".len()..]);
            let Some((name, action)) = rest.split_once('/') else {
                return err("bad path");
            };
            match (method, action) {
                ("GET", "docs") => docs(db, name, params),
                ("POST", "docs") => insert(db, name, body),
                ("POST", "remove") => remove(db, name, body),
                _ => err("not found"),
            }
        }
        _ => err("not found"),
    }
}

fn err(msg: &str) -> (&'static str, &'static str, String) {
    (
        "400 Bad Request",
        "application/json",
        json!({"error": msg}).to_string(),
    )
}

fn docs(
    db: &Db,
    name: &str,
    params: &BTreeMap<String, String>,
) -> (&'static str, &'static str, String) {
    let filter = params.get("filter").map(|s| s.as_str()).unwrap_or("{}");
    let filter = match serde_json::from_str::<Value>(filter) {
        Ok(v) => v,
        Err(e) => return err(&format!("bad filter: {e}")),
    };
    let opts = FindOpts {
        sort: match params.get("sort").map(String::as_str) {
            Some(s) => match serde_json::from_str::<Value>(s) {
                Ok(v) => v
                    .as_object()
                    .map(|o| {
                        o.iter()
                            .map(|(k, d)| (k.clone(), d.as_i64().map(|n| n >= 0).unwrap_or(true)))
                            .collect()
                    })
                    .unwrap_or_default(),
                Err(_) => vec![],
            },
            None => vec![],
        },
        skip: params.get("skip").and_then(|s| s.parse().ok()).unwrap_or(0),
        limit: params
            .get("limit")
            .and_then(|s| s.parse().ok())
            .or(Some(200)),
        projection: None,
    };
    let docs = db.find_opts(name, &filter, &opts);
    let out = json!({ "docs": docs, "count": db.count(name, &filter) });
    ("200 OK", "application/json", out.to_string())
}

fn insert(db: &mut Db, name: &str, body: &str) -> (&'static str, &'static str, String) {
    match serde_json::from_str::<Value>(body) {
        Ok(doc) => match db.insert(name, doc) {
            Ok(id) => ("200 OK", "application/json", json!({"_id": id}).to_string()),
            Err(e) => err(&e.to_string()),
        },
        Err(e) => err(&format!("bad doc: {e}")),
    }
}

fn remove(db: &mut Db, name: &str, body: &str) -> (&'static str, &'static str, String) {
    match serde_json::from_str::<Value>(body) {
        Ok(v) => {
            let filter = v
                .get("filter")
                .cloned()
                .or_else(|| v.get("_id").map(|id| json!({"_id": id})));
            match filter {
                Some(f) => match db.remove(name, &f) {
                    Ok(n) => (
                        "200 OK",
                        "application/json",
                        json!({"removed": n}).to_string(),
                    ),
                    Err(e) => err(&e.to_string()),
                },
                None => err("need {_id} or {filter}"),
            }
        }
        Err(e) => err(&format!("bad body: {e}")),
    }
}

/// Read one HTTP request; returns (method, target, body) or None on EOF.
fn read_request(stream: &mut TcpStream) -> std::io::Result<Option<(String, String, String)>> {
    let mut buf = Vec::with_capacity(8192);
    let mut tmp = [0u8; 8192];
    let head_end = loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
        let n = stream.read(&mut tmp)?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&tmp[..n]);
        if buf.len() > MAX_BODY {
            return Ok(None);
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).into_owned();
    let mut lines = head.lines();
    let mut parts = lines.next().unwrap_or("").split_whitespace();
    let (method, target) = (
        parts.next().unwrap_or("").to_owned(),
        parts.next().unwrap_or("/").to_owned(),
    );
    let len: usize = lines
        .filter_map(|l| l.split_once(':'))
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.trim().parse().ok())
        .unwrap_or(0)
        .min(MAX_BODY);
    while buf.len() < head_end + len {
        let n = stream.read(&mut tmp)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
    }
    let body = String::from_utf8_lossy(&buf[head_end..buf.len().min(head_end + len)]).into_owned();
    Ok(Some((method, target, body)))
}

fn parse_query(q: &str) -> BTreeMap<String, String> {
    q.split('&')
        .filter_map(|kv| kv.split_once('='))
        .map(|(k, v)| (pct(k), pct(v)))
        .collect()
}

fn pct(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                out.push(u8::from_str_radix(hex, 16).unwrap_or(b'%'));
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
