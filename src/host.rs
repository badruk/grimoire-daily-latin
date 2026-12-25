//! Grimoire's imports (`grimoire_kit`, `grimoire`) and the `Kit` they make.

use crate::kit::Kit;

mod kit_ffi {
    #[link(wasm_import_module = "grimoire_kit")]
    extern "C" {
        pub fn metric(id: i32) -> i32;
        pub fn text(x: i32, y: i32, w: i32, h: i32, ptr: i32, len: i32, role: i32, flags: i32) -> i32;
        pub fn measure_width(ptr: i32, len: i32, role: i32) -> i32;
        pub fn button(id: i32, x: i32, y: i32, w: i32, h: i32, lp: i32, ll: i32, ip: i32, il: i32, style: i32) -> i32;
        pub fn chip(id: i32, x: i32, y: i32, w: i32, h: i32, lp: i32, ll: i32, selected: i32) -> i32;
        pub fn divider(x: i32, y: i32, w: i32);
        pub fn pager(prev: i32, next: i32, x: i32, y: i32, w: i32, page: i32, pages: i32) -> i32;
        pub fn fill(x: i32, y: i32, w: i32, h: i32, gray: i32);
    }
}

mod host_ffi {
    #[link(wasm_import_module = "grimoire")]
    extern "C" {
        pub fn status(ptr: i32, len: i32);
        pub fn state_get(ptr: i32, cap: i32) -> i32;
        pub fn state_set(ptr: i32, len: i32);
        pub fn now() -> i64;
    }
}

fn ptr(s: &str) -> (i32, i32) {
    (s.as_ptr() as i32, s.len() as i32)
}

pub struct HostKit;

impl Kit for HostKit {
    fn metric(&mut self, id: i32) -> i32 {
        unsafe { kit_ffi::metric(id) }
    }
    fn text(&mut self, x: i32, y: i32, w: i32, h: i32, s: &str, role: i32, flags: i32) {
        let (p, l) = ptr(s);
        unsafe { kit_ffi::text(x, y, w, h, p, l, role, flags) };
    }
    fn measure_width(&mut self, s: &str, role: i32) -> i32 {
        let (p, l) = ptr(s);
        unsafe { kit_ffi::measure_width(p, l, role) }
    }
    fn button(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, label: &str, style: i32) {
        let (p, l) = ptr(label);
        unsafe { kit_ffi::button(id, x, y, w, h, p, l, 0, 0, style) };
    }
    fn chip(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, label: &str, selected: bool) {
        let (p, l) = ptr(label);
        unsafe { kit_ffi::chip(id, x, y, w, h, p, l, selected as i32) };
    }
    fn divider(&mut self, x: i32, y: i32, w: i32) {
        unsafe { kit_ffi::divider(x, y, w) }
    }
    fn pager(&mut self, prev: i32, next: i32, x: i32, y: i32, w: i32, page: i32, pages: i32) {
        unsafe { kit_ffi::pager(prev, next, x, y, w, page, pages) };
    }
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32) {
        unsafe { kit_ffi::fill(x, y, w, h, 0) }
    }
}

pub fn state_get() -> Vec<u8> {
    let mut buf = vec![0u8; 16];
    let n = unsafe { host_ffi::state_get(buf.as_mut_ptr() as i32, buf.len() as i32) };
    buf.truncate(n.max(0) as usize);
    buf
}

pub fn state_set(bytes: &[u8]) {
    unsafe { host_ffi::state_set(bytes.as_ptr() as i32, bytes.len() as i32) }
}

/// Unix time in seconds.
pub fn now() -> i64 {
    unsafe { host_ffi::now() }
}

pub fn status(s: &str) {
    let (p, l) = ptr(s);
    unsafe { host_ffi::status(p, l) }
}
