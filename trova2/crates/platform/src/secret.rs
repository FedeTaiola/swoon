//! Small secrets that only this Windows user can read again.
use windows::core::PCWSTR;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::*;

fn blob(b: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr() as _ }
}
unsafe fn take(o: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    let v = std::slice::from_raw_parts(o.pbData, o.cbData as usize).to_vec();
    let _ = LocalFree(Some(HLOCAL(o.pbData as _)));
    v
}
pub fn seal(b: &[u8]) -> Option<Vec<u8>> {
    let mut o = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(&blob(b), PCWSTR::null(), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut o).ok()?;
        Some(take(o))
    }
}
pub fn open(b: &[u8]) -> Option<Vec<u8>> {
    let mut o = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(&blob(b), None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut o).ok()?;
        Some(take(o))
    }
}
pub fn random(n: usize) -> Option<Vec<u8>> {
    let mut v = vec![0u8; n];
    unsafe { BCryptGenRandom(None, &mut v, BCRYPT_USE_SYSTEM_PREFERRED_RNG).is_ok().then_some(v) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_secret_can_be_opened_again() {
        let s = super::seal(b"abc").unwrap();
        assert_ne!(s, b"abc");
        assert_eq!(super::open(&s).unwrap(), b"abc");
        assert!(super::open(b"nonsense").is_none());
    }
}
