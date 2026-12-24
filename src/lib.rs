//! NSFWear — Standalone drop-in NSFW add-on mod for Villain Wear / PengVIn.
//!
//! Copyright (c) 2026 Villain (https://github.com/Villain-GH) — GPL-3.0-or-later.
//!
//! Install: from the PengVIn Launcher's Mods > Browse, or put a folder with `mod.toml` and `libnsfwear.so` into
//! PengVIn's mods folder. Remove it to return Villain Wear to 100% SFW.

pub mod abi;
pub mod customizers;
pub mod layers;
pub mod shaders;

use std::ffi::{CStr, c_char, c_void};
use std::path::PathBuf;

use crate::abi::{WEAR_ADDON_ABI_VERSION, WearAddonHost};

#[used]
pub static WEAR_NSFW_ATTRIBUTION: &[u8] =
    b"NSFWear (Villain Wear NSFW Add-on) - Copyright (c) 2026 Villain (https://github.com/Villain-GH) - GPL-3.0-or-later.\0";

/// Binary-compatible mirror of `pengvin_mod::Host` (PengVIn `pengvin_mod_v1` ABI).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Host {
    pub base: usize,
    pub image_size: u32,
    pub timestamp: u32,
    context: usize,
    _read: unsafe extern "C" fn(usize, *mut u8, usize) -> bool,
    log: unsafe extern "C" fn(usize, *const u8, usize),
    _show: unsafe extern "C" fn(usize, *const c_void),
}

impl Host {
    fn log(&self, line: &str) {
        // SAFETY: `self.log` is provided by `pengvin-loader` and copies `line` before returning.
        unsafe { (self.log)(self.context, line.as_ptr(), line.len()) };
    }
}

/// PengVIn native mod entry point (`pengvin_mod_v1`).
///
/// # Safety
/// Called once by `pengvin_loader::mods` during native mod initialization before title threads start.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pengvin_mod_v1(
    host: Host,
    _ini_path: *const c_char,
    _install: *mut c_void,
    _callbacks: *mut c_void,
) -> bool {
    host.log(concat!(
        "NSFWear ",
        env!("CARGO_PKG_VERSION"),
        " loaded — Villain Wear NSFW Add-on by Villain (https://github.com/Villain-GH)"
    ));
    true
}

/// Villain Wear extension entrypoint (`villain_wear_addon_v1`).
///
/// # Safety
/// Called by `villain-wear::addon_host` with a valid `WearAddonHost` pointer (ABI v1) and an
/// optional NUL-terminated `addon_dir` path.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn villain_wear_addon_v1(
    host_ptr: *const WearAddonHost,
    addon_dir: *const c_char,
) -> bool {
    if host_ptr.is_null() {
        return false;
    }
    let host = unsafe { *host_ptr };
    if host.version != WEAR_ADDON_ABI_VERSION {
        return false;
    }

    let data_dir = if !host.data_dir.is_null() {
        unsafe { CStr::from_ptr(host.data_dir) }
            .to_str()
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
    } else {
        None
    };

    let dir_display = if !addon_dir.is_null() {
        unsafe { CStr::from_ptr(addon_dir) }
            .to_str()
            .unwrap_or("-")
    } else {
        "-"
    };

    // 1. Store host handle + data dir and preload saved Areola / Vulva styles.
    customizers::init_host(host, data_dir);

    // 2. Register all 7 nipple + 5 vulva BC7 UV shader callbacks.
    shaders::register_all(&host);

    // 3. Register map-19 vulva dark-tint neutralization (#ffffff).
    (host.neutralize_material)(
        layers::VULVA_MAT_KEY,
        layers::VULVA_SHADERS.as_ptr(),
        layers::VULVA_SHADERS.len(),
    );

    // 4. Register the NSFW tab (categories, 20 layers + 2 presets, strip rules, gate, skin resolver).
    let tab = layers::tab_desc();
    (host.register_tab)(&tab);

    // 5. Register the Areola & Vulva Lips customizer panels.
    let areola_panel = customizers::areola_panel_desc();
    let _ = (host.register_panel)(&areola_panel);
    let vulva_panel = customizers::vulva_panel_desc();
    let _ = (host.register_panel)(&vulva_panel);
    let penis_panel = customizers::penis_panel_desc();
    let _ = (host.register_panel)(&penis_panel);

    let msg = format!(
        "NSFWear: registered NSFW tab (20 layers + 2 presets), 18 BC7 shaders, 3 customizers ({dir_display})"
    );
    (host.log)(msg.as_ptr(), msg.len());
    true
}

