//! Example give-af rule library (Rust, C ABI — mirrors include/gaf_plugin.h).
use std::ffi::{c_char, c_void, CStr};

pub const GAF_PASS: u32 = 0;
pub const GAF_DROP: u32 = 1;

#[repr(C)]
pub struct GafPlugin {
    pub name: *const c_char,
    pub on_flow_open: Option<unsafe extern "C" fn(*mut GafPlugin) -> *mut c_void>,
    pub on_flow_close: Option<unsafe extern "C" fn(*mut GafPlugin, *mut c_void)>,
    pub on_packet: unsafe extern "C" fn(
        *mut GafPlugin,
        *mut c_void,
        u32,
        u32,
        u8,
        *const u8,
        usize,
    ) -> u32,
}

struct Flow {
    count: u32,
}

/// Drop a flow after this many packets (example stateful rule).
const MAX_PACKETS_PER_FLOW: u32 = 10000;

unsafe extern "C" fn flow_open(_self: *mut GafPlugin) -> *mut c_void {
    Box::into_raw(Box::new(Flow { count: 0 })) as *mut c_void
}

unsafe extern "C" fn flow_close(_self: *mut GafPlugin, flow_ctx: *mut c_void) {
    if !flow_ctx.is_null() {
        drop(Box::from_raw(flow_ctx as *mut Flow));
    }
}

unsafe extern "C" fn on_packet(
    _self: *mut GafPlugin,
    flow_ctx: *mut c_void,
    _state: u32,
    _packet_id: u32,
    _direction: u8,
    _data: *const u8,
    _len: usize,
) -> u32 {
    if flow_ctx.is_null() {
        return GAF_PASS;
    }
    let f = &mut *(flow_ctx as *mut Flow);
    f.count += 1;
    if f.count > MAX_PACKETS_PER_FLOW {
        GAF_DROP
    } else {
        GAF_PASS
    }
}

static NAME: &[u8] = b"pktcount\0";

struct SyncPlugin(GafPlugin);
// The table is immutable after init; the C ABI contract requires the pointer
// to stay valid, which the static guarantees.
unsafe impl Sync for SyncPlugin {}

static PLUGIN: SyncPlugin = SyncPlugin(GafPlugin {
    name: NAME.as_ptr() as *const c_char,
    on_flow_open: Some(flow_open),
    on_flow_close: Some(flow_close),
    on_packet: on_packet,
});

#[no_mangle]
pub unsafe extern "C" fn gaf_plugin_init() -> *mut GafPlugin {
    &PLUGIN.0 as *const GafPlugin as *mut GafPlugin
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_passes_until_cap_then_drops() {
        let p = unsafe { gaf_plugin_init() };
        unsafe {
            let flow = (PLUGIN.0.on_flow_open.unwrap())(p);
            for _ in 0..MAX_PACKETS_PER_FLOW {
                assert_eq!((PLUGIN.0.on_packet)(p, flow, 0, 0, 0, std::ptr::null(), 0), GAF_PASS);
            }
            assert_eq!((PLUGIN.0.on_packet)(p, flow, 0, 0, 0, std::ptr::null(), 0), GAF_DROP);
            (PLUGIN.0.on_flow_close.unwrap())(p, flow);
        }
    }

    #[test]
    fn null_flow_always_passes() {
        let p = unsafe { gaf_plugin_init() };
        unsafe {
            for _ in 0..MAX_PACKETS_PER_FLOW + 5 {
                assert_eq!((PLUGIN.0.on_packet)(p, std::ptr::null_mut(), 0, 0, 0, std::ptr::null(), 0), GAF_PASS);
            }
        }
    }

    #[test]
    fn name_is_cstr() {
        unsafe {
            assert_eq!(CStr::from_ptr(PLUGIN.0.name).to_str().unwrap(), "pktcount");
        }
    }
}
