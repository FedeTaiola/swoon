//! The speed of the connection, measured against Cloudflare. Only zeros go out and come in: nothing about the user.
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Networking::WinHttp::*;

const HOST: PCWSTR = w!("speed.cloudflare.com");
/// How long each direction lasts, and what it may use at most.
const SPAN: Duration = Duration::from_secs(5);
const DOWN_LIMIT: u64 = 100 << 20;
const UP_LIMIT: u64 = 40 << 20;
const LINES: u64 = 4;
/// The first second goes to getting up to speed.
const WARM: f32 = 1.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Phase {
    #[default]
    Ping,
    Down,
    Up,
    Done,
    Failed,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reading {
    pub phase: Phase,
    /// Milliseconds; 0 while unknown.
    pub ping: u32,
    /// Mbit/s.
    pub down: f32,
    pub up: f32,
}

struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}
fn open(p: *mut c_void) -> Result<Handle> {
    if p.is_null() {
        Err(Error::from_thread())
    } else {
        Ok(Handle(p))
    }
}

/// A connection of its own: the lines of a measure must not share one.
struct Line {
    connect: Handle,
    _session: Handle,
}
impl Line {
    fn new() -> Result<Line> {
        unsafe {
            let session = open(WinHttpOpen(w!("Swoon"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
            WinHttpSetTimeouts(session.0, 4000, 4000, 4000, 4000)?;
            let connect = open(WinHttpConnect(session.0, HOST, INTERNET_DEFAULT_HTTPS_PORT, 0))?;
            Ok(Line { connect, _session: session })
        }
    }
    fn request(&self, verb: PCWSTR, path: &str) -> Result<Handle> {
        unsafe { open(WinHttpOpenRequest(self.connect.0, verb, &HSTRING::from(path), None, None, std::ptr::null(), WINHTTP_FLAG_SECURE)) }
    }
    /// Read the answer to the end, or until `more` has had enough.
    fn answer(r: &Handle, mut more: impl FnMut(u64) -> bool) -> Result<()> {
        unsafe {
            WinHttpReceiveResponse(r.0, std::ptr::null_mut())?;
            let (mut code, mut n) = (0u32, 4u32);
            WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut _ as _), &mut n, std::ptr::null_mut())?;
            if code != 200 {
                return Err(Error::from_hresult(windows::Win32::Foundation::E_FAIL));
            }
            let mut b = vec![0u8; 1 << 16];
            loop {
                let mut n = 0;
                WinHttpReadData(r.0, b.as_mut_ptr() as _, b.len() as u32, &mut n)?;
                if n == 0 || !more(n as u64) {
                    return Ok(());
                }
            }
        }
    }
}

fn mbps(bytes: u64, seconds: f32) -> f32 {
    bytes as f32 * 8.0 / 1e6 / seconds.max(0.05)
}
/// The rate so far, leaving the start out once there is enough after it.
fn rate(now: u64, seconds: f32, at_warm: Option<(u64, f32)>) -> f32 {
    match at_warm {
        Some((b, t)) if seconds - t > 0.5 => mbps(now - b, seconds - t),
        _ => mbps(now, seconds),
    }
}
fn median(mut v: Vec<u32>) -> u32 {
    v.sort_unstable();
    v.get(v.len() / 2).copied().unwrap_or(0)
}

fn ping(stop: &AtomicBool) -> Result<u32> {
    let line = Line::new()?;
    let mut all = vec![];
    // The first one also builds the connection, so it does not count.
    for i in 0..6 {
        if stop.load(Relaxed) {
            break;
        }
        let from = Instant::now();
        let r = line.request(w!("GET"), "/__down?bytes=0")?;
        unsafe { WinHttpSendRequest(r.0, None, None, 0, 0, 0)? };
        Line::answer(&r, |_| true)?;
        if i > 0 {
            all.push(from.elapsed().as_millis().max(1) as u32);
        }
    }
    Ok(median(all))
}

fn down_once(line: &Line, go: &dyn Fn() -> bool, sum: &AtomicU64) -> Result<()> {
    let r = line.request(w!("GET"), &format!("/__down?bytes={}", DOWN_LIMIT / LINES))?;
    unsafe { WinHttpSendRequest(r.0, None, None, 0, 0, 0)? };
    Line::answer(&r, |n| {
        sum.fetch_add(n, Relaxed);
        go()
    })
}
fn up_once(line: &Line, go: &dyn Fn() -> bool, sum: &AtomicU64) -> Result<()> {
    const PIECE: usize = 1 << 16;
    let total = (2 << 20) as u32;
    let piece = vec![0u8; PIECE];
    let r = line.request(w!("POST"), "/__up")?;
    unsafe {
        WinHttpSendRequest(r.0, None, None, 0, total, 0)?;
        for _ in 0..total as usize / PIECE {
            // Claimed before it is sent, so the lines together never pass the limit.
            if !go() || sum.fetch_add(PIECE as u64, Relaxed) + PIECE as u64 > UP_LIMIT {
                return Ok(());
            }
            let mut n = 0;
            WinHttpWriteData(r.0, Some(piece.as_ptr() as _), PIECE as u32, &mut n)?;
        }
    }
    Line::answer(&r, |_| true)
}

/// One direction: several lines at once until the time or the data is used up. `None`: nothing came through.
fn flow(stop: &AtomicBool, limit: u64, once: fn(&Line, &dyn Fn() -> bool, &AtomicU64) -> Result<()>, say: &mut dyn FnMut(f32)) -> Option<f32> {
    let (sum, over) = (AtomicU64::new(0), AtomicBool::new(false));
    let from = Instant::now();
    let go = || !stop.load(Relaxed) && !over.load(Relaxed) && from.elapsed() < SPAN && sum.load(Relaxed) < limit;
    std::thread::scope(|s| {
        let lines: Vec<_> = (0..LINES)
            .map(|_| {
                s.spawn(|| {
                    let Ok(line) = Line::new() else { return };
                    while go() && once(&line, &go, &sum).is_ok() {}
                })
            })
            .collect();
        let (mut warm, mut last) = (None, 0.0);
        while lines.iter().any(|l| !l.is_finished()) {
            std::thread::sleep(Duration::from_millis(100));
            let (n, t) = (sum.load(Relaxed).min(limit), from.elapsed().as_secs_f32());
            // Past its time it only waits for the lines to notice.
            if !go() {
                over.store(true, Relaxed);
                continue;
            }
            if warm.is_none() && t >= WARM {
                warm = Some((n, t));
            }
            last = rate(n, t, warm);
            say(last);
        }
        let n = sum.load(Relaxed).min(limit);
        // So fast that it was over before the first look.
        if last == 0.0 {
            last = mbps(n, from.elapsed().as_secs_f32());
        }
        (n > 0).then_some(last)
    })
}

/// Ping, download, upload. Says where it is as it goes; blocks for about ten seconds. `stop` ends it early and silently.
pub fn run(stop: &AtomicBool, mut say: impl FnMut(Reading)) {
    let mut now = Reading::default();
    say(now);
    let mut go = || -> Option<()> {
        now.ping = ping(stop).ok()?;
        now.phase = Phase::Down;
        say(now);
        now.down = flow(stop, DOWN_LIMIT, down_once, &mut |v| say(Reading { down: v, ..now }))?;
        if stop.load(Relaxed) {
            return Some(());
        }
        now.phase = Phase::Up;
        say(now);
        now.up = flow(stop, UP_LIMIT, up_once, &mut |v| say(Reading { up: v, ..now }))?;
        now.phase = Phase::Done;
        say(now);
        Some(())
    };
    if go().is_none() && !stop.load(Relaxed) {
        say(Reading { phase: Phase::Failed, ..now });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_from_bytes_and_time() {
        assert_eq!(mbps(1_000_000, 1.0), 8.0);
        assert_eq!(rate(3_000_000, 3.0, Some((2_000_000, 1.0))), 4.0, "the slow start is left out");
        assert_eq!(rate(1_000_000, 1.2, Some((900_000, 1.0))), mbps(1_000_000, 1.2), "too little after it");
        assert_eq!(median(vec![30, 10, 500, 20, 40]), 30);
        assert_eq!(median(vec![]), 0);
    }
    /// By hand: uses up to 140 MB of data.
    #[test]
    #[ignore]
    fn measures_the_real_connection() {
        let mut last = Reading::default();
        run(&AtomicBool::new(false), |r| last = r);
        println!("{last:?}");
        assert_eq!(last.phase, Phase::Done);
    }
}
