//! Fetching documents, and new versions of the program.
use std::ffi::c_void;
use windows::core::*;
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Networking::WinHttp::*;

struct Handle(*mut c_void);
impl Handle {
    fn new(p: *mut c_void) -> Result<Handle> {
        if p.is_null() {
            Err(Error::from_thread())
        } else {
            Ok(Handle(p))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

const LIMIT: usize = 8 << 20;

pub fn get(url: &str) -> Result<String> {
    fetch(url, LIMIT, |_| {}).map(|b| String::from_utf8_lossy(&b).into_owned())
}
/// The server has answered that there is no such thing.
pub fn missing(e: &Error) -> bool {
    e.code() == status(404)
}
fn status(code: u32) -> HRESULT {
    HRESULT(0x8019_0000u32 as i32 | code as i32)
}

/// Not more than about `limit` bytes. `so_far` hears how many there are.
pub fn fetch(url: &str, limit: usize, so_far: impl FnMut(usize)) -> Result<Vec<u8>> {
    let (code, out) = send(url, limit, None, "", so_far)?;
    if code != 200 {
        return Err(Error::new(status(code), format!("HTTP {code}")));
    }
    Ok(out)
}
/// The code of the answer and what is in it. With a `form` it is a POST. `head`: one more header.
pub fn send(url: &str, limit: usize, form: Option<&str>, head: &str, mut so_far: impl FnMut(usize)) -> Result<(u32, Vec<u8>)> {
    let mut out = vec![];
    let code = read(url, form, head, |_, b| {
        if out.len() > limit {
            return Ok(false);
        }
        out.extend_from_slice(b);
        so_far(out.len());
        Ok(true)
    })?;
    Ok((code, out))
}
/// Put something of `size` bytes into a file, after what is there of it already. `so_far` hears how many there are,
/// and says whether to go on.
pub fn save(url: &str, to: &std::path::Path, size: u64, mut so_far: impl FnMut(u64) -> bool) -> Result<()> {
    use std::io::{Seek, Write};
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(to)?;
    let mut n = f.metadata()?.len();
    if n > size {
        f.set_len(0)?;
        n = 0;
    }
    if n < size {
        let head = if n > 0 { format!("Range: bytes={n}-") } else { String::new() };
        let code = read(url, None, &head, |code, b| {
            match code {
                206 => {}
                // It does not know how to go on: from the beginning.
                200 if n > 0 && f.stream_position()? == 0 => {
                    f.set_len(0)?;
                    n = 0;
                }
                200 => {}
                _ => return Ok(false),
            }
            f.write_all(b)?;
            n += b.len() as u64;
            Ok(so_far(n) && n <= size)
        })?;
        if !matches!(code, 200 | 206) {
            return Err(Error::new(status(code), format!("HTTP {code}")));
        }
    }
    if n == size { Ok(()) } else { Err(windows::Win32::Foundation::E_FAIL.into()) }
}
/// `part` gets the code of the answer and what comes, piece by piece, until it has had enough.
fn read(url: &str, form: Option<&str>, head: &str, mut part: impl FnMut(u32, &[u8]) -> Result<bool>) -> Result<u32> {
    unsafe {
        let wide: Vec<u16> = url.encode_utf16().collect();
        // A length of 0 tells WinHTTP to look for a terminating NUL, which wide does not have.
        if wide.is_empty() {
            return Err(E_INVALIDARG.into());
        }
        let mut u = URL_COMPONENTS { dwStructSize: size_of::<URL_COMPONENTS>() as u32, dwHostNameLength: u32::MAX, dwUrlPathLength: u32::MAX, ..Default::default() };
        WinHttpCrackUrl(&wide, 0, &mut u)?;
        // Nothing the shell fetches has a reason to travel unencrypted.
        if u.nScheme != WINHTTP_INTERNET_SCHEME_HTTPS {
            return Err(E_INVALIDARG.into());
        }
        let host = HSTRING::from_wide(std::slice::from_raw_parts(u.lpszHostName.0, u.dwHostNameLength as usize));
        // SAFETY: the host pointer lies inside wide, which outlives this block.
        let after = u.lpszHostName.0.offset_from(wide.as_ptr()) as usize + u.dwHostNameLength as usize;
        let path = HSTRING::from_wide(&request_path(&wide[after..]));
        let agent = HSTRING::from(concat!("Swoon/", env!("CARGO_PKG_VERSION")));
        let s = Handle::new(WinHttpOpen(&agent, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        WinHttpSetTimeouts(s.0, 5000, 5000, 5000, 10000)?;
        // No compression: with it, reading fails on some machines, and the documents are small.
        let c = Handle::new(WinHttpConnect(s.0, &host, u.nPort, 0))?;
        let r = Handle::new(WinHttpOpenRequest(c.0, if form.is_some() { w!("POST") } else { w!("GET") }, &path, None, None, std::ptr::null(), WINHTTP_FLAG_SECURE))?;
        let head: Vec<u16> = head.encode_utf16().collect();
        let body = form.unwrap_or("").as_bytes();
        WinHttpSendRequest(r.0, (!head.is_empty()).then_some(&head[..]), form.map(|_| body.as_ptr() as _), body.len() as u32, body.len() as u32, 0)?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut())?;
        let (mut code, mut n) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut _ as _), &mut n, std::ptr::null_mut())?;
        let mut b = [0u8; 16384];
        loop {
            let mut n = 0;
            WinHttpReadData(r.0, b.as_mut_ptr() as _, b.len() as u32, &mut n)?;
            if n == 0 || !part(code, &b[..n as usize])? {
                break;
            }
        }
        Ok(code)
    }
}

/// What follows the host in a URL, as the path of a request: `:port` is dropped, a missing path
/// becomes `/` (also before a query), and the `#fragment` is never sent.
fn request_path(rest: &[u16]) -> Vec<u16> {
    let rest = rest.strip_prefix(&[b':' as u16]).map_or(rest, |r| {
        let n = r.iter().take_while(|c| (b'0' as u16..=b'9' as u16).contains(c)).count();
        &r[n..]
    });
    let rest = &rest[..rest.iter().position(|c| *c == b'#' as u16).unwrap_or(rest.len())];
    let mut out = vec![];
    if rest.first() != Some(&(b'/' as u16)) {
        out.push(b'/' as u16);
    }
    out.extend_from_slice(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn path(s: &str) -> String {
        String::from_utf16(&request_path(&s.encode_utf16().collect::<Vec<_>>())).unwrap()
    }
    #[test]
    fn a_missing_path_is_the_root() {
        assert_eq!(path(""), "/");
        assert_eq!(path("?ics=1"), "/?ics=1");
        assert_eq!(path(":8443"), "/");
        assert_eq!(path(":8443?x=1#f"), "/?x=1");
    }
    #[test]
    fn paths_stay_and_fragments_go() {
        assert_eq!(path("/a/b?x=1#frag"), "/a/b?x=1");
        assert_eq!(path(":443/cal.ics#top"), "/cal.ics");
    }
    #[test]
    fn only_https_is_fetched() {
        assert!(fetch("http://example.com/a", 10, |_| {}).is_err());
        assert!(fetch("", 10, |_| {}).is_err());
    }
}