/// Villain Wear's worn-item update (`villain_wear_addon_worn_v1`): what the body on screen wears and the live skin
/// children, so the lip colour follows the worn vulva shape.
///
/// # Safety
/// `worn_ptr`/`live_ptr` point at `worn_len`/`live_len` valid entries for the duration of the call (or are null).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn villain_wear_addon_worn_v1(
    _model: u64,
    worn_ptr: *const u32,
    worn_len: usize,
    live_ptr: *const abi::LiveSkinEntry,
    live_len: usize,
) {
    let worn: &[u32] = if worn_ptr.is_null() { &[] } else { unsafe { std::slice::from_raw_parts(worn_ptr, worn_len) } };
    let live: &[abi::LiveSkinEntry] =
        if live_ptr.is_null() { &[] } else { unsafe { std::slice::from_raw_parts(live_ptr, live_len) } };
    shaders::set_vulva_shape(layers::worn_vulva_shape(worn, live), customizers::host_ref());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static RECORDED_BC7: Mutex<Vec<u64>> = Mutex::new(Vec::new());
    static RECORDED_NEUT: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static RECORDED_TABS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static RECORDED_PANELS: Mutex<Vec<String>> = Mutex::new(Vec::new());

    extern "C" fn mock_log(_ptr: *const u8, _len: usize) {}
    extern "C" fn mock_register_bc7(
        name_hash: u64,
        _v_min: f32,
        _v_max: f32,
        _patch: abi::Bc7PatchFn,
        _user_data: usize,
    ) {
        RECORDED_BC7.lock().unwrap().push(name_hash);
    }
    extern "C" fn mock_bump_bc7(_name_hash: u64) -> bool {
        true
    }
    extern "C" fn mock_neutralize(mat_key: u32, _shaders: *const u32, count: usize) {
        assert_eq!(count, 8);
        RECORDED_NEUT.lock().unwrap().push(mat_key);
    }
    extern "C" fn mock_register_tab(desc: *const abi::TabDesc) {
        let d = unsafe { &*desc };
        let name = unsafe { d.tab_name.as_str() }.to_string();
        assert_eq!(d.categories_len, 4);
        assert_eq!(d.items_len, 2 + layers::LAYERS.len());
        let items = unsafe { std::slice::from_raw_parts(d.items, d.items_len) };
        assert!(items.iter().all(|it| it.id != 0), "catalog must not contain blank id == 0 items");
        assert_eq!(d.hidden_strip_ids_len, 3);
        assert!(d.unlock_extra_anims);
        RECORDED_TABS.lock().unwrap().push(name);
    }
    extern "C" fn mock_register_panel(desc: *const abi::PanelDesc) -> usize {
        let d = unsafe { &*desc };
        let name = unsafe { d.chip_name.as_str() }.to_string();
        assert_eq!(d.presets_len, 10);
        let mut g = RECORDED_PANELS.lock().unwrap();
        g.push(name);
        g.len()
    }

    #[test]
    fn addon_v1_registers_all_components() {
        let _guard = shaders::TEST_SHADER_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let host = WearAddonHost {
            version: WEAR_ADDON_ABI_VERSION,
            data_dir: std::ptr::null(),
            log: mock_log,
            register_bc7: mock_register_bc7,
            bump_bc7: mock_bump_bc7,
            neutralize_material: mock_neutralize,
            register_tab: mock_register_tab,
            register_panel: mock_register_panel,
        };
        let ok = unsafe { villain_wear_addon_v1(&host, std::ptr::null()) };
        assert!(ok);
        assert_eq!(RECORDED_BC7.lock().unwrap().len(), 18);
        assert_eq!(*RECORDED_NEUT.lock().unwrap(), vec![layers::VULVA_MAT_KEY]);
        assert_eq!(*RECORDED_TABS.lock().unwrap(), vec!["NSFW".to_string()]);
        assert_eq!(
            *RECORDED_PANELS.lock().unwrap(),
            vec!["Areola".to_string(), "Vulva Lips".to_string(), "Penis Tone".to_string()]
        );
    }
}
