//! Areola & Vulva Lips customizer panels: 10 swatch presets each, per-model file persistence
//! (`villain-wear-areola.txt` / `villain-wear-vulva.txt`), and live BC7 GPU sync.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::abi::{
    PanelDesc, PanelTickOut, PanelValue, StrSlice, SwatchPreset, VIEW_PELVIS_CLOSE, VIEW_UPPER,
    WearAddonHost,
};
use crate::layers::{JASON_KEY, LUCIA_KEY};
use crate::shaders::{self, AreolaStyle, VulvaStyle};

pub const AREOLA_FILE: &str = "villain-wear-areola.txt";
pub const VULVA_FILE: &str = "villain-wear-vulva.txt";
pub const PENIS_FILE: &str = "villain-wear-penis.txt";
pub const PENIS_DEFAULT: PanelValue = PanelValue { rgb: [0xc0, 0x8c, 0x74], sliders: [80, 50, 50] };

/// Skin tones for the penis, light to dark (owner 12-18: one swatch row, the shape cards carry no tone).
pub static SKIN_PRESETS: [SwatchPreset; 10] = [
    SwatchPreset { name: StrSlice::from_str("Porcelain"), rgb: [0xf0, 0xd0, 0xbc] },
    SwatchPreset { name: StrSlice::from_str("Fair"), rgb: [0xe4, 0xbc, 0xa2] },
    SwatchPreset { name: StrSlice::from_str("Light"), rgb: [0xd8, 0xa8, 0x8c] },
    SwatchPreset { name: StrSlice::from_str("Warm Beige"), rgb: [0xc8, 0x96, 0x78] },
    SwatchPreset { name: StrSlice::from_str("Medium"), rgb: [0xb8, 0x84, 0x66] },
    SwatchPreset { name: StrSlice::from_str("Olive"), rgb: [0xa0, 0x76, 0x56] },
    SwatchPreset { name: StrSlice::from_str("Tan"), rgb: [0x8c, 0x62, 0x46] },
    SwatchPreset { name: StrSlice::from_str("Brown"), rgb: [0x70, 0x4c, 0x36] },
    SwatchPreset { name: StrSlice::from_str("Dark Brown"), rgb: [0x56, 0x3a, 0x2a] },
    SwatchPreset { name: StrSlice::from_str("Deep"), rgb: [0x3e, 0x2a, 0x20] },
];

pub const AREOLA_DEFAULT: PanelValue = PanelValue { rgb: [0xb4, 0x6c, 0x62], sliders: [45, 65, 40] };
pub const VULVA_DEFAULT: PanelValue = PanelValue { rgb: [0xbc, 0x6a, 0x6e], sliders: [50, 65, 45] };

/// One swatch list for both Areola and Vulva Lips, light to dark, so a tone picked for one matches the other (owner 12-18).
pub static TONE_PRESETS: [SwatchPreset; 10] = [
    SwatchPreset { name: StrSlice::from_str("Soft Pink"), rgb: [0xd6, 0x8e, 0x8a] },
    SwatchPreset { name: StrSlice::from_str("Peach"), rgb: [0xd4, 0x8c, 0x72] },
    SwatchPreset { name: StrSlice::from_str("Warm Coral"), rgb: [0xc8, 0x74, 0x66] },
    SwatchPreset { name: StrSlice::from_str("Rose"), rgb: [0xc4, 0x6e, 0x70] },
    SwatchPreset { name: StrSlice::from_str("Dusty Rose"), rgb: [0xb0, 0x6c, 0x68] },
    SwatchPreset { name: StrSlice::from_str("Mauve"), rgb: [0x9e, 0x5c, 0x6c] },
    SwatchPreset { name: StrSlice::from_str("Terracotta"), rgb: [0x96, 0x50, 0x42] },
    SwatchPreset { name: StrSlice::from_str("Berry"), rgb: [0x8a, 0x3a, 0x4e] },
    SwatchPreset { name: StrSlice::from_str("Cocoa"), rgb: [0x6e, 0x42, 0x34] },
    SwatchPreset { name: StrSlice::from_str("Espresso"), rgb: [0x4c, 0x2c, 0x24] },
];

