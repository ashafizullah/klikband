// The plugin page: what is on the band, then a menu each for the place, the
// clock and dates, and how KlikBand looks.
use astrobox_ng_wit::astrobox::psys_host::{self, timer, ui_v3::{self as ui, ElementType, Event}};
use serde_json::{Map, Value};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::band;
use crate::clock;
use crate::places::{self, MAX_LATITUDE, Place};
use crate::prayer;
use crate::style::{self, GOLD, IVORY, MUTED, action, card, choice, column, grid, label, quiet, row, rule, text};
use crate::text::tr;

const METHODS: [&str; 5] = ["kemenag", "jakim", "mwl", "ummalqura", "isna"];
const ASR: [&str; 2] = ["shafii", "hanafi"];

// The band's settings changed here (SETTINGS in src/common/phone.js) and their
// choices
const LANGUAGES: [&str; 3] = ["id", "en", "zh"];
const CLOCK_FORMATS: [&str; 2] = ["24h", "12h"];
const SCRIPTS: [&str; 2] = ["latin", "arabic"];
// With the colors of CLOCK_THEMES in src/common/screen.js
const CLOCK_THEMES: [(&str, &str, &str); 6] = [
    ("green", "#34d399", "#0d3b2c"),
    ("blue", "#60a5fa", "#0f2a4a"),
    ("gold", "#fbbf24", "#3d2e08"),
    ("purple", "#c084fc", "#2e1745"),
    ("rose", "#fb7185", "#45131c"),
    ("mono", "#ffffff", "#2c2c2e"),
];

// KlikBand answers within a second or two of opening
const REPLY_TIMEOUT_MS: u64 = 8000;
// Opening the page asks the band again when the last answer is older than this
const FRESH_SECONDS: u64 = 60;
// The phone's time in the clock menu is redrawn each minute, this many times
const TICKS: u32 = 15;

#[derive(Clone, Copy, Default, PartialEq)]
enum Tab {
    #[default]
    Place,
    Clock,
    Look,
}

const TABS: [(Tab, &str); 3] = [(Tab::Place, "tabPlace"), (Tab::Clock, "tabClock"), (Tab::Look, "tabLook")];

// Where a note belongs, so it shows beside the button that caused it
#[derive(Clone, Copy, Default, PartialEq)]
enum Spot {
    #[default]
    Band,
    Search,
    Place,
    Clock,
    Settings,
}

// What KlikBand last said is on the band
#[derive(Default)]
struct OnBand {
    place: String,
    tz: f64,
    method: String,
    version: String,
    // The band clock's hours from UTC
    clock: Option<f64>,
}

