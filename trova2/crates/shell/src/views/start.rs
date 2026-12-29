//! Start: my apps at the left, the cover with name and photo, YouTube and Claude; below, the search.
//! Typing turns the middle into the results. The arrangement is Trova's, what moves it is smooth's.
use super::trova::*;
use crate::search::{folder_of, GROUPS};
use crate::state::*;
use crate::ui::*;
use smooth_core::date::{minutes, Date};
use smooth_core::finder::{self, KINDS};
use smooth_core::i18n::{long_date, tr};
use smooth_core::{rect, Rect};

const MARGIN: f32 = 16.0;
const SIDE: f32 = 54.0;
const MIDDLE: (f32, f32) = (688.0, 352.0);
const COVER: f32 = 184.0;
const BAR: f32 = 42.0;
const COLS: usize = 6;
const TILE: f32 = 82.0;
/// Apps at the left, and those in front of all the others.
pub const MINE: usize = 6;
const MOST: usize = 12;

/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    }
}
pub fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}
pub fn size(_: &State, _: Ctx) -> (f32, f32) {
    (MARGIN * 2.0 + SIDE + 14.0 + MIDDLE.0, MARGIN * 2.0 + MIDDLE.1 + 12.0 + BAR)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(MARGIN, MARGIN);
    let mut side = a.cut_left(SIDE);
    a.cut_left(14.0);
    let all = side.cut_bottom(BAR);
    ui.p.fill(all, CARD, if st.all_apps { WHITE } else { c.card });
    ui.p.icon(g::APPS, all, 18.0, if st.all_apps { INCHIOSTRO } else { c.text });
    ui.spot(all, tr("All apps"), CARD, Act::AllApps).tip = Some(tr("All apps").into());
    let mine = pinned(st);
    side.cut_bottom(6.0);
    // The more there are, the closer they stand.
    let step = (side.h / mine.len().clamp(1, MINE) as f32).min(SIDE + 6.0);
    let icon = (step - 10.0).min(34.0);
    for id in mine.iter().take(MINE) {
        let r = side.cut_top(step).center(SIDE, step - 2.0);
        let name = st.app_name(id);
        let s = ui.spot(r, &name, 15.0, Act::Launch(id.clone()));
        s.alt = Act::Open(What::Menu(Menu::StartApp(id.clone())));
        s.tip = Some(name);
        s.drag = Some(id.clone());
        ui.picture(&app_icon(st, id), r.center(icon, icon));
    }
    let mut foot = a.cut_bottom(BAR);
    a.cut_bottom(12.0);
    let power = foot.cut_right(88.0);
    ui.p.fill(power, CARD, c.card);
    // Behind a menu, so that no single click turns the computer off.
    ui.icon_button(power, g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))).tip = Some(tr("Power").into());
    foot.cut_right(6.0);
    let set = foot.cut_right(BAR);
    ui.p.fill(set, CARD, c.card);
    ui.icon_button(set, g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())).tip = Some(tr("Windows settings").into());
    foot.cut_right(8.0);
    let f = &st.finder;
    let state = if st.dialog != 0 && !searching(st) {
        due("Scegli una cartella: Salva/Apri ci va", "Choose a folder: Save/Open goes there").to_string()
    } else if f.silent && searching(st) {
        due("indice di Windows", "Windows index").into()
    } else if searching(st) && f.total > 0 {
        format!("{} file", f.total)
    } else {
        String::new()
    };
    ui.field(foot, Field::Search, due("Cerca app, file e cartelle", "Search apps, files and folders"), Some(g::SEARCH), 14.0);
    if !state.is_empty() {
        ui.right(&state, foot.inset(16.0, 0.0), 11.0, 400, c.dim);
    }
    if searching(st) {
        results(ui, a);
    } else if st.all_apps {
        let strip = letter_column(a);
        a.cut_right(22.0);
        let all = letters(st);
        ui.out.sprites.extend(super::az::sprites(st, strip, &all));
        ui.spot(strip, due("Salta alla lettera", "Jump to a letter"), 0.0, Act::Slide(Slide::Letters)).glow = None;
        let h = apps(st).iter().map(|(_, v)| 32.0 + v.len().div_ceil(COLS) as f32 * TILE + 8.0).sum();
        ui.out.body = Some((a, h));
    } else {
        cover(ui, a.cut_top(COVER));
        a.cut_top(12.0);
        let half = (a.w - 10.0) / 2.0;
        tube(ui, a.cut_left(half));
        a.cut_left(10.0);
        claude(ui, a);
    }
}
/// How high the column of letters is.
pub const LETTERS_H: f32 = MIDDLE.1;
/// Where the letters stand, beside the list.
fn letter_column(a: Rect) -> Rect {
    rect(a.right() - 22.0, a.y, 34.0, a.h)
}
/// The same, on a page of this size; the springs need it without painting the page.
pub fn letters_at(w: f32, h: f32) -> Rect {
    let mut a = rect(0.0, 0.0, w, h).inset(MARGIN, MARGIN);
    a.cut_left(SIDE + 14.0);
    a.cut_bottom(BAR + 12.0);
    letter_column(a)
}
/// The letters of the apps below «All apps», and how far down the list each begins.
pub fn letters(st: &State) -> Vec<(char, usize)> {
    let all = apps(st);
    let Some((_, ids)) = all.last() else { return vec![] };
    let names: Vec<String> = ids.iter().map(|id| st.app_name(id)).collect();
    super::az::letters(names.iter().map(String::as_str))
}
pub fn letter_y(st: &State, first: usize) -> f32 {
    let all = apps(st);
    let above: f32 = all.iter().take(all.len().saturating_sub(1)).map(|(_, v)| 32.0 + v.len().div_ceil(COLS) as f32 * TILE + 8.0).sum();
    above + 32.0 + (first / COLS) as f32 * TILE
}
fn app_icon(st: &State, id: &str) -> IconRef {
    IconRef::App(st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str()).into())
}

