#![windows_subsystem = "windows"]

//! DEC <-> HEX Converter (Rust) — веб-интерфейс на http://localhost:5005
//! Порт Python-версии: только стандартная библиотека, без зависимостей.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::windows::process::CommandExt;
use std::process::{exit, Command};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const PORT: u16 = 5005;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const HISTORY_LIMIT: usize = 200;
const PAGE: &str = include_str!("index.html");

static LAST_HEARTBEAT: AtomicU64 = AtomicU64::new(0);

fn epoch_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn now_hms() -> String {
    let local = (epoch_secs() % 86400) as i64 + 3 * 3600; // UTC+3
    format!("{:02}:{:02}:{:02}", (local / 3600) % 24, (local / 60) % 60, local % 60)
}

// ---------- логика конвертации ----------

fn dec_to_hex(value: i128, uppercase: bool, prefix: bool) -> String {
    let sign = if value < 0 { "-" } else { "" };
    let digits = if uppercase {
        format!("{:X}", value.unsigned_abs())
    } else {
        format!("{:x}", value.unsigned_abs())
    };
    format!("{}{}{}", sign, if prefix { "0x" } else { "" }, digits)
}

fn hex_to_dec(text: &str) -> Result<i128, String> {
    let cleaned: String = text.chars().filter(|c| !c.is_whitespace() && *c != '_').collect();
    let cleaned = cleaned.replace('\u{2212}', "-");
    let (sign, rest) = if let Some(r) = cleaned.strip_prefix('-') {
        (-1i128, r.to_string())
    } else if let Some(r) = cleaned.strip_prefix('+') {
        (1i128, r.to_string())
    } else {
        (1i128, cleaned)
    };
    let rest = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")).unwrap_or(&rest).to_string();
    if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Введите корректное HEX-число, например: FF, 0xFF или -2A".into());
    }
    i128::from_str_radix(&rest, 16)
        .map(|v| v * sign)
        .map_err(|_| "Слишком большое число".into())
}

