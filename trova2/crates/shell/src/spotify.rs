//! What comes next and what was played: Windows does not tell, Spotify does. Read only, with the
//! official access (OAuth with PKCE). The permission is the one Trova already has: it stays
//! encrypted for this Windows user, in the same file.
use crate::jobs::{Link, Msg};
use serde_json::Value;
use smooth_platform::image::{self, Pixels};
use smooth_platform::{secret, util, web};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Piece {
    pub title: String,
    pub artist: String,
    pub cover: Option<Arc<Pixels>>,
}
#[derive(Default)]
pub struct Songs {
    pub queue: Vec<Piece>,
    pub played: Vec<Piece>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Linked {
    /// The number of the app is there.
    pub ready: bool,
    pub linked: bool,
}

const PORT: u16 = 8766;
const TOKEN: &str = "https://accounts.spotify.com/api/token";

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(r"Programs\Trova")
}
fn permission() -> PathBuf {
    home().join("spotify.dat")
}
fn number() -> Option<String> {
    std::fs::read_to_string(home().join("spotify-app.txt")).ok().map(|s| s.trim().trim_start_matches('\u{feff}').to_string()).filter(|s| !s.is_empty())
}
pub fn state() -> Linked {
    let ready = number().is_some();
    Linked { ready, linked: ready && permission().exists() }
}
pub fn plays(app: &str) -> bool {
    app.to_lowercase().contains("spotify")
}

/// For an hour; how long still, in seconds of this computer.
static ACCESS: Mutex<Option<(String, Instant)>> = Mutex::new(None);

fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..=c.len() {
            out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}
fn read_permission() -> Option<String> {
    String::from_utf8(secret::open(&std::fs::read(permission()).ok()?)?).ok()
}

/// Trade a code or the permission for an access. `Err(true)`: Spotify has taken the permission back.
fn token(ask: &str) -> Result<String, bool> {
    let body = format!("{ask}&client_id={}", number().ok_or(false)?);
    let (code, b) = web::send(TOKEN, 1 << 20, Some(&body), "Content-Type: application/x-www-form-urlencoded", |_| {}).map_err(|_| false)?;
    if code != 200 {
        return Err(code == 400);
    }
    let v: Value = serde_json::from_slice(&b).map_err(|_| false)?;
    let access = v["access_token"].as_str().ok_or(false)?.to_string();
    // It may come with a new permission, and then only that one is good.
    if let Some(p) = v["refresh_token"].as_str().filter(|p| !p.is_empty()) {
        let sealed = secret::seal(p.as_bytes()).ok_or(false)?;
        std::fs::write(permission(), sealed).map_err(|_| false)?;
    }
    let secs = v["expires_in"].as_u64().unwrap_or(3600).saturating_sub(60);
    *ACCESS.lock().unwrap() = Some((access.clone(), Instant::now() + Duration::from_secs(secs)));
    Ok(access)
}
fn access() -> Option<String> {
    if let Some((a, until)) = ACCESS.lock().unwrap().clone() {
        if until > Instant::now() {
            return Some(a);
        }
    }
    let had = read_permission()?;
    let ask = |p: &str| token(&format!("grant_type=refresh_token&refresh_token={}", enc(p)));
    match ask(&had) {
        Ok(a) => Some(a),
        Err(true) => {
            // The other Trova may have renewed it in the meantime.
            if let Some(now) = read_permission().filter(|p| *p != had) {
                return ask(&now).ok();
            }
            let _ = std::fs::remove_file(permission());
            None
        }
        Err(false) => None,
    }
}

fn get(what: &str) -> Option<Value> {
    let head = format!("Authorization: Bearer {}", access()?);
    let (code, b) = web::send(&format!("https://api.spotify.com/v1/me/player/{what}"), 8 << 20, None, &head, |_| {}).ok()?;
    if code == 401 {
        *ACCESS.lock().unwrap() = None;
    }
    // 204: nothing is playing.
    (code == 200).then(|| serde_json::from_slice(&b).ok()).flatten()
}

/// Songs and episodes: title, artists, address of a small cover.
fn read(v: &Value, list: &str) -> Vec<(String, String, String)> {
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    v[list]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| if t["track"].is_object() { &t["track"] } else { t })
        .filter(|t| t["name"].is_string())
        .map(|t| {
            let album = [&t["album"], &t["show"]].into_iter().find(|a| a.is_object()).unwrap_or(t);
            let artist = match t["artists"].as_array() {
                Some(a) => a.iter().map(|a| text(&a["name"])).collect::<Vec<_>>().join(", "),
                None => text(&album["name"]),
            };
            let wide = |i: &&Value| i["width"].as_u64().unwrap_or(0);
            let mut pics: Vec<&Value> = album["images"].as_array().into_iter().flatten().collect();
            pics.sort_by_key(wide);
            let pic = pics.iter().find(|i| wide(i) >= 200).or(pics.last()).map_or(String::new(), |i| text(&i["url"]));
            (text(&t["name"]), artist, pic)
        })
        .collect()
}

static COVERS: Mutex<Vec<(String, Arc<Pixels>)>> = Mutex::new(vec![]);
fn cover(url: &str) -> Option<Arc<Pixels>> {
    if let Some(c) = COVERS.lock().unwrap().iter().find(|c| c.0 == url) {
        return Some(c.1.clone());
    }
    let p = Arc::new(image::decode(&web::fetch(url, 4 << 20, |_| {}).ok()?, 200).ok()?);
    let mut all = COVERS.lock().unwrap();
    if all.len() >= 40 {
        all.remove(0);
    }
    all.push((url.into(), p.clone()));
    Some(p)
}