// The first page.

fn cover(ui: &mut Ui, r: Rect) {
    let st = ui.st;
    let h = minutes(st.now) / 60;
    let (a, b) = match h {
        0..=4 => NOTTE,
        5..=12 => MATTINA,
        13..=17 => POMERIGGIO,
        _ => SERA,
    };
    // The name stands below in large letters.
    let hello = super::saluti::greet(st, "", false);
    ui.p.fill_slant(r, CARD, a, b);
    ui.p.inside(r.inset(1.0, 1.0), CARD - 1.0, || {
        // Rings in water that spread from behind the photo, a ribbon and two waves.
        let (x, y) = (r.x + 578.0, r.y + 118.0);
        for q in [330.0, 250.0, 178.0, 114.0] {
            ui.p.circle(x, y, q, WHITE.alpha(0.055));
            ui.p.ring(x, y, q, 1.0, 1.0, WHITE.alpha(0.17), WHITE.alpha(0.17));
        }
        let at = |dy: f32| (r.x - 16.0, r.y + dy);
        ui.p.vector("M0 96C120 20 230 150 370 84C500 24 600 60 720 0L720 190L0 190Z", at(74.0), None, WHITE.alpha(0.10));
        ui.p.ribbon("M0 92C110 130 210 28 350 64C470 96 560 20 720 34", at(66.0), 3.5, (0.0, 720.0), &[(0.25, ARANCIO.alpha(0.0)), (0.7, ALBICOCCA), (1.0, FIAMMA)]);
        ui.p.vector("M0 60C140 110 240 10 380 44C520 80 620 10 720 30L720 120L0 120Z", at(116.0), None, WHITE.alpha(0.13));
    });
    ui.p.stroke(r.inset(0.5, 0.5), CARD - 0.5, 1.0, WHITE.alpha(0.16));
    if let Some(p) = &st.photo {
        // It stands on the lower edge and reaches out of the card, up to the rim of the glass.
        // Closer than it would fit: what is below the edge is cut off.
        let h = ((r.h + 12.0) * 1.85).min(280.0 * p.h as f32 / p.w as f32);
        let w = p.w as f32 * h / p.h as f32;
        ui.p.clip(rect(r.x, r.y - 12.0, r.w, r.h + 12.0));
        ui.p.image_fit(p, rect(r.right() - w - 16.0, (r.y - 12.0).max(r.bottom() - h), w, h), 1.0);
        ui.p.unclip();
    }
    ui.text(&hello, rect(r.x + 26.0, r.y + 32.0, 300.0, 24.0), 17.0, 400, WHITE);
    let name = st.name();
    let w = ui.p.measure(name, 72.0, 400).max(1.0);
    let size = (72.0 * 330.0 / w).clamp(24.0, 72.0);
    ui.text(name, rect(r.x + 21.0, r.y + 58.0, 360.0, 84.0), size, 400, WHITE);
}