#[derive(Default)]
struct State {
    root: Option<String>,
    lang: String,
    iphone: bool,
    query: String,
    results: Vec<Place>,
    picked: Option<(Place, f64)>,
    method: String,
    asr: String,
    tab: Tab,
    band: Option<OnBand>,
    // Minutes the phone's clock is ahead of UTC
    phone_offset: i32,
    // The band's own 12-hour time, once chosen here; the band does not tell
    // what it uses, so until then KlikBand's setting stands in
    twelve: Option<bool>,
    // The clock menu was opened this many times: older ticks stop
    opened: u32,
    // The band's settings, and the same with the changes not sent yet; None
    // when KlikBand is too old to tell
    settings: Option<Map<String, Value>>,
    draft: Map<String, Value>,
    note: String,
    spot: Spot,
    // Counts the messages; `waiting` is the one without an answer yet
    message: u64,
    waiting: Option<u64>,
    answered_at: u64,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> MutexGuard<'static, State> {
    STATE
        .get_or_init(|| {
            Mutex::new(State { lang: "en".into(), method: "mwl".into(), asr: "shafii".into(), ..Default::default() })
        })
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

fn set_host(language: &str, platform: &str) {
    let lang = if language.starts_with("zh") {
        "zh"
    } else if language.starts_with("id") {
        "id"
    } else {
        "en"
    };
    let mut s = state();
    s.lang = lang.into();
    let platform = platform.to_lowercase();
    s.iphone = platform.contains("ios") || platform.contains("iphone");
}

fn unix_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn unix_seconds() -> u64 {
    unix_ms() / 1000
}

fn redraw() {
    let root = state().root.clone();
    if let Some(root) = root {
        ui::render(&root, build());
    }
}

fn note(spot: Spot, text: String) {
    tracing::info!("{}", text);
    {
        let mut s = state();
        s.note = text;
        s.spot = spot;
    }
    redraw();
}

fn with_note(parent: ui::Element, s: &State, spot: Spot) -> ui::Element {
    if s.note.is_empty() || s.spot != spot { parent } else { parent.child(text(&s.note, 14, GOLD)) }
}

// Minutes since midnight at an offset from UTC
fn minutes_now(offset_minutes: i64) -> i64 {
    (unix_seconds() as i64 / 60 + offset_minutes).rem_euclid(1440)
}

// Today's times at the picked place, to compare with the local schedule; the
// next prayer is marked as on the watch face
fn preview(s: &State, place: &Place, tz: f64) -> ui::Element {
    let l = s.lang.as_str();
    let days = (unix_seconds() as f64 + tz * 3600.0).div_euclid(86400.0) as i64;
    let hijri_offset = s.settings.as_ref().and_then(|v| v.get("hijriOffset")).and_then(Value::as_i64).unwrap_or(0);
    let settings = prayer::Settings { method: &s.method, hanafi: s.asr == "hanafi", hijri_offset, highland: place.highland() };
    let times = prayer::times(days, place.lat, place.lng, tz, &settings);
    let now = minutes_now((tz * 60.0).round() as i64);
    // Sunrise is no prayer
    let next = (0..6).find(|&i| i != 1 && times[i] > now);
    let (year, month, day) = prayer::civil_date(days);
    let mut rows = column(6)
        .child(label(&format!("{} · {:04}-{:02}-{:02}", tr(l, "preview"), year, month, day)));
    for (i, key) in ["fajr", "sunrise", "dhuhr", "asrTime", "maghrib", "isha"].iter().enumerate() {
        let (name, color) = if next == Some(i) {
            (format!("✦ {}", tr(l, key)), GOLD)
        } else {
            (tr(l, key).to_string(), if i == 1 { MUTED } else { IVORY })
        };
        rows = rows.child(
            row(8)
                .child(text(&name, 16, color).flex_grow(1.0))
                .child(text(&prayer::clock(times[i]), 18, color)),
        );
    }
    rows.child(label(tr(l, "previewHint")))
}

fn place_card(s: &State, place: &Place, tz: f64) -> ui::Element {
    let l = s.lang.as_str();
    let mut methods = grid("1fr 1fr");
    for code in METHODS {
        methods = methods.child(choice(tr(l, code), &format!("method:{}", code), *code == *s.method));
    }
    let mut asr = grid("1fr 1fr");
    for code in ASR {
        asr = asr.child(choice(tr(l, code), &format!("asr:{}", code), *code == *s.asr));
    }
    let details = format!("{:.4}, {:.4} · {} · {}", place.lat, place.lng, place.timezone, places::offset_label(tz));
    card()
        .child(column(2).child(text(&place.label(), 21, IVORY)).child(label(&details)))
        .child(preview(s, place, tz))
        .child(rule())
        .child(label(tr(l, "method")))
        .child(methods)
        .child(label(tr(l, "asr")))
        .child(asr)
        .child(action(tr(l, "send"), "send"))
}

fn place_menu(s: &State) -> ui::Element {
    let l = s.lang.as_str();
    let search_row = row(8)
        .child(
            ui::Element::new(ElementType::Input, None)
                // Left uncontrolled: a fixed value would undo every key press,
                // since the page is not redrawn while typing
                .prop("placeholder", tr(l, "placeholder"))
                .flex_grow(1.0)
                .on(Event::Input, "query")
                .on(Event::Change, "query"),
        )
        .child(action(tr(l, "search"), "search"));
    let mut search = card().child(text(tr(l, "findPlace"), 17, IVORY)).child(search_row);
    for (i, place) in s.results.iter().enumerate() {
        let label = format!("{} · {}", place.label(), place.timezone);
        search = search.child(quiet(&label, &format!("pick:{}", i)));
    }
    let mut menu = column(12).child(with_note(search, s, Spot::Search));
    if let Some((place, tz)) = &s.picked {
        menu = menu.child(with_note(place_card(s, place, *tz), s, Spot::Place));
    }
    menu
}

// A setting of the band, as buttons
fn setting(s: &State, key: &str, codes: &[&str], columns: &str) -> ui::Element {
    let l = s.lang.as_str();
    let current = s.draft.get(key).and_then(Value::as_str).unwrap_or_default();
    let mut buttons = grid(columns);
    for code in codes {
        buttons = buttons.child(choice(tr(l, code), &format!("set:{}:{}", key, code), *code == current));
    }
    column(8).child(label(tr(l, key))).child(buttons)
}

// The settings of one menu, or why they are missing
fn settings_card(s: &State, title: &str, rows: impl FnOnce(ui::Element) -> ui::Element) -> ui::Element {
    let l = s.lang.as_str();
    let mut card = card().child(text(tr(l, title), 17, IVORY));
    let Some(saved) = &s.settings else {
        // Nothing is known of the band's settings before it has answered
        let why = if s.band.is_some() { "settingsOld" } else { "settingsUnknown" };
        return with_note(card.child(label(tr(l, why))), s, Spot::Settings);
    };
    card = rows(card);
    if s.draft != *saved {
        card = card.child(action(tr(l, "save"), "save"));
    }
    with_note(card, s, Spot::Settings)
}

fn twelve(s: &State) -> bool {
    s.twelve.unwrap_or_else(|| s.settings.as_ref().is_some_and(|v| v.get("clockFormat").and_then(Value::as_str) == Some("12h")))
}

fn clock_menu(s: &State) -> ui::Element {
    let l = s.lang.as_str();
    let phone_hours = s.phone_offset as f64 / 60.0;
    let mut zones = format!("{} {}", tr(l, "phone"), places::offset_label(phone_hours));
    if let Some(band) = s.band.as_ref().and_then(|b| b.clock) {
        zones.push_str(&format!(" · {} {}", tr(l, "band"), places::offset_label(band)));
    }
    let set = card()
        .child(text(tr(l, "setClock"), 17, IVORY))
        .child(
            column(2)
                .child(label(tr(l, "phoneClock")))
                .child(text(&prayer::clock(minutes_now(s.phone_offset as i64)), 52, IVORY))
                .child(label(&zones)),
        )
        .child(label(tr(l, "bandFormat")))
        .child(
            grid("1fr 1fr")
                .child(choice(tr(l, "24h"), "band:24h", !twelve(s)))
                .child(choice(tr(l, "12h"), "band:12h", twelve(s))),
        )
        .child(action(tr(l, "setClockNow"), "clock"))
        .child(label(tr(l, "setClockHint")));
    let dates = settings_card(s, "clockSettings", |card| {
        let offset = s.draft.get("hijriOffset").and_then(Value::as_i64).unwrap_or(0);
        let mut days = grid("1fr 1fr 1fr 1fr 1fr");
        for n in -2..=2 {
            let label = if n > 0 { format!("+{}", n) } else { n.to_string().replace('-', "−") };
            days = days.child(choice(&label, &format!("set:hijriOffset:{}", n), n == offset));
        }
        card.child(setting(s, "clockFormat", &CLOCK_FORMATS, "1fr 1fr"))
            .child(column(8).child(label(tr(l, "hijriOffset"))).child(days))
    });
    column(12).child(with_note(set, s, Spot::Clock)).child(dates)
}

fn look_menu(s: &State) -> ui::Element {
    let l = s.lang.as_str();
    settings_card(s, "lookSettings", |card| {
        let current = s.draft.get("clockTheme").and_then(Value::as_str).unwrap_or_default();
        let mut themes = grid("1fr 1fr 1fr");
        for (code, accent, bg) in CLOCK_THEMES {
            themes = themes.child(style::swatch(tr(l, code), &format!("set:clockTheme:{}", code), code == current, accent, bg));
        }
        card.child(column(8).child(label(tr(l, "clockTheme"))).child(themes))
            .child(setting(s, "language", &LANGUAGES, "1fr 1fr 1fr"))
            .child(setting(s, "script", &SCRIPTS, "1fr 1fr"))
    })
}

fn band_card(s: &State) -> ui::Element {
    let l = s.lang.as_str();
    let mut about = column(3).flex_grow(1.0).child(label(tr(l, "onBand")));
    match &s.band {
        None => about = about.child(text(tr(l, "unknown"), 15, IVORY)),
        Some(band) => {
            about = about
                .child(text(&band.place, 24, IVORY))
                .child(label(&format!("{} · {}", tr(l, &band.method), places::offset_label(band.tz))));
            if !band.version.is_empty() {
                about = about.child(label(&format!("KlikBand {}", band.version)));
            }
        }
    }
    with_note(card().child(row(12).child(about).child(quiet(tr(l, "check"), "check").flex_shrink(0.0))), s, Spot::Band)
}

fn build() -> ui::Element {
    let s = state();
    let l = s.lang.as_str();
    let mut tabs = grid("1fr 1fr 1fr").padding(4).radius(16).bg(style::CARD);
    for (i, (tab, key)) in TABS.iter().enumerate() {
        tabs = tabs.child(style::tab(tr(l, key), &format!("tab:{}", i), *tab == s.tab));
    }
    let menu = match s.tab {
        Tab::Place => place_menu(&s),
        Tab::Clock => clock_menu(&s),
        Tab::Look => look_menu(&s),
    };
    column(14)
        .padding(16)
        .radius(22)
        .max_width(560)
        .bg(style::PAGE)
        .child(text("KlikBand", 26, IVORY))
        .child(rule())
        .child(band_card(&s))
        .child(tabs)
        .child(menu)
}

pub async fn render(element_id: &str) {
    let stale = {
        let mut s = state();
        s.root = Some(element_id.to_string());
        s.waiting.is_none() && unix_seconds().saturating_sub(s.answered_at) > FRESH_SECONDS
    };
    ui::render(element_id, build());
    // Asking the band takes a while, so the page shows first
    if stale {
        timer::set_timeout(100, "check").await;
    }
}

// The text of an input event: either the value itself or { "value": ... }
fn input_value(payload: &str) -> String {
    match serde_json::from_str::<Value>(payload) {
        Ok(Value::Object(map)) => map.get("value").and_then(Value::as_str).unwrap_or_default().to_string(),
        Ok(Value::String(text)) => text,
        _ => payload.to_string(),
    }
}

pub async fn on_ui_event(id: &str, event: Event, payload: &str) {
    match (id, event) {
        ("query", _) => state().query = input_value(payload),
        ("search", Event::Click) => search(),
        ("check", Event::Click) => check().await,
        ("send", Event::Click) => send().await,
        ("save", Event::Click) => save().await,
        ("clock", Event::Click) => set_clock().await,
        (id, Event::Click) => {
            if let Some((tab, _)) = id.strip_prefix("tab:").and_then(|i| i.parse().ok()).and_then(|i: usize| TABS.get(i)) {
                open(*tab).await;
            } else if let Some(i) = id.strip_prefix("pick:").and_then(|i| i.parse().ok()) {
                pick(i);
            } else if let Some(code) = id.strip_prefix("method:") {
                state().method = code.to_string();
                redraw();
            } else if let Some(code) = id.strip_prefix("band:") {
                state().twelve = Some(code == "12h");
                redraw();
            } else if let Some(code) = id.strip_prefix("asr:") {
                state().asr = code.to_string();
                redraw();
            } else if let Some((key, code)) = id.strip_prefix("set:").and_then(|rest| rest.split_once(':')) {
                let value = code.parse::<i64>().map(Value::from).unwrap_or_else(|_| Value::from(code));
                state().draft.insert(key.to_string(), value);
                redraw();
            }
        }
        _ => {}
    }
}

async fn open(tab: Tab) {
    let offset = clock::phone_offset().await;
    let opened = {
        let mut s = state();
        s.tab = tab;
        s.phone_offset = offset;
        s.opened += 1;
        // A note belongs to what was just done, unless an answer is still due
        if s.waiting.is_none() {
            s.note.clear();
        }
        s.opened
    };
    redraw();
    if tab == Tab::Clock {
        wait_a_minute(opened, TICKS).await;
    }
}

// Redraws the clock menu when the phone's minute changes
async fn wait_a_minute(opened: u32, left: u32) {
    if left > 0 {
        timer::set_timeout(60_000 - unix_ms() % 60_000 + 50, &format!("tick:{}:{}", opened, left - 1)).await;
    }
}

// Timers bring { "payload": <what they were set with> }
pub async fn on_timer(event_payload: &str) {
    let event: Value = serde_json::from_str(event_payload).unwrap_or_default();
    let payload = event.get("payload").and_then(Value::as_str).unwrap_or(event_payload);
    if payload == "check" {
        let waiting = state().waiting.is_some();
        if !waiting {
            check().await;
        }
    } else if let Some((opened, left)) = payload.strip_prefix("tick:").and_then(|rest| rest.split_once(':')) {
        let (opened, left) = (opened.parse().unwrap_or(0), left.parse().unwrap_or(0));
        let showing = {
            let s = state();
            s.tab == Tab::Clock && s.opened == opened
        };
        if showing {
            redraw();
            wait_a_minute(opened, left).await;
        }
    } else if let Some(message) = payload.strip_prefix("reply:").and_then(|n| n.parse::<u64>().ok()) {
        let (late, spot, text) = {
            let mut s = state();
            let late = s.waiting == Some(message);
            if late {
                s.waiting = None;
            }
            let mut text = tr(&s.lang, "noReply").to_string();
            if s.iphone {
                text = format!("{} {}", text, tr(&s.lang, "iphoneHint"));
            }
            (late, s.spot, text)
        };
        if late {
            note(spot, text);
        }
    }
}

fn search() {
    let (query, lang) = {
        let s = state();
        (s.query.trim().to_string(), s.lang.clone())
    };
    if query.is_empty() {
        return;
    }
    match places::search(&query, &lang) {
        Ok(results) => {
            let empty = results.is_empty();
            {
                let mut s = state();
                s.results = results;
                s.picked = None;
                s.spot = Spot::Search;
                s.note = if empty { tr(&lang, "none").into() } else { String::new() };
            }
            redraw();
        }
        Err(e) => search_failed(&lang, &e),
    }
}

fn search_failed(lang: &str, error: &str) {
    tracing::info!("search: {}", error);
    note(Spot::Search, tr(lang, "searchFailed").into());
}

fn pick(i: usize) {
    let (place, lang) = {
        let s = state();
        (s.results.get(i).cloned(), s.lang.clone())
    };
    let Some(place) = place else { return };
    if place.lat.abs() > MAX_LATITUDE {
        note(Spot::Search, tr(&lang, "polar").into());
        return;
    }
    match places::utc_offset(&place) {
        Ok(tz) => {
            {
                let mut s = state();
                s.method = places::suggested_method(&place.country_code).into();
                s.picked = Some((place, tz));
                s.results.clear();
                s.note.clear();
            }
            redraw();
        }
        Err(e) => search_failed(&lang, &e),
    }
}

fn problem_key(problem: band::Problem) -> &'static str {
    match problem {
        band::Problem::NoBand => "noBand",
        band::Problem::NotInstalled => "notInstalled",
        band::Problem::TooOld => "tooOld",
        band::Problem::SendFailed => "sendFailed",
    }
}

