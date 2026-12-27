// The plugin page: what is on the band, a place search with today's times for
// the picked place, and KlikBand's settings.
use astrobox_ng_wit::astrobox::psys_host::{self, timer, ui_v3::{self as ui, ElementType, Event, FlexDirection}};
use serde_json::{Map, Value};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::band;
use crate::places::{self, MAX_LATITUDE, Place};
use crate::prayer;
use crate::text::tr;

const METHODS: [&str; 5] = ["kemenag", "jakim", "mwl", "ummalqura", "isna"];
const ASR: [&str; 2] = ["shafii", "hanafi"];

// The band's settings changed here (SETTINGS in src/common/phone.js) and their
// choices; hijriOffset, a number, comes after them
const CHOICES: [(&str, &[&str], &str); 4] = [
    ("language", &["id", "en", "zh"], "1fr 1fr 1fr"),
    ("clockFormat", &["24h", "12h"], "1fr 1fr"),
    ("clockTheme", &["green", "blue", "gold", "purple", "rose", "mono"], "1fr 1fr 1fr"),
    ("script", &["latin", "arabic"], "1fr 1fr"),
];

// KlikBand answers within a second or two of opening
const REPLY_TIMEOUT_MS: u64 = 8000;
// Opening the page asks the band again when the last answer is older than this
const FRESH_SECONDS: u64 = 60;