fn tube(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    card(ui, r);
    let mut a = r.inset(10.0, 10.0);
    let mut top = a.cut_top(40.0);
    ui.p.fill(top, 11.0, c.card);
    top.cut_left(12.0);
    let logo = top.cut_left(28.0).center(28.0, 20.0);
    ui.p.fill(logo, 6.0, rgb(0xff0033));
    ui.p.vector("M0 0L9 5L0 10Z", (logo.cx() - 4.0, logo.cy() - 5.0), None, WHITE);
    top.cut_left(10.0);
    let find = due("Cerca su YouTube", "Search YouTube");
    ui.icon_button(top.cut_right(38.0).center(32.0, 32.0), g::SEARCH, find, Act::Submit(Field::Tube));
    ui.spot(top, find, 9.0, Act::Field(Field::Tube)).role = Role::Field;
    ui.edit(top, Field::Tube, find, 13.0);
    a.cut_top(8.0);
    let places = [
        (g::HOME, "Home", "https://www.youtube.com/"),
        ('\u{E8EA}', "Shorts", "https://www.youtube.com/shorts"),
        ('\u{E8F1}', due("Iscrizioni", "Subscriptions"), "https://www.youtube.com/feed/subscriptions"),
        ('\u{E9D2}', "Studio", "https://studio.youtube.com/"),
    ];
    for (q, (glyph, name, url)) in a.columns(4, 6.0).into_iter().zip(places) {
        ui.p.fill(q, 11.0, c.track);
        ui.p.icon(glyph, rect(q.x, q.cy() - 24.0, q.w, 24.0), 18.0, c.text);
        ui.center(name, rect(q.x, q.cy() + 5.0, q.w, 18.0), 11.0, 400, c.text);
        ui.spot(q, &format!("YouTube {name}"), 11.0, Act::Url(url.into()));
    }
}

fn claude(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    card(ui, r);
    let mut a = r.inset(16.0, 9.0);
    let mut head = a.cut_top(28.0);
    let app = st.apps.iter().find(|a| a.name == "Claude").map(|a| a.id.clone());
    let u = st.claude.clone().unwrap_or_default();
    let note = if !st.claude_there {
        due("Claude Code non installato", "Claude Code is not installed").to_string()
    } else if st.asking_claude {
        due("aggiorno…", "updating…").into()
    } else if u.read > 0 {
        super::home::ago(st, u.read)
    } else {
        String::new()
    };
    let w = ui.p.measure(&note, 11.0, 400) + 2.0;
    ui.right(&note, head.cut_right(w), 11.0, 400, c.dim);
    if let Some(id) = app {
        ui.spot(rect(head.x - 6.0, head.y, 96.0, head.h), due("Apri Claude", "Open Claude"), 9.0, Act::Launch(id.clone()));
        ui.picture(&app_icon(st, &id), head.cut_left(22.0).center(22.0, 22.0));
        head.cut_left(9.0);
    }
    ui.text("Claude", head, 14.0, 400, c.text);
    for (name, v) in [(due("Ultime 5 ore", "Last 5 hours"), u.hours), (due("Settimana", "Week"), u.week)] {
        a.cut_top(5.0);
        let mut line = a.cut_top(23.0);
        // What was over by now has started again from nothing.
        let v = v.map(|(used, end)| if end.is_some_and(|e| e < st.now) { (0, None) } else { (used, end) });
        let much = v.map_or("–".into(), |v| format!("{}%", v.0));
        ui.right(&much, line.cut_right(56.0), 17.0, 400, c.text);
        let nw = ui.p.measure(name, 12.5, 400) + 10.0;
        ui.text(name, line.cut_left(nw), 12.5, 400, c.text);
        if let Some(e) = v.and_then(|v| v.1) {
            let d = Date::of(e);
            let day = match d.days() - st.today().days() {
                0 => due("alle", "at").to_string(),
                1 => due("domani alle", "tomorrow at").into(),
                _ => format!("{} {} {},", smooth_core::i18n::weekday_short(d.weekday()).trim_end_matches('.'), d.d, smooth_core::i18n::month(d.m).to_lowercase().chars().take(3).collect::<String>()),
            };
            ui.text(&format!("{} {day} {}", due("riparte", "starts again"), st.clock(minutes(e))), line, 11.0, 400, c.dim);
        }
        let bar = a.cut_top(7.0);
        ui.p.fill(bar, 3.5, c.track);
        if let Some((used, _)) = v.filter(|v| v.0 > 0) {
            ui.p.fill(rect(bar.x, bar.y, (bar.w * used.min(100) as f32 / 100.0).max(7.0), bar.h), 3.5, if used >= 80 { FIAMMA } else { c.accent });
        }
    }
    if let Some(d) = st.who.renewal.filter(|_| a.h >= 24.0) {
        let d = crate::claude::renewal(d, st.today());
        let line = a.cut_bottom(22.0);
        ui.text(due("Rinnovo abbonamento", "Renewal"), line, 12.5, 400, c.text);
        ui.right(&format!("{} {}", d.d, smooth_core::i18n::month(d.m).to_lowercase()), line, 12.5, 400, c.text);
    }
}