static HOST: OnceLock<WearAddonHost> = OnceLock::new();
static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn init_host(host: WearAddonHost, data_dir: Option<PathBuf>) {
    let _ = HOST.set(host);
    if let Some(dir) = data_dir {
        let _ = DATA_DIR.set(dir);
    }
    configure_initial();
}

pub(crate) fn host_ref() -> Option<&'static WearAddonHost> {
    HOST.get()
}

pub(crate) fn log_line(msg: &str) {
    if let Some(h) = host_ref() {
        (h.log)(msg.as_ptr(), msg.len());
    }
}

fn beside(name: &str) -> Option<PathBuf> {
    DATA_DIR.get().map(|d| d.join(name))
}

fn to_areola_style(v: PanelValue) -> AreolaStyle {
    AreolaStyle { rgb: v.rgb, size: v.sliders[0], opacity: v.sliders[1], tip: v.sliders[2] }
}

fn to_penis_style(v: PanelValue) -> shaders::PenisStyle {
    shaders::PenisStyle { rgb: v.rgb, opacity: v.sliders[0], brightness: v.sliders[1], shading: v.sliders[2] }
}

pub fn parse_penis_book(text: &str) -> Vec<(u64, PanelValue)> {
    let mut out: Vec<(u64, PanelValue)> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('#').next().unwrap_or("").split_whitespace().collect();
        if f.len() < 3 || f[0] != "penis" {
            continue;
        }
        let model = match f[1].to_ascii_lowercase().as_str() {
            "jason" => Some(JASON_KEY),
            w => u64::from_str_radix(w.trim_start_matches("0x"), 16).ok().filter(|m| *m != 0),
        };
        let rgb = u32::from_str_radix(f[2], 16).ok().filter(|_| f[2].len() == 6);
        let s = |i: usize, d: u8| f.get(i).and_then(|s| s.parse::<u8>().ok()).unwrap_or(d).min(100);
        if let (Some(m), Some(v)) = (model, rgb) {
            out.retain(|e| e.0 != m);
            out.push((m, PanelValue { rgb: [(v >> 16) as u8, (v >> 8) as u8, v as u8], sliders: [s(3, 80), s(4, 50), s(5, 50)] }));
        }
    }
    out
}

pub fn format_penis_book(book: &[(u64, PanelValue)]) -> String {
    let mut out = String::from(
        "# Villain Wear penis skin tone per character model (texture override)\n\
         # format: penis <model key hex> <rrggbb> <intensity 0..100> <brightness 0..100> <shading 0..100>\n",
    );
    for (m, s) in book {
        let [r, g, b] = s.rgb;
        out.push_str(&format!("penis {m:016x} {r:02x}{g:02x}{b:02x} {} {} {}\n", s.sliders[0], s.sliders[1], s.sliders[2]));
    }
    out
}

fn read_penis_book() -> Vec<(u64, PanelValue)> {
    let Some(p) = beside(PENIS_FILE) else { return Vec::new() };
    std::fs::read_to_string(p).map(|t| parse_penis_book(&t)).unwrap_or_default()
}

fn write_penis_book(book: &[(u64, PanelValue)]) {
    let Some(p) = beside(PENIS_FILE) else { return };
    if let Err(e) = std::fs::write(&p, format_penis_book(book)) {
        log_line(&format!("penis_colour: {PENIS_FILE} not written ({e})"));
    }
}

fn to_vulva_style(v: PanelValue) -> VulvaStyle {
    VulvaStyle { rgb: v.rgb, spread: v.sliders[0], opacity: v.sliders[1], inner: v.sliders[2] }
}

// ------------------------------------------------------------------------------------------------ book parse / format

