//! A copy of how somebody has set up Swoon, in one file: settings, name and photo. Without the addresses of
//! calendars and of other numbers, because whoever has one of those can read what is behind it.
use crate::app::App;
use crate::foto::Lavoro;
use crate::jobs::Msg;
use crate::views::topic;
use crate::views::trova::due;
use serde_json::Value;
use smooth_core::config::Config;
use smooth_core::store::write_atomic;
use smooth_platform::util;
use std::path::Path;

fn hex(b: &[u8]) -> String {
    use std::fmt::Write;
    b.iter().fold(String::with_capacity(b.len() * 2), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}
fn bytes(s: &str) -> Option<Vec<u8>> {
    s.is_ascii().then(|| s.as_bytes().chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok()).collect())?
}

fn write(c: &Config, photo: Option<&[u8]>) -> Option<String> {
    let mut c = c.clone();
    c.feeds.calendars.clear();
    c.ai.sources.clear();
    let v = serde_json::json!({ "swoon": env!("CARGO_PKG_VERSION"), "config": serde_json::to_value(&c).ok()?, "photo": photo.map(hex) });
    serde_json::to_string_pretty(&v).ok()
}
/// The settings of the copy, with the addresses there are now, and the photo.
fn read(text: &str, now: &Config) -> Option<(Config, Option<Vec<u8>>)> {
    let v: Value = serde_json::from_str(text).ok()?;
    v.get("swoon")?;
    let mut c: Config = serde_json::from_value(v.get("config")?.clone()).ok()?;
    c.feeds.calendars = now.feeds.calendars.clone();
    c.ai.sources = now.ai.sources.clone();
    c.general.welcomed = true;
    c.repair();
    Some((c, v["photo"].as_str().and_then(bytes)))
}
/// As after installing, except for what is the user's own: name, photo, calendars and other addresses.
fn fresh(now: &Config) -> Config {
    let mut c = Config::default();
    c.general.welcomed = true;
    (c.general.name, c.general.language) = (now.general.name.clone(), now.general.language.clone());
    c.photo = now.photo;
    c.feeds.calendars = now.feeds.calendars.clone();
    c.feeds.looks = now.feeds.looks.clone();
    c.feeds.github = now.feeds.github.clone();
    c.weather.town = now.weather.town.clone();
    (c.ai.sources, c.ai.renews, c.ai.accounts) = (now.ai.sources.clone(), now.ai.renews, now.ai.accounts.clone());
    c.start.sites = now.start.sites.clone();
    c
}
fn keep(to: &Path, c: &Config) -> bool {
    let photo = std::fs::read(crate::personal::photo()).ok();
    write(c, photo.as_deref()).is_some_and(|t| write_atomic(to, t.as_bytes()).is_ok())
}

impl App {
    pub fn copia_salva(&mut self) {
        let (link, c, day) = (self.link.clone(), self.st.cfg.clone(), self.st.today());
        util::thread("copy", move || {
            let Some(to) = crate::pick::save(&format!("Swoon {}-{:02}-{:02}.swoon", day.y, day.m, day.d)) else { return };
            link.send(Msg::Copiata(keep(Path::new(&to), &c)));
        });
    }
    pub fn copia_riprendi(&mut self) {
        let (link, now) = (self.link.clone(), self.st.cfg.clone());
        util::thread("copy", move || {
            let Some(from) = crate::pick::copy() else { return };
            let r = std::fs::read_to_string(from).ok().and_then(|t| read(&t, &now));
            if let Some(b) = r.as_ref().and_then(|r| r.1.as_ref()) {
                let f = std::env::temp_dir().join(format!("swoon-foto-{}.png", std::process::id()));
                let p = std::fs::write(&f, b).ok().and_then(|()| smooth_platform::image::load_photo(&f.to_string_lossy(), crate::foto::LATO).ok());
                let _ = std::fs::remove_file(f);
                if let Some(p) = p.filter(|p| crate::personal::keep_photo(p, true)) {
                    link.send(Msg::Photo(Some(p), Lavoro::Leggi));
                }
            }
            link.send(Msg::Ripresa(r.map(|r| Box::new(r.0))));
        });
    }
    pub fn copiata(&mut self, ok: bool) {
        if ok {
            self.say(due("Copia salvata", "The copy is saved"), due("Impostazioni, nome e foto", "Settings, name and photo"));
        } else {
            self.fail(due("Non riesco a salvare lì", "I cannot save there"), due("Prova in Documenti", "Try in Documents"));
        }
    }
    pub fn ripresa(&mut self, c: Option<Box<Config>>) {
        let Some(c) = c else { return self.fail(due("Questo file non va", "This file does not work"), due("Serve una copia salvata da Swoon", "It takes a copy saved by Swoon")) };
        self.st.prima = Some(Box::new(self.st.cfg.clone()));
        self.set(|x| *x = *c);
        self.dirty |= topic::VIEW;
        self.say(due("Copia ripresa", "The copy is back"), due("Swoon è come l'avevi salvato", "Swoon is as you saved it"));
    }
    /// Everything as it was right after installing. What it was before is kept, in a file and for the button that undoes it.
    pub fn da_capo(&mut self) {
        let was = self.st.cfg.clone();
        if !keep(&util::data_dir().join("prima-del-ripristino.swoon"), &was) {
            return self.fail(due("Non riesco a salvarne una copia", "I cannot save a copy"), due("Lascio tutto com'è", "I leave everything as it is"));
        }
        self.set(|c| *c = fresh(&was));
        self.st.prima = Some(Box::new(was));
        self.dirty |= topic::VIEW;
    }
    pub fn com_era(&mut self) {
        if let Some(was) = self.st.prima.take() {
            self.set(|c| *c = *was);
        }
        self.dirty |= topic::VIEW;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_copy_comes_back_without_the_secret_addresses() {
        let mut c = Config::default();
        c.general.name = "Ada".into();
        c.feeds.calendars = vec!["https://calendar.google.com/private-1/basic.ics".into()];
        c.ai.sources = vec!["https://a.b/?key=1".into()];
        let t = write(&c, Some(&[1, 254])).unwrap();
        assert!(!t.contains("private-1") && !t.contains("key=1"));
        let now = Config { feeds: smooth_core::config::Feeds { calendars: vec!["https://here/x.ics".into()], ..Default::default() }, ..Default::default() };
        let (back, photo) = read(&t, &now).unwrap();
        assert_eq!((back.general.name.as_str(), back.feeds.calendars.len(), photo), ("Ada", 1, Some(vec![1, 254])));
        assert!(back.feeds.calendars[0].contains("here"));
        for bad in ["", "{}", r#"{"swoon":"1","config":3}"#] {
            assert!(read(bad, &now).is_none(), "{bad}");
        }
        assert_eq!(bytes("zz"), None);
    }
    #[test]
    fn starting_over_keeps_what_is_ones_own() {
        let mut c = Config::default();
        c.general.name = "Ada".into();
        c.general.win_key = false;
        c.feeds.calendars = vec!["https://x/y.ics".into()];
        let f = fresh(&c);
        assert!(f.general.win_key && f.general.name == "Ada" && f.feeds.calendars.len() == 1);
    }
}