// All apps.

/// The most used ones, by time, by clicks and by being opened from here.
fn most(st: &State) -> Vec<String> {
    let now = super::bar::utc(st);
    let mut points: std::collections::HashMap<&str, f64> = Default::default();
    let stem = |t: &str| std::path::Path::new(t).file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    for (k, v) in st.clicks.all(now) {
        let (id, exe) = k.split_once('|').unwrap_or((k, ""));
        let a = st.apps.iter().find(|a| a.id.eq_ignore_ascii_case(id)).or_else(|| st.apps.iter().find(|a| !exe.is_empty() && stem(&a.target) == exe));
        if let Some(a) = a {
            *points.entry(&a.id).or_default() += v;
        }
    }
    for (k, v) in st.habits.all(now) {
        if let Some(a) = k.strip_prefix(crate::search::SHELL).and_then(|id| st.app(id)) {
            *points.entry(&a.id).or_default() += 10.0 * v;
        }
    }
    let since = st.today().add(-14).key();
    for (id, secs) in st.screen.days.range(since..).flat_map(|d| d.1) {
        if let Some(a) = st.app(id) {
            *points.entry(&a.id).or_default() += *secs as f64 / 60.0;
        }
    }
    let mut v: Vec<_> = points.into_iter().filter(|p| p.1 > 0.0).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    v.into_iter().map(|p| p.0.to_string()).filter(|id| listed(st, id)).take(MOST).collect()
}
fn listed(st: &State, id: &str) -> bool {
    st.app(id).is_some_and(|a| finder::worth_showing(&a.name, &a.id, &a.target)) || pinned(st).iter().any(|p| p == id)
}
fn apps(st: &State) -> Vec<(&'static str, Vec<String>)> {
    let all = st.apps.iter().filter(|a| listed(st, &a.id)).map(|a| a.id.clone()).collect();
    // Those at the left are in sight already, unless there are more of them than fit.
    let mine = Some(pinned(st)).filter(|v| v.len() > MINE).unwrap_or_default();
    let mut v = vec![(due("Le tue app", "Your apps"), mine), (due("Le più usate", "Most used"), most(st)), (tr("All apps"), all)];
    v.retain(|x| !x.1.is_empty());
    v
}
/// `jump`: a letter is being jumped to, whether this app has it, and how far the change has got.
fn tile(ui: &mut Ui, r: Rect, id: &str, jump: Option<(bool, f32)>) {
    let name = ui.st.app_name(id);
    let q = r.inset(4.0, 3.0);
    ui.spot(q, &name, 14.0, Act::Launch(id.into())).alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    let (clear, grown) = match jump {
        Some((true, v)) => (1.0, 5.0 * v),
        Some((false, v)) => (1.0 - 0.74 * v.min(1.0), 0.0),
        None => (1.0, 0.0),
    };
    let side = 34.0 + grown;
    ui.picture_at(&app_icon(ui.st, id), rect(q.cx() - side / 2.0, q.y + 27.0 - side / 2.0, side, side), clear);
    ui.center(&name, rect(q.x + 5.0, q.bottom() - 26.0, q.w - 10.0, 18.0), 11.0, 400, ui.c.text.alpha(ui.c.text.a * clear));
}
pub fn body(ui: &mut Ui) {
    if searching(ui.st) {
        return list(ui);
    }
    let mut a = ui.p.area();
    let (letter, v) = (ui.st.az.letter, ui.st.unfold.value("az"));
    let all = apps(ui.st);
    let last = all.len().saturating_sub(1);
    for (n, (name, ids)) in all.into_iter().enumerate() {
        ui.text(name, a.cut_top(32.0).inset(10.0, 0.0), 18.0, 400, ui.c.text);
        let first = ids.iter().position(|id| Some(super::az::letter(&ui.st.app_name(id))) == letter).unwrap_or(0);
        for (y, row) in ids.chunks(COLS).enumerate() {
            for (x, (id, r)) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)).enumerate() {
                // Only the list of everything gives way: the others are not by letter.
                let jump = letter.filter(|_| n == last && v > 0.0).map(|l| (super::az::letter(&ui.st.app_name(id)) == l, super::az::cascade(v, (y * COLS + x).abs_diff(first))));
                tile(ui, r, id, jump);
            }
        }
        a.cut_top(8.0);
    }
}