pub fn parse_areola_book(text: &str) -> Vec<(u64, PanelValue)> {
    let mut out: Vec<(u64, PanelValue)> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('#').next().unwrap_or("").split_whitespace().collect();
        if f.len() < 3 || f[0] != "areola" {
            continue;
        }
        let model = match f[1].to_ascii_lowercase().as_str() {
            "lucia" => Some(LUCIA_KEY),
            "jason" => Some(JASON_KEY),
            w => u64::from_str_radix(w.trim_start_matches("0x"), 16).ok().filter(|m| *m != 0),
        };
        let rgb = u32::from_str_radix(f[2], 16).ok().filter(|_| f[2].len() == 6);
        let size = f.get(3).and_then(|s| s.parse::<u8>().ok()).unwrap_or(45).min(100);
        let opacity = f.get(4).and_then(|s| s.parse::<u8>().ok()).unwrap_or(65).min(100);
        let tip = f.get(5).and_then(|s| s.parse::<u8>().ok()).unwrap_or(40).min(100);
        if let (Some(m), Some(v)) = (model, rgb) {
            let s = PanelValue {
                rgb: [(v >> 16) as u8, (v >> 8) as u8, v as u8],
                sliders: [size, opacity, tip],
            };
            out.retain(|e| e.0 != m);
            out.push((m, s));
        }
    }
    out
}

pub fn format_areola_book(book: &[(u64, PanelValue)]) -> String {
    let mut out = String::from(
        "# Villain Wear custom areola paint per character model (texture override)\n\
         # format: areola <model key hex> <rrggbb> <size 0..100> <opacity 0..100> <tip 0..100>\n",
    );
    for (m, s) in book {
        let [r, g, b] = s.rgb;
        out.push_str(&format!(
            "areola {m:016x} {r:02x}{g:02x}{b:02x} {} {} {}\n",
            s.sliders[0], s.sliders[1], s.sliders[2]
        ));
    }
    out
}

pub fn parse_vulva_book(text: &str) -> Vec<(u64, PanelValue)> {
    let mut out: Vec<(u64, PanelValue)> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('#').next().unwrap_or("").split_whitespace().collect();
        if f.len() < 3 || f[0] != "vulva" {
            continue;
        }
        let model = match f[1].to_ascii_lowercase().as_str() {
            "lucia" => Some(LUCIA_KEY),
            w => u64::from_str_radix(w.trim_start_matches("0x"), 16).ok().filter(|m| *m != 0),
        };
        let rgb = u32::from_str_radix(f[2], 16).ok().filter(|_| f[2].len() == 6);
        let spread = f.get(3).and_then(|s| s.parse::<u8>().ok()).unwrap_or(50).min(100);
        let opacity = f.get(4).and_then(|s| s.parse::<u8>().ok()).unwrap_or(65).min(100);
        let inner = f.get(5).and_then(|s| s.parse::<u8>().ok()).unwrap_or(45).min(100);
        if let (Some(m), Some(v)) = (model, rgb) {
            let s = PanelValue {
                rgb: [(v >> 16) as u8, (v >> 8) as u8, v as u8],
                sliders: [spread, opacity, inner],
            };
            out.retain(|e| e.0 != m);
            out.push((m, s));
        }
    }
    out
}

pub fn format_vulva_book(book: &[(u64, PanelValue)]) -> String {
    let mut out = String::from(
        "# Villain Wear custom vulva lip paint per character model (texture override)\n\
         # format: vulva <model key hex> <rrggbb> <spread 0..100> <opacity 0..100> <inner 0..100>\n",
    );
    for (m, s) in book {
        let [r, g, b] = s.rgb;
        out.push_str(&format!(
            "vulva {m:016x} {r:02x}{g:02x}{b:02x} {} {} {}\n",
            s.sliders[0], s.sliders[1], s.sliders[2]
        ));
    }
    out
}

fn entry_of(book: &[(u64, PanelValue)], model: u64) -> Option<PanelValue> {
    book.iter().find(|e| e.0 == model).map(|e| e.1)
}

fn read_areola_book() -> Vec<(u64, PanelValue)> {
    let Some(p) = beside(AREOLA_FILE) else { return Vec::new() };
    std::fs::read_to_string(p).map(|t| parse_areola_book(&t)).unwrap_or_default()
}

fn write_areola_book(book: &[(u64, PanelValue)]) {
    let Some(p) = beside(AREOLA_FILE) else { return };
    if let Err(e) = std::fs::write(&p, format_areola_book(book)) {
        log_line(&format!("areola_colour: {AREOLA_FILE} not written ({e})"));
    }
}

fn read_vulva_book() -> Vec<(u64, PanelValue)> {
    let Some(p) = beside(VULVA_FILE) else { return Vec::new() };
    std::fs::read_to_string(p).map(|t| parse_vulva_book(&t)).unwrap_or_default()
}