// Where a note belongs, so it shows beside the button that caused it
#[derive(Clone, Copy, Default, PartialEq)]
enum Spot {
    #[default]
    Band,
    Search,
    Place,
    Settings,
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
    band: String,
    // KlikBand's version and band clock from its last state reply
    band_version: String,
    band_clock: String,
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

fn unix_seconds() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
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

fn text(content: &str, size: u32, color: &str) -> ui::Element {
    ui::Element::new(ElementType::P, Some(content)).size(size).text_color(color)
}

fn button(label: &str, id: &str, primary: bool) -> ui::Element {
    ui::Element::new(ElementType::Button, Some(label))
        .padding(10)
        .radius(10)
        .bg(if primary { "#1fa77a" } else { "#2c2c2e" })
        .text_color("#ffffff")
        .on(Event::Click, id)
}

fn card() -> ui::Element {
    ui::Element::new(ElementType::Div, None)
        .flex()
        .flex_direction(FlexDirection::Column)
        .gap(8)
        .padding(14)
        .radius(14)
        .bg("#1c1c1e")
}

// Buttons in columns: a flex row does not wrap in AstroBox, so a fourth
// button would run out of the card
fn grid(columns: &str) -> ui::Element {
    ui::Element::new(ElementType::Grid, None).grid_template_columns(columns).gap(6)
}

fn with_note(parent: ui::Element, s: &State, spot: Spot) -> ui::Element {
    if s.note.is_empty() || s.spot != spot { parent } else { parent.child(text(&s.note, 14, "#ff9f0a")) }
}

// Today's times at the picked place, to compare with the local schedule
fn preview(s: &State, place: &Place, tz: f64) -> ui::Element {
    let l = s.lang.as_str();
    let days = (unix_seconds() as f64 + tz * 3600.0).div_euclid(86400.0) as i64;
    let hijri_offset = s.settings.as_ref().and_then(|v| v.get("hijriOffset")).and_then(Value::as_i64).unwrap_or(0);
    let settings = prayer::Settings { method: &s.method, hanafi: s.asr == "hanafi", hijri_offset, highland: place.highland() };
    let times = prayer::times(days, place.lat, place.lng, tz, &settings);
    let mut cells = grid("1fr 1fr 1fr");
    for (key, minutes) in ["fajr", "sunrise", "dhuhr", "asrTime", "maghrib", "isha"].iter().zip(times) {
        cells = cells.child(
            ui::Element::new(ElementType::Div, None)
                .flex()
                .flex_direction(FlexDirection::Column)
                .child(text(tr(l, key), 12, "#8e8e93"))
                .child(text(&prayer::clock(minutes), 17, "#ffffff")),
        );
    }
    let (year, month, day) = prayer::civil_date(days);
    ui::Element::new(ElementType::Div, None)
        .flex()
        .flex_direction(FlexDirection::Column)
        .gap(6)
        .child(text(&format!("{} · {:04}-{:02}-{:02}", tr(l, "preview"), year, month, day), 13, "#8e8e93"))
        .child(cells)
        .child(text(tr(l, "previewHint"), 12, "#8e8e93"))
}

fn place_card(s: &State, place: &Place, tz: f64) -> ui::Element {
    let l = s.lang.as_str();
    let mut methods = grid("1fr 1fr");
    for code in METHODS {
        methods = methods.child(button(tr(l, code), &format!("method:{}", code), *code == *s.method));
    }
    let mut asr = grid("1fr 1fr");
    for code in ASR {
        asr = asr.child(button(tr(l, code), &format!("asr:{}", code), *code == *s.asr));
    }
    let details = format!("{:.4}, {:.4} · {} · {}", place.lat, place.lng, place.timezone, places::offset_label(tz));
    card()
        .child(text(&place.label(), 18, "#ffffff"))
        .child(text(&details, 13, "#8e8e93"))
        .child(text(tr(l, "method"), 13, "#8e8e93"))
        .child(methods)
        .child(text(tr(l, "asr"), 13, "#8e8e93"))
        .child(asr)
        .child(preview(s, place, tz))
        .child(button(tr(l, "send"), "send", true))
}

fn settings_card(s: &State) -> ui::Element {
    let l = s.lang.as_str();
    let mut card = card().child(text(tr(l, "settings"), 18, "#ffffff"));
    let Some(saved) = &s.settings else {
        return card.child(text(tr(l, "settingsOld"), 14, "#8e8e93"));
    };
    for (key, codes, columns) in CHOICES {
        let current = s.draft.get(key).and_then(Value::as_str).unwrap_or_default();
        let mut row = grid(columns);
        for code in codes {
            row = row.child(button(tr(l, code), &format!("set:{}:{}", key, code), *code == current));
        }
        card = card.child(text(tr(l, key), 13, "#8e8e93")).child(row);
    }
    let offset = s.draft.get("hijriOffset").and_then(Value::as_i64).unwrap_or(0);
    let mut row = grid("1fr 1fr 1fr 1fr 1fr");
    for n in -2..=2 {
        let label = if n > 0 { format!("+{}", n) } else { n.to_string().replace('-', "−") };
        row = row.child(button(&label, &format!("set:hijriOffset:{}", n), n == offset));
    }
    card = card.child(text(tr(l, "hijriOffset"), 13, "#8e8e93")).child(row);
    if s.draft != *saved {
        card = card.child(button(tr(l, "save"), "save", true));
    }
    card
}

fn build() -> ui::Element {
    let s = state();
    let l = s.lang.as_str();

    let band_line = if s.band.is_empty() { tr(l, "unknown") } else { s.band.as_str() };
    let band_card = card()
        .child(text(tr(l, "onBand"), 13, "#8e8e93"))
        .child(text(band_line, 16, "#ffffff"))
        .child(button(tr(l, "check"), "check", false));

    let search_row = ui::Element::new(ElementType::Div, None)
        .flex()
        .gap(8)
        .child(
            ui::Element::new(ElementType::Input, None)
                // Left uncontrolled: a fixed value would undo every key press,
                // since the page is not redrawn while typing
                .prop("placeholder", tr(l, "placeholder"))
                .flex_grow(1.0)
                .on(Event::Input, "query")
                .on(Event::Change, "query"),
        )
        .child(button(tr(l, "search"), "search", true));

    let mut root = ui::Element::new(ElementType::Div, None)
        .flex()
        .flex_direction(FlexDirection::Column)
        .gap(12)
        .padding(16)
        .max_width(560)
        .child(text("KlikBand", 22, "#ffffff"))
        .child(text(tr(l, "subtitle"), 14, "#8e8e93"))
        .child(with_note(band_card, &s, Spot::Band))
        .child(search_row);
    root = with_note(root, &s, Spot::Search);

    for (i, place) in s.results.iter().enumerate() {
        let label = format!("{} · {}", place.label(), place.timezone);
        root = root.child(button(&label, &format!("pick:{}", i), false));
    }

    if let Some((place, tz)) = &s.picked {
        root = root.child(with_note(place_card(&s, place, *tz), &s, Spot::Place));
    }

    // Nothing is known of the band's settings before it has answered
    if !s.band.is_empty() {
        root = root.child(with_note(settings_card(&s), &s, Spot::Settings));
    }
    root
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
        (id, Event::Click) => {
            if let Some(i) = id.strip_prefix("pick:").and_then(|i| i.parse().ok()) {
                pick(i);
            } else if let Some(code) = id.strip_prefix("method:") {
                state().method = code.to_string();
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

// Timers bring { "payload": <what they were set with> }
pub async fn on_timer(event_payload: &str) {
    let event: Value = serde_json::from_str(event_payload).unwrap_or_default();
    let payload = event.get("payload").and_then(Value::as_str).unwrap_or(event_payload);
    if payload == "check" {
        let waiting = state().waiting.is_some();
        if !waiting {
            check().await;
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

fn band_line(lang: &str, name: &str, tz: f64, method: &str, version: &str, clock: &str) -> String {
    let mut line = format!("{} · {} · {}", name, places::offset_label(tz), tr(lang, method));
    if !version.is_empty() {
        line.push_str(&format!(" · KlikBand {}", version));
    }
    if !clock.is_empty() {
        line.push_str(&format!(" · {} {}", tr(lang, "clock"), clock));
    }
    line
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
            let clock = reply.get("clockOffset").and_then(Value::as_f64).map(places::offset_label).unwrap_or_default();
            {
                let mut s = state();
                s.band = band_line(&lang, place, tz, method, &version, &clock);
                s.band_version = version;
                s.band_clock = clock;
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
                        s.band = band_line(&lang, name, tz, &s.method, &s.band_version, &s.band_clock);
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
    tracing::info!("loaded, language {}, platform {}", language, platform);
}