static BUSY: AtomicBool = AtomicBool::new(false);
static AGAIN: AtomicBool = AtomicBool::new(false);
/// Ask what comes next. One at a time; a song that begins meanwhile is asked for afterwards.
pub fn refresh(link: &Link) {
    if !state().linked {
        return;
    }
    AGAIN.store(true, SeqCst);
    if BUSY.swap(true, SeqCst) {
        return;
    }
    let link = link.clone();
    util::thread("spotify", move || {
        while AGAIN.swap(false, SeqCst) {
            let list = |what: &str, name: &str, n: usize| {
                let mut v = get(what).map(|v| read(&v, name)).unwrap_or_default();
                let mut seen = std::collections::HashSet::new();
                v.retain(|t| seen.insert((t.0.clone(), t.1.clone())));
                v.truncate(n);
                v.into_iter().map(|(title, artist, url)| Piece { cover: cover(&url), title, artist }).collect::<Vec<_>>()
            };
            let songs = Songs { queue: list("queue", "queue", 8), played: list("recently-played?limit=20", "items", 12) };
            link.send(Msg::Songs(songs));
        }
        BUSY.store(false, SeqCst);
    });
}

/// `GET /?code=…&state=… HTTP/1.1`: the code, if the state is ours.
fn code(line: &str, state: &str) -> Option<String> {
    let q = line.strip_prefix("GET /?")?.split(' ').next()?;
    let get = |k: &str| q.split('&').find_map(|p| p.strip_prefix(k)?.strip_prefix('='));
    (get("state")? == state).then(|| get("code")).flatten().map(String::from)
}

/// Opens Spotify's page in the browser and waits for the user's yes, for three minutes at most.
pub fn connect(link: &Link) {
    let link = link.clone();
    util::thread("spotify", move || {
        let done = ask();
        link.send(Msg::Spotify(done));
        if done {
            refresh(&link);
        }
    });
}
fn ask() -> bool {
    let (Some(number), Some(proof), Some(state)) = (number(), secret::random(48), secret::random(24)) else { return false };
    let (proof, state) = (base64(&proof), base64(&state));
    let hash = util::sha256(proof.as_bytes());
    let hash: Vec<u8> = (0..hash.len() / 2).filter_map(|i| u8::from_str_radix(&hash[2 * i..2 * i + 2], 16).ok()).collect();
    let back = format!("http://127.0.0.1:{PORT}/");
    let Ok(ear) = TcpListener::bind(("127.0.0.1", PORT)) else { return false };
    if ear.set_nonblocking(true).is_err() {
        return false;
    }
    util::open(&format!(
        "https://accounts.spotify.com/authorize?response_type=code&client_id={number}&scope={}&redirect_uri={}&state={state}&code_challenge_method=S256&code_challenge={}",
        enc("user-read-playback-state user-read-recently-played"),
        enc(&back),
        base64(&hash)
    ));
    let until = Instant::now() + Duration::from_secs(180);
    while Instant::now() < until {
        let Ok((mut s, _)) = ear.accept() else {
            std::thread::sleep(Duration::from_millis(150));
            continue;
        };
        let _ = s.set_nonblocking(false);
        let _ = s.set_read_timeout(Some(Duration::from_secs(3)));
        let mut line = String::new();
        if BufReader::new(&s).read_line(&mut line).is_err() {
            continue;
        }
        let code = code(&line, &state);
        let text = if code.is_some() { "Spotify &egrave; collegato a Swoon. Puoi chiudere questa pagina." } else { "Collegamento non riuscito." };
        let page = format!("<!doctype html><meta charset=utf-8><title>Swoon</title><body style='font:20px Segoe UI;text-align:center;margin-top:20vh'>{text}");
        let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}", page.len());
        // The code goes back the way it came: still encoded.
        if let Some(c) = code {
            return token(&format!("grant_type=authorization_code&code={c}&redirect_uri={}&code_verifier={proof}", enc(&back))).is_ok();
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_our_own_question_gets_a_code() {
        assert_eq!(code("GET /?code=ab%2Fc&state=xyz HTTP/1.1", "xyz").as_deref(), Some("ab%2Fc"));
        assert_eq!(code("GET /?code=abc&state=other HTTP/1.1", "xyz"), None);
        assert_eq!(code("GET /favicon.ico HTTP/1.1", "xyz"), None);
    }
    #[test]
    fn songs_and_episodes_are_read() {
        let v = serde_json::json!({ "items": [
            { "track": { "name": "A", "artists": [{ "name": "X" }, { "name": "Y" }], "album": { "images": [{ "url": "big", "width": 640 }, { "url": "mid", "width": 300 }, { "url": "small", "width": 64 }] } } },
            { "name": "E", "show": { "name": "S", "images": [] } }, null ] });
        assert_eq!(read(&v, "items"), [("A".into(), "X, Y".into(), "mid".into()), ("E".into(), "S".into(), String::new())]);
    }
    #[test]
    fn base64_for_addresses() {
        assert_eq!(base64(&[0xfb, 0xff, 0xfe]), "-__-");
        assert_eq!(base64(b"ab"), "YWI");
    }
}
