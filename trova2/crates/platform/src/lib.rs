//! Everything the shell asks of Windows, one module per feature.
//!
//! Slow or blocking calls run on worker threads and report back through a `Post` closure.
//! Nothing here knows about the interface.
pub mod agents;
pub mod apps;
pub mod audio;
pub mod clipboard;
pub mod converti;
pub mod detta;
pub mod dialog;
pub mod downloads;
pub mod drives;
pub mod everything;
pub mod files;
pub mod headset;
pub mod image;
pub mod keys;
pub mod media;
pub mod net;
pub mod notify;
pub mod ocr;
pub mod parole;
pub mod place;
pub mod power;
pub mod probe;
pub mod privacy;
pub mod sqlite;
pub mod stats;
pub mod behind;
pub mod secret;
pub mod speed;
pub mod switches;
pub mod taskbar;
pub mod tray;
pub mod util;
pub mod wallpaper;
pub mod web;
pub mod wins;

use std::sync::Arc;

/// How a worker thread reports back.
pub type Post<T> = Arc<dyn Fn(T) + Send + Sync>;

pub use windows::core::{Error, Result};
