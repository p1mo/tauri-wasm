mod probes;

use std::future::Future;
use std::pin::Pin;

use probes::Probe;
use sycamore::prelude::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    sycamore::render(App);
}

#[component]
fn App() -> View {
    let run_all = create_signal(0u32);
    let cards = probes::all()
        .iter()
        .map(|probe| card(*probe, run_all))
        .collect::<Vec<_>>();
    let run_safe = move |_| {
        run_all.set(run_all.get() + 1);
    };

    view! {
        div(class="app") {
            header(class="top") {
                div(class="top-row") {
                    div {
                        h1 { "tauri-wasm" }
                        p { "Every module, from a Sycamore window. Run a card, or run every call that will not open a dialog, launch a browser, move the window, or quit." }
                    }
                    button(class="run-safe", on:click=run_safe) { "Run safe" }
                }
            }
            div(class="grid") {
                (cards)
            }
        }
    }
}

fn card(probe: Probe, run_all: Signal<u32>) -> View {
    let output = create_signal(String::new());
    let name = probe.name;
    let devices = probe.devices;
    let note = probe.note;
    let call = probe.call;
    let run = move |_| spawn(output, call);
    create_effect(move || {
        if run_all.get() > 0 && probes::is_safe(name) {
            spawn(output, call);
        }
    });

    view! {
        article(class="card") {
            div(class="card-head") {
                h2 { (name) }
                button(on:click=run) { "Run" }
            }
            p(class="devices") { (devices) }
            p(class="note") { (note) }
            pre { (output) }
        }
    }
}

fn spawn(output: Signal<String>, call: fn() -> Pin<Box<dyn Future<Output = String>>>) {
    output.set("running…".into());
    wasm_bindgen_futures::spawn_local(async move {
        output.set(call().await);
    });
}