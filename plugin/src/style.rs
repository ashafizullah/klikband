// The page's look: the deep green, ivory and gold of the KlikBand watch faces.
// The page has its own background, so it reads the same in AstroBox's light
// and dark modes.
use astrobox_ng_wit::astrobox::psys_host::ui_v3::{ElementType, Event, FlexDirection};
pub use astrobox_ng_wit::astrobox::psys_host::ui_v3::Element;

pub const PAGE: &str = "#071f18";
pub const CARD: &str = "#0d2e24";
pub const WELL: &str = "#133c30";
pub const LINE: &str = "#20533f";
pub const IVORY: &str = "#f7efd9";
pub const MUTED: &str = "#a3bfb1";
pub const GOLD: &str = "#e6bd63";
const CHOSEN: &str = "#1b7657";
const CHOSEN_LINE: &str = "#5ed3a5";
const ON_GOLD: &str = "#1b1504";

pub fn text(content: &str, size: u32, color: &str) -> Element {
    Element::new(ElementType::P, Some(content)).size(size).text_color(color)
}

pub fn label(content: &str) -> Element {
    text(content, 13, MUTED)
}

pub fn column(gap: u32) -> Element {
    Element::new(ElementType::Div, None).flex().flex_direction(FlexDirection::Column).gap(gap)
}

pub fn row(gap: u32) -> Element {
    Element::new(ElementType::Div, None).flex().align_center().gap(gap)
}

// Buttons in columns: a flex row does not wrap in AstroBox, so a fourth
// button would run out of the card
pub fn grid(columns: &str) -> Element {
    Element::new(ElementType::Grid, None).grid_template_columns(columns).gap(8)
}

pub fn card() -> Element {
    column(12).padding(16).radius(18).bg(CARD).border(1, LINE)
}

fn button(label: &str, id: &str, bg: &str, color: &str, line: &str) -> Element {
    Element::new(ElementType::Button, Some(label))
        .padding(11)
        .radius(12)
        .size(15)
        .bg(bg)
        .text_color(color)
        .border(1, line)
        .on(Event::Click, id)
}

// The one thing to do in a menu
pub fn action(label: &str, id: &str) -> Element {
    button(label, id, GOLD, ON_GOLD, GOLD)
}

pub fn quiet(label: &str, id: &str) -> Element {
    button(label, id, WELL, IVORY, LINE)
}

pub fn choice(label: &str, id: &str, chosen: bool) -> Element {
    if chosen { button(label, id, CHOSEN, "#ffffff", CHOSEN_LINE) } else { quiet(label, id) }
}

// A clock theme, in its own colors
pub fn swatch(label: &str, id: &str, chosen: bool, accent: &str, bg: &str) -> Element {
    let label = if chosen { format!("✓ {}", label) } else { label.to_string() };
    button(&label, id, bg, accent, if chosen { accent } else { bg })
}

pub fn tab(label: &str, id: &str, open: bool) -> Element {
    if open { button(label, id, IVORY, PAGE, IVORY) } else { button(label, id, CARD, MUTED, CARD) }
}

// The gold rule of the Mihrab face
pub fn rule() -> Element {
    let line = || Element::new(ElementType::Div, None).height(1).flex_grow(1.0).bg(LINE);
    row(10).child(line()).child(text("✦", 12, GOLD)).child(line())
}