// The results.

pub const WHEN: [(&str, &str, &str); 5] =
    [("Data", "Date", ""), ("Oggi", "Today", "dm:today"), ("Ultimi 7 giorni", "Last 7 days", "dm:last7days"), ("Ultimo mese", "Last month", "dm:last30days"), ("Ultimo anno", "Last year", "dm:last365days")];
pub const ORDER: [(&str, &str); 3] = [("Più pertinenti", "Best first"), ("Più recenti", "Newest first"), ("Nome", "Name")];

/// The filters worth showing: those with something in them, and the one that is on.
pub fn kinds(st: &State) -> Vec<usize> {
    (0..KINDS.len()).filter(|k| *k == finder::ALL || *k == st.finder.kind || st.finder.kind != finder::ALL || st.counts[*k] > 0).collect()
}
fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut top = a.cut_top(34.0);
    a.cut_top(8.0);
    for k in kinds(st) {
        let n = st.counts[k];
        let known = n > 0 && k != finder::ALL && (st.finder.kind == finder::ALL || st.finder.kind == k);
        let name = due(KINDS[k].0, KINDS[k].1);
        let name = if known { format!("{name}  {n}") } else { name.to_string() };
        let w = ui.p.measure(&name, 12.0, 400) + 24.0;
        if w > top.w {
            break;
        }
        pill(ui, top.cut_left(w).center(w, 30.0), &name, k == st.finder.kind, Act::Kind(k));
        top.cut_left(5.0);
    }
    let side = a.cut_right(262.0);
    a.cut_right(10.0);
    let mut foot = a.cut_bottom(30.0);
    a.cut_bottom(6.0);
    let f = &st.finder;
    for (name, on, m) in [(due(WHEN[f.when].0, WHEN[f.when].1), f.when > 0, Menu::When), (due(ORDER[f.order].0, ORDER[f.order].1), f.order > 0, Menu::Order)] {
        let w = ui.p.measure(name, 12.0, 400) + 26.0;
        pill(ui, foot.cut_left(w), name, on, Act::Open(What::Menu(m)));
        foot.cut_left(6.0);
    }
    ui.out.body = Some((a, rows(st).iter().map(Row::height).sum()));
    card(ui, side);
    detail(ui, side.inset(12.0, 12.0), c);
}
enum Row {
    Head(usize, bool),
    Hit(usize, bool),
}
impl Row {
    fn height(&self) -> f32 {
        match self {
            Row::Head(..) => 30.0,
            Row::Hit(_, true) => 58.0,
            Row::Hit(..) => 44.0,
        }
    }
}
fn rows(st: &State) -> Vec<Row> {
    let mut out = vec![];
    let all = st.finder.kind == finder::ALL;
    let mut group = usize::MAX;
    for (i, h) in st.results.iter().enumerate() {
        let best = all && i == 0;
        if all && !best && h.group != group {
            group = h.group;
            let shown = st.results.iter().skip(1).filter(|x| x.group == group).count() + (st.results[0].group == group) as usize;
            out.push(Row::Head(group, st.counts.get(group).is_some_and(|n| *n > shown)));
        }
        out.push(Row::Hit(i, best));
    }
    out
}
fn list(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for row in rows(st) {
        let r = a.cut_top(row.height());
        match row {
            Row::Head(k, more) => {
                let mut r = rect(r.x + 8.0, r.y + 8.0, r.w - 12.0, 20.0);
                if more {
                    let t = due("Mostra tutto", "Show all");
                    let w = ui.p.measure(t, 11.0, 400) + 8.0;
                    let q = r.cut_right(w);
                    ui.center(t, q, 11.0, 400, c.accent);
                    ui.spot(q, t, 6.0, Act::Kind(k));
                }
                ui.text(due(GROUPS[k].0, GROUPS[k].1), r, 12.0, 400, c.dim);
            }
            Row::Hit(i, best) => {
                let h = &st.results[i];
                let q = r.inset(0.0, 1.0);
                if i == st.selected {
                    ui.out.ring = Some((q, 12.0));
                }
                let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 12.0, Act::Result(i));
                s.role = Role::Radio(i == st.selected);
                s.alt = match (&h.act, &h.icon) {
                    (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
                    (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
                    _ => Act::None,
                };
                let mut r = q.inset(9.0, 0.0);
                let pic = if best { 38.0 } else { 26.0 };
                ui.picture(&h.icon, r.cut_left(pic).center(pic, pic));
                r.cut_left(11.0);
                if h.changed > 0 {
                    let t = super::home::ago(st, h.changed);
                    let w = ui.p.measure(&t, 11.0, 400) + 2.0;
                    ui.right(&t, r.cut_right(w), 11.0, 400, c.dim);
                    r.cut_right(8.0);
                }
                let size = if best { 16.0 } else { 13.0 };
                if h.sub.is_empty() {
                    ui.text(&h.title, r, size, 400, c.text);
                } else {
                    ui.text(&h.title, rect(r.x, r.cy() - size - 5.0, r.w, size + 7.0), size, 400, c.text);
                    ui.text(&h.sub, rect(r.x, r.cy() + 3.0, r.w, 15.0), 11.0, 400, c.dim);
                }
            }
        }
    }
}
fn bytes(n: u64) -> String {
    match n {
        0..1024 => format!("{n} byte"),
        1024..1_048_576 => format!("{} KB", n / 1024),
        1_048_576..1_073_741_824 => format!("{:.1} MB", n as f64 / 1_048_576.0),
        _ => format!("{:.2} GB", n as f64 / 1_073_741_824.0),
    }
}
/// What the chosen one is, and what can be done with it.
fn detail(ui: &mut Ui, mut a: Rect, c: smooth_core::color::Palette) {
    let st = ui.st;
    let hint = a.cut_bottom(16.0);
    ui.center(due("Tab cambia filtro, Esc chiude", "Tab changes the filter, Esc closes"), hint, 10.5, 400, c.dim);
    a.cut_bottom(6.0);
    let Some(h) = st.results.get(st.selected) else {
        ui.empty(a, g::SEARCH, due("Niente qui", "Nothing here"), due("Prova con meno lettere", "Try fewer letters"));
        return;
    };
    let open = match &h.act {
        Act::Goto(_) => due("Vai qui nella finestra", "Go there in the window"),
        Act::Copy(_) => due("Copia", "Copy"),
        Act::Launch(_) | Act::Url(_) => tr("Open"),
        _ => due("Vai", "Go"),
    };
    let many = h.more.len().min(4);
    let mut list = a.cut_bottom(34.0 + many as f32 * 31.0);
    pill(ui, list.cut_top(32.0), open, true, Act::Result(st.selected));
    list.cut_top(2.0);
    for (glyph, l, act) in h.more.iter().take(many) {
        let mut r = list.cut_top(31.0);
        let col = if *glyph == g::DELETE { c.bad } else { c.text };
        ui.spot(r.inset(0.0, 1.0), l, 9.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*glyph, r.cut_left(18.0), 13.0, col);
        r.cut_left(9.0);
        ui.text(l, r, 12.0, 400, col);
    }
    a.cut_bottom(6.0);
    let info = match &h.icon {
        IconRef::File(p) if h.changed > 0 => {
            let much = if h.group == finder::FOLDERS { String::new() } else { format!("{}, ", bytes(h.size)) };
            let day = Date::of(h.changed + st.now - super::bar::utc(st));
            format!("{much}{} {}\n{}", due("modificato", "changed"), long_date(day), folder_of(p))
        }
        _ => h.sub.clone(),
    };
    let foot = a.cut_bottom(46.0);
    ui.p.text(&info, foot, smooth_compose::TextStyle { size: 11.0, weight: 400, align: smooth_compose::Align::Center, color: c.dim, wrap: true });
    ui.center(&h.title, a.cut_bottom(22.0), 14.0, 400, c.text);
    a.cut_bottom(4.0);
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), a.center(a.w.min(150.0), a.h.min(110.0))),
        i => ui.picture(i, a.center(a.h.min(64.0), a.h.min(64.0))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_app_without_room_at_the_left_is_in_front_of_the_others() {
        let mut st = State::new(Default::default(), smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let first = |st: &State| apps(st).first().map(|g| (g.0, g.1.len()));
        let title = due("Le tue app", "Your apps");
        st.cfg.bar.start_pins = Some((0..MINE).map(|i| format!("app{i}")).collect());
        assert!(first(&st).is_none_or(|g| g.0 != title));
        st.cfg.bar.start_pins.as_mut().unwrap().push("last".into());
        assert_eq!(first(&st), Some((title, MINE + 1)));
    }
}