fn write_vulva_book(book: &[(u64, PanelValue)]) {
    let Some(p) = beside(VULVA_FILE) else { return };
    if let Err(e) = std::fs::write(&p, format_vulva_book(book)) {
        log_line(&format!("vulva_colour: {VULVA_FILE} not written ({e})"));
    }
}

fn configure_initial() {
    shaders::set_penis(entry_of(&read_penis_book(), JASON_KEY).map(to_penis_style), host_ref());
    let ar_book = read_areola_book();
    shaders::set_areola_female(entry_of(&ar_book, LUCIA_KEY).map(to_areola_style), host_ref());
    shaders::set_areola_male(entry_of(&ar_book, JASON_KEY).map(to_areola_style), host_ref());
    if !ar_book.is_empty() {
        log_line(&format!("areola_colour: {} saved styles", ar_book.len()));
    }

    let vu_book = read_vulva_book();
    shaders::set_vulva(entry_of(&vu_book, LUCIA_KEY).map(to_vulva_style), host_ref());
    if !vu_book.is_empty() {
        log_line(&format!("vulva_colour: {} saved styles", vu_book.len()));
    }
}

// ------------------------------------------------------------------------------------------------ Areola lifecycle

static AR_LAST_MODEL: AtomicU64 = AtomicU64::new(0);
static AR_LAST_LIVE_MODEL: AtomicU64 = AtomicU64::new(0);
static AR_LAST_EDITED_MODEL: AtomicU64 = AtomicU64::new(0);
static AR_SHOWN: Mutex<Option<PanelValue>> = Mutex::new(None);
static AR_LAST_AT: Mutex<Option<Instant>> = Mutex::new(None);

fn apply_areola(model: u64, val: Option<PanelValue>) {
    if model == JASON_KEY {
        shaders::set_areola_male(val.map(to_areola_style), host_ref());
    } else {
        shaders::set_areola_female(val.map(to_areola_style), host_ref());
    }
}

#[allow(clippy::not_unsafe_ptr_arg_deref, clippy::too_many_arguments)]
pub extern "C" fn areola_on_menu_tick(
    target_model: u64,
    is_female: bool,
    tex_enabled: bool,
    ui_has_value: bool,
    ui_value: PanelValue,
    ui_has_hover: bool,
    ui_hover: PanelValue,
    out: *mut PanelTickOut,
) {
    let available = target_model != 0 && (target_model == LUCIA_KEY || target_model == JASON_KEY || is_female);
    let mut res = PanelTickOut { available, ..PanelTickOut::default() };

    if target_model == 0 {
        AR_LAST_MODEL.store(0, Relaxed);
        if !out.is_null() {
            unsafe { out.write(res) };
        }
        return;
    }

    AR_LAST_EDITED_MODEL.store(target_model, Relaxed);
    let prev_model = AR_LAST_MODEL.swap(target_model, Relaxed);
    if target_model != prev_model {
        let loaded = if available { entry_of(&read_areola_book(), target_model) } else { None };
        res.sync_ui = true;
        res.loaded_has_value = loaded.is_some();
        res.loaded_value = loaded.unwrap_or_default();
        *AR_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = loaded;
        if tex_enabled {
            apply_areola(target_model, loaded);
        }
        if !out.is_null() {
            unsafe { out.write(res) };
        }
        return;
    }

    let want = if ui_has_hover {
        Some(ui_hover)
    } else if ui_has_value {
        Some(ui_value)
    } else {
        None
    };

    if tex_enabled && available {
        let shown = *AR_SHOWN.lock().unwrap_or_else(|e| e.into_inner());
        if want != shown {
            let throttle_ok = if let Ok(mut t) = AR_LAST_AT.lock() {
                if t.is_some_and(|at| at.elapsed() < Duration::from_millis(100)) {
                    false
                } else {
                    *t = Some(Instant::now());
                    true
                }
            } else {
                true
            };
            if throttle_ok {
                *AR_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = want;
                apply_areola(target_model, want);
            }
        }
    }

    if !out.is_null() {
        unsafe { out.write(res) };
    }
}

