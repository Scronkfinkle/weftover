//! What a browser needs: a page to draw on, and files in and out.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use wasm_bindgen::prelude::*;

/// Work would be lost by leaving the page.
pub static DIRTY: AtomicBool = AtomicBool::new(false);

static BACK: AtomicBool = AtomicBool::new(false);

/// A file the person chose, waiting for the program to take it.
pub type Inbox = Rc<RefCell<Vec<(String, Vec<u8>)>>>;

pub fn start() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let ask = Closure::<dyn FnMut(_)>::new(|e: web_sys::BeforeUnloadEvent| {
        if DIRTY.load(Ordering::Relaxed) {
            e.prevent_default();
            e.set_return_value("unsaved");
        }
    });
    window.set_onbeforeunload(Some(ask.as_ref().unchecked_ref()));
    ask.forget();

    // One spare entry in the page's history, so Back reaches the program.
    stay();
    let back = Closure::<dyn FnMut(web_sys::PopStateEvent)>::new(|_| {
        BACK.store(true, Ordering::Relaxed);
        if let Some(ctx) = CONTEXT.with_borrow(|c| c.clone()) {
            ctx.request_repaint();
        }
    });
    window.set_onpopstate(Some(back.as_ref().unchecked_ref()));
    back.forget();

    wasm_bindgen_futures::spawn_local(async move {
        let document = window.document().expect("a page has a document");
        let canvas: web_sys::HtmlCanvasElement = document
            .get_element_by_id("weftover")
            .and_then(|e| e.dyn_into().ok())
            .expect("the page has a canvas");
        let result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| {
                    CONTEXT.with_borrow_mut(|c| *c = Some(cc.egui_ctx.clone()));
                    Ok(Box::new(crate::build(cc, None)))
                }),
            )
            .await;
        if let Some(e) = document.get_element_by_id("loading") {
            match result {
                Ok(()) => e.remove(),
                Err(_) => e.set_text_content(Some(
                    "Weftover could not start. It needs a browser with WebGL 2.",
                )),
            }
        }
    });
}

thread_local! {
    static CONTEXT: RefCell<Option<eframe::egui::Context>> = const { RefCell::new(None) };
}

fn history() -> Option<web_sys::History> {
    web_sys::window()?.history().ok()
}

fn stay() {
    if let Some(h) = history() {
        let _ = h.push_state_with_url(&JsValue::NULL, "", None);
    }
}

/// Whether the browser's Back was pressed since the last call.
pub fn went_back() -> bool {
    let went = BACK.swap(false, Ordering::Relaxed);
    if went {
        stay();
    }
    went
}

/// Goes back to wherever the person was before this page.
pub fn leave_page() {
    if let Some(h) = history() {
        let _ = h.go_with_delta(-2);
    }
}

pub fn set_title(title: &str) {
    if let Some(d) = web_sys::window().and_then(|w| w.document()) {
        d.set_title(title);
    }
}

/// Asks for a file. It arrives in the inbox later.
pub fn pick(inbox: Inbox, ctx: eframe::egui::Context) {
    let input = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.create_element("input").ok())
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok());
    let Some(input) = input else { return };
    input.set_type("file");
    input.set_accept(".wif");
    let chosen = input.clone();
    let done = Closure::once_into_js(move || {
        let Some(file) = chosen.files().and_then(|f| f.get(0)) else {
            return;
        };
        receive(file, inbox, ctx);
    });
    input.set_onchange(Some(done.unchecked_ref()));
    input.click();
}

/// Reads a chosen or dropped file into the inbox.
pub fn receive(file: web_sys::File, inbox: Inbox, ctx: eframe::egui::Context) {
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(data) = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await {
            let bytes = js_sys::Uint8Array::new(&data).to_vec();
            inbox.borrow_mut().push((file.name(), bytes));
            ctx.request_repaint();
        }
    });
}

/// Hands a file to the browser's downloads.
pub fn download(name: &str, bytes: &[u8]) -> Result<(), String> {
    let go = || -> Result<(), JsValue> {
        let document = web_sys::window()
            .and_then(|w| w.document())
            .ok_or(JsValue::NULL)?;
        let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
        let blob = web_sys::Blob::new_with_u8_array_sequence(&parts)?;
        let url = web_sys::Url::create_object_url_with_blob(&blob)?;
        let a: web_sys::HtmlAnchorElement = document.create_element("a")?.dyn_into()?;
        a.set_href(&url);
        a.set_download(name);
        a.click();
        // The download may not have started reading yet, so let it.
        let later = Closure::once_into_js(move || {
            let _ = web_sys::Url::revoke_object_url(&url);
        });
        if let Some(w) = web_sys::window() {
            w.set_timeout_with_callback_and_timeout_and_arguments_0(later.unchecked_ref(), 60_000)?;
        }
        Ok(())
    };
    go().map_err(|_| "The browser did not accept the download.".to_owned())
}