// Counts a message as waiting before it goes out, since the answer may come
// before the send returns
fn start_waiting(spot: Spot) -> (u64, String) {
    let (message, lang) = {
        let mut s = state();
        s.message += 1;
        s.waiting = Some(s.message);
        (s.message, s.lang.clone())
    };
    note(spot, tr(&lang, "waiting").into());
    (message, lang)
}

async fn finish_sending(spot: Spot, message: u64, lang: &str, result: Result<usize, band::Problem>) {
    match result {
        Ok(_) => {
            timer::set_timeout(REPLY_TIMEOUT_MS, &format!("reply:{}", message)).await;
        }
        Err(p) => {
            state().waiting = None;
            note(spot, tr(lang, problem_key(p)).into());
        }
    }
}

async fn check() {
    let (message, lang) = start_waiting(Spot::Band);
    let result = band::ask_state().await;
    finish_sending(Spot::Band, message, &lang, result).await;
}

async fn send() {
    let (picked, method, asr) = {
        let s = state();
        (s.picked.clone(), s.method.clone(), s.asr.clone())
    };
    let Some((place, tz)) = picked else { return };
    let (message, lang) = start_waiting(Spot::Place);
    let result = band::set_location(&place, tz, &method, &asr).await;
    finish_sending(Spot::Place, message, &lang, result).await;
}