pub extern "C" fn areola_on_wear_save(model: u64, has_value: bool, value: PanelValue) {
    let model = if model != 0 {
        model
    } else {
        let m = AR_LAST_MODEL.load(Relaxed);
        if m != 0 { m } else { AR_LAST_EDITED_MODEL.load(Relaxed) }
    };
    if model == 0 {
        return;
    }
    let val = has_value.then_some(value);
    let mut book = read_areola_book();
    book.retain(|e| e.0 != model);
    if let Some(s) = val {
        book.push((model, s));
    }
    write_areola_book(&book);
    *AR_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = val;
    apply_areola(model, val);
}

pub extern "C" fn areola_on_menu_closed(player_model: u64) {
    AR_LAST_MODEL.store(0, Relaxed);
    AR_LAST_LIVE_MODEL.store(0, Relaxed);
    let book = read_areola_book();
    let lucia = entry_of(&book, LUCIA_KEY);
    let jason = entry_of(&book, JASON_KEY);
    shaders::set_areola_female(lucia.map(to_areola_style), host_ref());
    shaders::set_areola_male(jason.map(to_areola_style), host_ref());
    let shown = if player_model == JASON_KEY {
        jason
    } else if player_model != 0 && player_model != LUCIA_KEY {
        let s = entry_of(&book, player_model);
        if s.is_some() {
            apply_areola(player_model, s);
        }
        s
    } else {
        lucia
    };
    *AR_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = shown;
}

pub extern "C" fn areola_on_live_model_changed(player_model: u64, force_reset: bool) {
    if force_reset {
        AR_LAST_LIVE_MODEL.store(0, Relaxed);
    }
    if player_model == 0 {
        return;
    }
    if AR_LAST_LIVE_MODEL.swap(player_model, Relaxed) == player_model {
        return;
    }
    apply_areola(player_model, entry_of(&read_areola_book(), player_model));
}

// ------------------------------------------------------------------------------------------------ Vulva Lips lifecycle

static VU_LAST_MODEL: AtomicU64 = AtomicU64::new(0);
static VU_LAST_LIVE_MODEL: AtomicU64 = AtomicU64::new(0);
static VU_LAST_EDITED_MODEL: AtomicU64 = AtomicU64::new(0);
static VU_SHOWN: Mutex<Option<PanelValue>> = Mutex::new(None);
static VU_LAST_AT: Mutex<Option<Instant>> = Mutex::new(None);

fn apply_vulva(val: Option<PanelValue>) {
    shaders::set_vulva(val.map(to_vulva_style), host_ref());
}

#[allow(clippy::not_unsafe_ptr_arg_deref, clippy::too_many_arguments)]
pub extern "C" fn vulva_on_menu_tick(
    target_model: u64,
    is_female: bool,
    tex_enabled: bool,
    ui_has_value: bool,
    ui_value: PanelValue,
    ui_has_hover: bool,
    ui_hover: PanelValue,
    out: *mut PanelTickOut,
) {
    let available = target_model != 0 && is_female;
    let mut res = PanelTickOut { available, ..PanelTickOut::default() };

    if !available {
        VU_LAST_MODEL.store(0, Relaxed);
        if !out.is_null() {
            unsafe { out.write(res) };
        }
        return;
    }

    VU_LAST_EDITED_MODEL.store(target_model, Relaxed);
    let prev_model = VU_LAST_MODEL.swap(target_model, Relaxed);
    if target_model != prev_model {
        let loaded = entry_of(&read_vulva_book(), target_model);
        res.sync_ui = true;
        res.loaded_has_value = loaded.is_some();
        res.loaded_value = loaded.unwrap_or_default();
        *VU_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = loaded;
        if tex_enabled {
            apply_vulva(loaded);
        }
        if !out.is_null() {
            unsafe { out.write(res) };
        }
        return;
    }

    let want = if ui_has_hover {
        Some(ui_hover)
    } else if ui_has_value {
        Some(ui_value)
    } else {
        None
    };

    if tex_enabled {
        let shown = *VU_SHOWN.lock().unwrap_or_else(|e| e.into_inner());
        if want != shown {
            let throttle_ok = if let Ok(mut t) = VU_LAST_AT.lock() {
                if t.is_some_and(|at| at.elapsed() < Duration::from_millis(100)) {
                    false
                } else {
                    *t = Some(Instant::now());
                    true
                }
            } else {
                true
            };
            if throttle_ok {
                *VU_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = want;
                apply_vulva(want);
            }
        }
    }

    if !out.is_null() {
        unsafe { out.write(res) };
    }
}

