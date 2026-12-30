//! Turns: everything that takes long belongs to one, and whoever stops it begins another.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

static TURNO: AtomicU32 = AtomicU32::new(0);
pub fn nuovo_turno() -> u32 {
    TURNO.fetch_add(1, Relaxed) + 1
}
pub fn vale(turno: u32) -> bool {
    TURNO.load(Relaxed) == turno
}
