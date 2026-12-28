//! Whether the internet really answers. What Windows says about it can be minutes old, and behind the sign-in
//! page of a public network it says yes.
use crate::Post;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reach {
    /// Not asked yet, or the network has just changed.
    #[default]
    Unknown,
    Good,
    Slow,
    No,
}
/// One round asks this often; without a good answer for `HOLDS` it no longer counts as there.
const EVERY: Duration = Duration::from_secs(4);
const HOLDS: Duration = Duration::from_secs(9);
const LONG: Duration = Duration::from_millis(1500);
const PATIENCE: Duration = Duration::from_millis(2500);

static AGAIN: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());
/// The network is another one: forget the answers so far and ask at once.
pub fn again() {
    *AGAIN.0.lock().unwrap() = true;
    AGAIN.1.notify_all();
}

/// The page Windows itself asks for, to the last letter: a sign-in page would answer something else.
fn answers(host: &str, path: &str, good: impl Fn(&str) -> bool) -> bool {
    let ask = || -> std::io::Result<String> {
        let to = (host, 80).to_socket_addrs()?.next().ok_or(std::io::ErrorKind::NotFound)?;
        let mut s = TcpStream::connect_timeout(&to, PATIENCE)?;
        s.set_read_timeout(Some(PATIENCE))?;
        s.write_all(format!("GET {path} HTTP/1.0\r\nHost: {host}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n").as_bytes())?;
        let mut out = vec![];
        s.take(4096).read_to_end(&mut out)?;
        Ok(String::from_utf8_lossy(&out).into_owned())
    };
    ask().is_ok_and(|a| good(&a))
}
fn status(answer: &str) -> &str {
    answer.split(' ').nth(1).unwrap_or("")
}
fn internet() -> bool {
    answers("www.msftconnecttest.com", "/connecttest.txt", |a| status(a) == "200" && a.ends_with("\r\n\r\nMicrosoft Connect Test"))
        || answers("connectivitycheck.gstatic.com", "/generate_204", |a| status(a) == "204")
}

/// What to say after a round: `good` is how long ago it last answered, `slow` how many slow answers in a row.
fn verdict(good: Option<Duration>, since: Duration, slow: u32) -> Reach {
    match good {
        // Once can happen to anybody.
        Some(t) if t < HOLDS => if slow >= 2 { Reach::Slow } else { Reach::Good },
        None if since < Duration::from_secs(5) => Reach::Unknown,
        _ => Reach::No,
    }
}

/// Tells only when it is different from before.
pub fn start(post: Post<Reach>) {
    crate::util::thread("internet", move || {
        let (mut start, mut last, mut slow, mut told) = (Instant::now(), None::<Instant>, 0, Reach::Unknown);
        loop {
            let t = Instant::now();
            if internet() {
                last = Some(Instant::now());
                slow = if t.elapsed() > LONG { slow + 1 } else { 0 };
            }
            let now = verdict(last.map(|l| l.elapsed()), start.elapsed(), slow);
            if now != told {
                told = now;
                post(now);
            }
            let (mut other, _) = AGAIN.1.wait_timeout_while(AGAIN.0.lock().unwrap(), EVERY, |a| !*a).unwrap();
            if std::mem::take(&mut *other) {
                (start, last, slow) = (Instant::now(), None, 0);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_slow_answer_is_not_a_slow_network() {
        let s = Duration::from_secs;
        assert_eq!(verdict(Some(s(1)), s(60), 1), Reach::Good);
        assert_eq!(verdict(Some(s(1)), s(60), 2), Reach::Slow);
        assert_eq!(verdict(Some(s(10)), s(60), 0), Reach::No);
        assert_eq!(verdict(None, s(2), 0), Reach::Unknown);
        assert_eq!(verdict(None, s(6), 0), Reach::No);
    }
    #[test]
    fn the_code_of_an_answer() {
        assert_eq!(status("HTTP/1.1 204 No Content\r\n\r\n"), "204");
        assert_eq!(status(""), "");
    }
}