pub extern "C" fn vulva_on_wear_save(model: u64, has_value: bool, value: PanelValue) {
    let model = if model != 0 {
        model
    } else {
        let m = VU_LAST_MODEL.load(Relaxed);
        if m != 0 { m } else { VU_LAST_EDITED_MODEL.load(Relaxed) }
    };
    if model == 0 || model == JASON_KEY {
        return;
    }
    let val = has_value.then_some(value);
    let mut book = read_vulva_book();
    book.retain(|e| e.0 != model);
    if let Some(s) = val {
        book.push((model, s));
    }
    write_vulva_book(&book);
    *VU_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = val;
    apply_vulva(val);
}

pub extern "C" fn vulva_on_menu_closed(player_model: u64) {
    VU_LAST_MODEL.store(0, Relaxed);
    VU_LAST_LIVE_MODEL.store(0, Relaxed);
    let book = read_vulva_book();
    let shown = if player_model != 0 && player_model != JASON_KEY {
        entry_of(&book, player_model).or_else(|| entry_of(&book, LUCIA_KEY))
    } else {
        entry_of(&book, LUCIA_KEY)
    };
    apply_vulva(shown);
    *VU_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = shown;
}

pub extern "C" fn vulva_on_live_model_changed(player_model: u64, force_reset: bool) {
    if force_reset {
        VU_LAST_LIVE_MODEL.store(0, Relaxed);
    }
    if player_model == 0 || player_model == JASON_KEY {
        return;
    }
    if VU_LAST_LIVE_MODEL.swap(player_model, Relaxed) == player_model {
        return;
    }
    apply_vulva(entry_of(&read_vulva_book(), player_model));
}

// ------------------------------------------------------------------------------------------------ Penis lifecycle

static PE_LAST_MODEL: AtomicU64 = AtomicU64::new(0);
static PE_SHOWN: Mutex<Option<PanelValue>> = Mutex::new(None);
static PE_LAST_AT: Mutex<Option<Instant>> = Mutex::new(None);

fn apply_penis(val: Option<PanelValue>) {
    shaders::set_penis(val.map(to_penis_style), host_ref());
}

#[allow(clippy::not_unsafe_ptr_arg_deref, clippy::too_many_arguments)]
pub extern "C" fn penis_on_menu_tick(
    target_model: u64,
    _is_female: bool,
    tex_enabled: bool,
    ui_has_value: bool,
    ui_value: PanelValue,
    ui_has_hover: bool,
    ui_hover: PanelValue,
    out: *mut PanelTickOut,
) {
    // the sheets are Jason's (and any male wearing them): the panel edits Jason's book entry
    let available = target_model == JASON_KEY;
    let mut res = PanelTickOut { available, ..PanelTickOut::default() };
    if !available {
        PE_LAST_MODEL.store(0, Relaxed);
        if !out.is_null() {
            unsafe { out.write(res) };
        }
        return;
    }

    if PE_LAST_MODEL.swap(target_model, Relaxed) != target_model {
        let loaded = entry_of(&read_penis_book(), target_model);
        res.sync_ui = true;
        res.loaded_has_value = loaded.is_some();
        res.loaded_value = loaded.unwrap_or_default();
        *PE_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = loaded;
        if tex_enabled {
            apply_penis(loaded);
        }
        if !out.is_null() {
            unsafe { out.write(res) };
        }
        return;
    }

    let want = if ui_has_hover { Some(ui_hover) } else if ui_has_value { Some(ui_value) } else { None };
    if tex_enabled {
        let shown = *PE_SHOWN.lock().unwrap_or_else(|e| e.into_inner());
        if want != shown {
            let throttle_ok = if let Ok(mut t) = PE_LAST_AT.lock() {
                if t.is_some_and(|at| at.elapsed() < Duration::from_millis(100)) {
                    false
                } else {
                    *t = Some(Instant::now());
                    true
                }
            } else {
                true
            };
            if throttle_ok {
                *PE_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = want;
                apply_penis(want);
            }
        }
    }

    if !out.is_null() {
        unsafe { out.write(res) };
    }
}