// Needs no KlikBand on the band: AstroBox sends this to the band's system
async fn set_clock() {
    let offset = clock::phone_offset().await;
    let (lang, picked, twelve) = {
        let mut s = state();
        s.phone_offset = offset;
        (s.lang.clone(), s.picked.clone(), twelve(&s))
    };
    // The picked place's own zone keeps its daylight saving
    let zone = match picked {
        Some((place, tz)) if (tz * 60.0).round() as i32 == offset => Some(place.timezone),
        _ => clock::zone_name(offset),
    };
    let Some(zone) = zone else {
        note(Spot::Clock, tr(&lang, "clockZone").into());
        return;
    };
    if clock::set(unix_ms, offset, &zone, twelve).await == 0 {
        note(Spot::Clock, tr(&lang, "noBand").into());
        return;
    }
    if let Some(band) = &mut state().band {
        band.clock = Some(offset as f64 / 60.0);
    }
    note(Spot::Clock, format!("{} {}", tr(&lang, "clockSent"), prayer::clock(minutes_now(offset as i64))));
}

// Sends only what differs from the band's settings
async fn save() {
    let changes: Map<String, Value> = {
        let s = state();
        let Some(saved) = &s.settings else { return };
        s.draft.iter().filter(|(key, value)| saved.get(*key) != Some(*value)).map(|(k, v)| (k.clone(), v.clone())).collect()
    };
    if changes.is_empty() {
        return;
    }
    let (message, lang) = start_waiting(Spot::Settings);
    let result = band::set_settings(changes).await;
    finish_sending(Spot::Settings, message, &lang, result).await;
}

