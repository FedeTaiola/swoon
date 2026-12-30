//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod agents;
pub mod bluetooth;
pub mod bubble;
pub mod calc;
pub mod chiedi;
pub mod codes;
pub mod config;
pub mod date;
pub mod domande;
pub mod downloads;
pub mod daycount;
pub mod edit;
pub mod feeds;
pub mod finder;
pub mod foto;
pub mod i18n;
pub mod ics;
pub mod layout;
pub mod looks;
pub mod lyrics;
pub mod qr;
pub mod quando;
pub mod quickadd;
pub mod release;
pub mod removal;
pub mod search;
pub mod stash;
pub mod store;
pub mod tasks;
pub mod toast;
pub mod tray_menu;
pub mod usage;

pub use smooth_shapes::{color, geom, rect, tavolozza, Rect};

/// The one place the product name lives.
pub const APP: &str = "Swoon";