pub extern "C" fn penis_on_wear_save(model: u64, has_value: bool, value: PanelValue) {
    let model = if model != 0 { model } else { PE_LAST_MODEL.load(Relaxed) };
    if model != JASON_KEY {
        return;
    }
    let val = has_value.then_some(value);
    let mut book = read_penis_book();
    book.retain(|e| e.0 != model);
    if let Some(s) = val {
        book.push((model, s));
    }
    write_penis_book(&book);
    *PE_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = val;
    apply_penis(val);
}

pub extern "C" fn penis_on_menu_closed(_player_model: u64) {
    PE_LAST_MODEL.store(0, Relaxed);
    let shown = entry_of(&read_penis_book(), JASON_KEY);
    apply_penis(shown);
    *PE_SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = shown;
}

pub extern "C" fn penis_on_live_model_changed(_player_model: u64, _force_reset: bool) {}

pub fn penis_panel_desc() -> PanelDesc {
    PanelDesc {
        tab_name: StrSlice::from_str("NSFW"),
        chip_name: StrSlice::from_str("Penis Tone"),
        camera_view: VIEW_PELVIS_CLOSE,
        allow_male_opt_in: false,
        default_hue: 20.0,
        default_value: PENIS_DEFAULT,
        swatch_header: StrSlice::from_str("Skin Tone"),
        presets: SKIN_PRESETS.as_ptr(),
        presets_len: SKIN_PRESETS.len(),
        sliders: [StrSlice::from_str("Intensity"), StrSlice::from_str("Brightness"), StrSlice::from_str("Shading")],
        disabled_msg: StrSlice::from_str("Penis tone requires texture_override = on"),
        unavailable_msg: StrSlice::from_str("Penis tone is available on Jason"),
        active_label: StrSlice::from_str("Custom Penis Tone"),
        idle_hint: StrSlice::from_str("Pick a swatch, colour wheel, or slider to set the skin tone"),
        male_gate_label: StrSlice::EMPTY,
        on_menu_tick: penis_on_menu_tick,
        on_wear_save: penis_on_wear_save,
        on_menu_closed: penis_on_menu_closed,
        on_live_model_changed: penis_on_live_model_changed,
    }
}

// ------------------------------------------------------------------------------------------------ Panel descriptors

pub fn areola_panel_desc() -> PanelDesc {
    PanelDesc {
        tab_name: StrSlice::from_str("NSFW"),
        chip_name: StrSlice::from_str("Areola"),
        camera_view: VIEW_UPPER,
        allow_male_opt_in: true,
        default_hue: 10.0,
        default_value: AREOLA_DEFAULT,
        swatch_header: StrSlice::from_str("Areola Tone"),
        presets: TONE_PRESETS.as_ptr(),
        presets_len: TONE_PRESETS.len(),
        sliders: [
            StrSlice::from_str("Areola Size"),
            StrSlice::from_str("Intensity"),
            StrSlice::from_str("Tip Contrast"),
        ],
        disabled_msg: StrSlice::from_str("Areola customizer requires texture_override = on"),
        unavailable_msg: StrSlice::from_str("Areola customizer is available on female characters"),
        active_label: StrSlice::from_str("Custom Areola"),
        idle_hint: StrSlice::from_str("Pick a swatch, colour wheel, or slider to customize areola"),
        male_gate_label: StrSlice::from_str("Male Nipple Paint: OFF — Enable"),
        on_menu_tick: areola_on_menu_tick,
        on_wear_save: areola_on_wear_save,
        on_menu_closed: areola_on_menu_closed,
        on_live_model_changed: areola_on_live_model_changed,
    }
}