// A reply from KlikBand on the band
pub fn on_band_reply(payload: &str) {
    let Some(reply) = band::parse_reply(payload) else {
        tracing::info!("band reply not understood: {}", payload);
        return;
    };
    tracing::info!("band reply: {}", reply);
    let lang = {
        let mut s = state();
        s.waiting = None;
        s.answered_at = unix_seconds();
        s.lang.clone()
    };
    let ok = reply.get("ok").and_then(Value::as_bool).unwrap_or(false);
    match reply.get("type").and_then(Value::as_str) {
        Some("state") => {
            let place = reply.pointer("/place/name").and_then(Value::as_str).unwrap_or("?");
            let tz = reply.pointer("/place/tz").and_then(Value::as_f64).unwrap_or(0.0);
            let method = reply.get("method").and_then(Value::as_str).unwrap_or("");
            let version = reply.get("version").and_then(Value::as_str).unwrap_or("").to_string();
            let clock = reply.get("clockOffset").and_then(Value::as_f64);
            {
                let mut s = state();
                s.band = Some(OnBand { place: place.into(), tz, method: method.into(), version, clock });
                // A place being picked keeps the school chosen for it
                if let (None, Some(asr)) = (&s.picked, reply.get("asr").and_then(Value::as_str)) {
                    s.asr = asr.to_string();
                }
                set_settings(&mut s, reply.get("settings"), false);
                s.note.clear();
            }
            redraw();
        }
        Some("locationSaved") => {
            let name = reply.get("name").and_then(Value::as_str).unwrap_or("");
            if ok {
                // What the band now uses is what was sent, so no need to ask it again
                {
                    let mut s = state();
                    if let Some((_, tz)) = s.picked {
                        let method = s.method.clone();
                        let band = s.band.get_or_insert_default();
                        band.place = name.into();
                        band.tz = tz;
                        band.method = method;
                    }
                }
                note(Spot::Place, format!("{}: {}", tr(&lang, "saved"), name));
            } else {
                note(Spot::Place, tr(&lang, "refused").into());
            }
        }
        Some("settingsSaved") => {
            if ok {
                set_settings(&mut state(), reply.get("settings"), true);
                note(Spot::Settings, tr(&lang, "settingsSaved").into());
            } else {
                note(Spot::Settings, tr(&lang, "settingsRefused").into());
            }
        }
        _ => {}
    }
}

// Takes over the band's settings; changes made here but not sent stay, unless
// they have just been saved
fn set_settings(s: &mut State, settings: Option<&Value>, saved: bool) {
    let settings = settings.and_then(Value::as_object).cloned();
    let mut draft = settings.clone().unwrap_or_default();
    if let (false, Some(before)) = (saved, &s.settings) {
        for (key, value) in &s.draft {
            if before.get(key) != Some(value) && draft.contains_key(key) {
                draft.insert(key.clone(), value.clone());
            }
        }
    }
    s.settings = settings;
    s.draft = draft;
}

pub async fn load() {
    let language = psys_host::os::astrobox_language().await;
    let platform = psys_host::os::platform().await;
    set_host(&language, &platform);
    state().phone_offset = clock::phone_offset().await;
    tracing::info!("loaded, language {}, platform {}", language, platform);
}
