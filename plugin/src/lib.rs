// KlikBand for AstroBox: sends a place picked on the phone, and settings, to
// KlikBand on the band over interconnect, and sets the band's clock. Built for AstroBox plugin API level 3.
//
// AstroBox 2.2.0 never ran tasks handed to spawn() from a UI event, so event
// work runs to completion with block_on before the callback returns.
use astrobox_ng_wit::FutureReader;
use astrobox_ng_wit::astrobox::psys_host::ui_v3::Event;
use astrobox_ng_wit::exports::astrobox::psys_plugin::{
    event_v3::{self as event, EventType},
    lifecycle,
};

mod band;
mod clock;
mod logger;
mod places;
mod prayer;
mod style;
mod text;
mod view;

struct KlikBand;

// Rust 1.100's own _Exit imports wasi:cli/exit's exit-with-code, which
// AstroBox 2.2.7 on iPhone does not have, so the plugin would not install.
// A plugin never exits by itself; stopping with a trap is enough.
#[unsafe(no_mangle)]
extern "C" fn _Exit(_code: i32) -> ! {
    core::arch::wasm32::unreachable()
}

fn reply() -> FutureReader<String> {
    let (writer, reader) = astrobox_ng_wit::wit_future::new::<String>(String::new);
    astrobox_ng_wit::spawn(async move {
        let _ = writer.write(String::new()).await;
    });
    reader
}

fn finished() -> FutureReader<()> {
    let (writer, reader) = astrobox_ng_wit::wit_future::new::<()>(|| ());
    astrobox_ng_wit::spawn(async move {
        let _ = writer.write(()).await;
    });
    reader
}

impl event::Guest for KlikBand {
    fn on_event(event_type: EventType, event_payload: String) -> FutureReader<String> {
        if let EventType::InterconnectMessage = event_type {
            view::on_band_reply(&event_payload);
        } else if let EventType::Timer = event_type {
            astrobox_ng_wit::block_on(view::on_timer(&event_payload));
        }
        reply()
    }

    fn on_ui_event_v3(event_id: String, event: Event, event_payload: String) -> FutureReader<String> {
        astrobox_ng_wit::block_on(view::on_ui_event(&event_id, event, &event_payload));
        reply()
    }

    fn on_ui_render(element_id: String) -> FutureReader<()> {
        astrobox_ng_wit::block_on(view::render(&element_id));
        finished()
    }

    fn on_card_render(_card_id: String) -> FutureReader<()> {
        finished()
    }
}

impl lifecycle::Guest for KlikBand {
    fn on_load() {
        logger::init();
        astrobox_ng_wit::block_on(view::load());
    }
}

astrobox_ng_wit::export!(KlikBand);