pub fn vulva_panel_desc() -> PanelDesc {
    PanelDesc {
        tab_name: StrSlice::from_str("NSFW"),
        chip_name: StrSlice::from_str("Vulva Lips"),
        camera_view: VIEW_PELVIS_CLOSE,
        allow_male_opt_in: false,
        default_hue: 355.0,
        default_value: VULVA_DEFAULT,
        swatch_header: StrSlice::from_str("Lip Tone"),
        presets: TONE_PRESETS.as_ptr(),
        presets_len: TONE_PRESETS.len(),
        sliders: [
            StrSlice::from_str("Lip Width"),
            StrSlice::from_str("Intensity"),
            StrSlice::from_str("Inner Depth"),
        ],
        disabled_msg: StrSlice::from_str("Vulva lip customizer requires texture_override = on"),
        unavailable_msg: StrSlice::from_str("Vulva lip customizer is available on female characters"),
        active_label: StrSlice::from_str("Custom Vulva Lips"),
        idle_hint: StrSlice::from_str("Pick a swatch, colour wheel, or slider to customize lip colour"),
        male_gate_label: StrSlice::EMPTY,
        on_menu_tick: vulva_on_menu_tick,
        on_wear_save: vulva_on_wear_save,
        on_menu_closed: vulva_on_menu_closed,
        on_live_model_changed: vulva_on_live_model_changed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn penis_book_roundtrips_and_panel_is_jason_only() {
        let v = PanelValue { rgb: [0x8c, 0x62, 0x46], sliders: [70, 40, 60] };
        assert_eq!(parse_penis_book(&format_penis_book(&[(JASON_KEY, v)])), vec![(JASON_KEY, v)]);
        let mut out = PanelTickOut::default();
        penis_on_menu_tick(JASON_KEY, false, false, false, PanelValue::default(), false, PanelValue::default(), &mut out);
        assert!(out.available);
        penis_on_menu_tick(LUCIA_KEY, true, false, false, PanelValue::default(), false, PanelValue::default(), &mut out);
        assert!(!out.available);
    }

    #[test]
    fn areola_and_vulva_books_roundtrip() {
        let a = PanelValue { rgb: [0xc4, 0x6e, 0x70], sliders: [60, 80, 50] };
        let atxt = format_areola_book(&[(LUCIA_KEY, a)]);
        assert_eq!(parse_areola_book(&atxt), vec![(LUCIA_KEY, a)]);

        let v = PanelValue { rgb: [0xd8, 0x8c, 0x8e], sliders: [55, 75, 45] };
        let vtxt = format_vulva_book(&[(LUCIA_KEY, v)]);
        assert_eq!(parse_vulva_book(&vtxt), vec![(LUCIA_KEY, v)]);
    }

    #[test]
    fn panel_availability_gates_male_vs_female() {
        let mut out = PanelTickOut::default();
        areola_on_menu_tick(LUCIA_KEY, true, false, false, PanelValue::default(), false, PanelValue::default(), &mut out);
        assert!(out.available);
        areola_on_menu_tick(JASON_KEY, false, false, false, PanelValue::default(), false, PanelValue::default(), &mut out);
        assert!(out.available, "Jason can opt-in to male nipple paint");
        areola_on_menu_tick(0x1234, false, false, false, PanelValue::default(), false, PanelValue::default(), &mut out);
        assert!(!out.available, "non-Jason male NPCs have no customizer");

        vulva_on_menu_tick(LUCIA_KEY, true, false, false, PanelValue::default(), false, PanelValue::default(), &mut out);
        assert!(out.available);
        vulva_on_menu_tick(JASON_KEY, false, false, false, PanelValue::default(), false, PanelValue::default(), &mut out);
        assert!(!out.available, "vulva panel is female-only");

        // Switching back after !available must resync UI (LAST_MODEL reset on !available)
        vulva_on_menu_tick(LUCIA_KEY, true, false, false, PanelValue::default(), false, PanelValue::default(), &mut out);
        assert!(out.available && out.sync_ui);

        penis_on_menu_tick(JASON_KEY, false, false, false, PanelValue::default(), false, PanelValue::default(), &mut out);
        assert!(out.available);
        penis_on_menu_tick(LUCIA_KEY, true, false, false, PanelValue::default(), false, PanelValue::default(), &mut out);
        assert!(!out.available);
        penis_on_menu_tick(JASON_KEY, false, false, true, PENIS_DEFAULT, false, PanelValue::default(), &mut out);
        assert!(out.available && out.sync_ui);
    }
}
