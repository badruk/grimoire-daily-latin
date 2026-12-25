//! Daily Latin: a Latin passage a day, to translate, for Grimoire.

pub mod data;
pub mod draw;
pub mod flow;
pub mod kit;
pub mod model;

#[cfg(target_arch = "wasm32")]
mod host;

/// The line the headless probe reads: `<source> <open part> <page>/<pages>`.
pub fn status_line(m: &model::Model) -> String {
    let open = m.open.map_or("closed".to_string(), |p| format!("{p:?}").to_lowercase());
    format!("{} {open} {}/{}", data::of_day(m.topic, m.level, m.day()).source, m.page + 1, m.pages)
}

#[cfg(target_arch = "wasm32")]
mod app {
    use crate::draw::{draw, Cache};
    use crate::host::{self, HostKit};
    use crate::model::{Model, STATE_LEN};

    const TAP: i32 = 1;
    const PRESS: i32 = 2;

    struct App {
        model: Model,
        cache: Cache,
        saved: [u8; STATE_LEN],
    }

    static mut APP: Option<App> = None;

    fn app() -> &'static mut App {
        // Single-threaded: the host calls one export at a time.
        unsafe {
            (*core::ptr::addr_of_mut!(APP)).get_or_insert_with(|| {
                let model = Model::new(&host::state_get());
                App { saved: model.state(), model, cache: Cache::default() }
            })
        }
    }

    #[no_mangle]
    pub extern "C" fn widget_draw(width: i32, height: i32, _scale_milli: i32) {
        let a = app();
        a.model.set_today(host::now().div_euclid(86_400));
        draw(&mut HostKit, &mut a.cache, &mut a.model, width, height);
        host::status(&crate::status_line(&a.model));
    }

    fn tap(id: i32) -> bool {
        let a = app();
        let changed = a.model.tap(id);
        if a.model.state() != a.saved {
            a.saved = a.model.state();
            host::state_set(&a.saved);
        }
        changed
    }

    #[no_mangle]
    pub extern "C" fn widget_tap(hit_id: i32) {
        tap(hit_id);
    }

    #[no_mangle]
    pub extern "C" fn kit_event(kind: i32, id: i32, _a: i32, _b: i32, _c: i32) -> i32 {
        match kind {
            // a pen held past the long-press time on e-ink is still a tap
            TAP | PRESS => tap(id) as i32,
            _ => 0,
        }
    }
}