fn parse_dec(text: &str) -> Result<i128, String> {
    let cleaned: String = text.chars().filter(|c| !c.is_whitespace() && *c != '_').collect();
    let cleaned = cleaned.replace('\u{2212}', "-");
    if cleaned.is_empty()
        || !cleaned.chars().enumerate().all(|(i, c)| c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+')))
        || cleaned.len() == 1 && !cleaned.chars().next().unwrap().is_ascii_digit()
    {
        return Err("Введите корректное DEC-число, например: 255 или -42".into());
    }
    cleaned.parse::<i128>().map_err(|_| "Слишком большое число".into())
}

fn convert_one(text: &str, direction: &str, uppercase: bool, prefix: bool) -> Result<String, String> {
    if direction == "hex" {
        hex_to_dec(text).map(|v| v.to_string())
    } else {
        parse_dec(text).map(|v| dec_to_hex(v, uppercase, prefix))
    }
}

// ---------- мини-парсер JSON-тела (поля известны заранее) ----------

fn json_str(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\":\"", key);
    let start = body.find(&pat)? + pat.len();
    let rest = &body[start..];
    let mut out = String::new();
    let mut esc = false;
    for c in rest.chars() {
        if esc {
            out.push(match c { 'n' => '\n', 't' => '\t', 'r' => '\r', other => other });
            esc = false;
        } else if c == '\\' {
            esc = true;
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

fn json_bool(body: &str, key: &str, default: bool) -> bool {
    let pat = format!("\"{}\":", key);
    match body.find(&pat) {
        Some(i) => body[i + pat.len()..].trim_start().starts_with("true"),
        None => default,
    }
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "")
}

// ---------- HTTP ----------

type History = Arc<Mutex<Vec<String>>>;

fn send(stream: &mut std::net::TcpStream, body: &str, ctype: &str) {
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{}",
        ctype, body.len(), body
    );
    let _ = stream.write_all(resp.as_bytes());
}

fn send_json(stream: &mut std::net::TcpStream, body: &str) {
    send(stream, body, "application/json");
}

fn handle(mut stream: std::net::TcpStream, history: History) {
    let mut buf = vec![0u8; 1 << 20];
    let n = match stream.read(&mut buf) { Ok(n) if n > 0 => n, _ => return };
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let first = req.lines().next().unwrap_or("").to_string();
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").to_string();
    let body = req.split("\r\n\r\n").nth(1).unwrap_or("").trim_matches(char::from(0)).to_string();
    let route = path.split('?').next().unwrap_or("/");

    match (method.as_str(), route) {
        ("GET", "/") | ("GET", "/index.html") => {
            LAST_HEARTBEAT.store(epoch_secs(), Ordering::Relaxed);
            send(&mut stream, PAGE, "text/html");
        }
        ("GET", "/api/heartbeat") => {
            LAST_HEARTBEAT.store(epoch_secs(), Ordering::Relaxed);
            send_json(&mut stream, "{\"ok\":true}");
        }
        ("GET", "/favicon.ico") => {
            let _ = stream.write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n");
        }
        ("GET", "/api/history") => {
            let items = history.lock().unwrap();
            let list = items.iter().map(|i| format!("\"{}\"", json_escape(i))).collect::<Vec<_>>().join(",");
            send_json(&mut stream, &format!("{{\"items\":[{}]}}", list));
        }
        ("POST", "/api/history/clear") => {
            history.lock().unwrap().clear();
            send_json(&mut stream, "{\"ok\":true,\"items\":[]}");
        }
        ("POST", "/api/convert") => {
            let value = json_str(&body, "value").unwrap_or_default();
            if value.trim().is_empty() {
                send_json(&mut stream, "{\"ok\":false,\"error\":\"Введите число\"}");
                return;
            }
            let direction = json_str(&body, "direction").unwrap_or_else(|| "dec".into());
            let uppercase = json_bool(&body, "uppercase", true);
            let prefix = json_bool(&body, "prefix", false);
            match convert_one(value.trim(), &direction, uppercase, prefix) {
                Ok(result) => {
                    if json_bool(&body, "save", false) {
                        let mut h = history.lock().unwrap();
                        h.insert(0, format!("{}   {}  →  {}", now_hms(), value.trim(), result));
                        h.truncate(HISTORY_LIMIT);
                    }
                    send_json(&mut stream, &format!("{{\"ok\":true,\"result\":\"{}\"}}", json_escape(&result)));
                }
                Err(e) => send_json(&mut stream, &format!("{{\"ok\":false,\"error\":\"{}\"}}", json_escape(&e))),
            }
        }
        ("POST", "/api/batch") => {
            let text = json_str(&body, "text").unwrap_or_default();
            let direction = json_str(&body, "direction").unwrap_or_else(|| "dec".into());
            let uppercase = json_bool(&body, "uppercase", true);
            let prefix = json_bool(&body, "prefix", false);
            let mut out_lines: Vec<String> = Vec::new();
            let mut converted = 0usize;
            let mut errors = 0usize;
            let mut hist = history.lock().unwrap();
            for (number, line) in text.lines().enumerate() {
                let source = line.split('#').next().unwrap_or("").trim();
                if source.is_empty() {
                    continue;
                }
                match convert_one(source, &direction, uppercase, prefix) {
                    Ok(result) => {
                        converted += 1;
                        hist.insert(0, format!("{}   {}  →  {}", now_hms(), source, result));
                        out_lines.push(result);
                    }
                    Err(e) => {
                        errors += 1;
                        out_lines.push(format!("ОШИБКА [строка {}]: {}", number + 1, e));
                    }
                }
            }
            hist.truncate(HISTORY_LIMIT);
            let joined = json_escape(&out_lines.join("\n"));
            send_json(&mut stream, &format!(
                "{{\"ok\":true,\"text\":\"{}\",\"converted\":{},\"errors\":{}}}", joined, converted, errors));
        }
        ("POST", "/api/quit") => {
            send_json(&mut stream, "{\"ok\":true}");
            thread::spawn(|| {
                thread::sleep(std::time::Duration::from_millis(300));
                exit(0);
            });
        }
        _ => {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        }
    }
}

fn main() {
    let history: History = Arc::new(Mutex::new(Vec::new()));
    let listener = match TcpListener::bind(("127.0.0.1", PORT)) {
        Ok(l) => l,
        Err(_) => exit(1), // порт занят — вероятно, уже запущено
    };
    let _ = Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", &format!("http://localhost:{}", PORT)])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    LAST_HEARTBEAT.store(epoch_secs(), Ordering::Relaxed);
    thread::spawn(|| loop {
        thread::sleep(std::time::Duration::from_secs(3));
        if epoch_secs().saturating_sub(LAST_HEARTBEAT.load(Ordering::Relaxed)) > 15 {
            exit(0);
        }
    });
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            let history = Arc::clone(&history);
            thread::spawn(move || handle(s, history));
        }
    }
}
