//! BC7 diffuse UV texture shaders for Areola (7 upper/nipple sheets) and Vulva Lips (5 lower-body sheets).

use std::sync::Mutex;

use crate::abi::WearAddonHost;

/// Per-character custom areola & nipple paint applied over upper-body / nipple BC7 sheets.
/// `size`: 0..=100 (maps 0.40x..=2.20x base radius); `opacity`: 0..=100; `tip`: 0..=100.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AreolaStyle {
    pub rgb: [u8; 3],
    pub size: u8,
    pub opacity: u8,
    pub tip: u8,
}

/// Per-character custom vulva lip coloration applied over female lower-body / vulva BC7 sheets.
/// `spread`: 0..=100 (maps 0.50x..=1.65x labia lip width); `opacity`: 0..=100; `inner`: 0..=100.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VulvaStyle {
    pub rgb: [u8; 3],
    pub spread: u8,
    pub opacity: u8,
    pub inner: u8,
}

/// Jason male upper-body sheet (`3_3:4827`).
pub const MALE_NIPPLE_HASH: u64 = 0xc170_4509_6fb4_34eb;

/// 6 female upper-body / nipple BC7 diffuse sheet hashes.
pub const FEMALE_NIPPLE_HASHES: [u64; 6] = [
    0x6121_0a63_220f_6879, // Lucia upper (1_3:2450)
    0x96f2_c7a5_94e9_a3e5, // Lucia nipples (1_3:3786)
    0x27d8_5c83_d558_37f1, // Mandy upper/nipples (1_3:988)
    0x5e25_4997_3f2e_4663, // Vicki upper/nipples (3_3:2369)
    0xd130_1a55_92bf_22b6, // Baelux/Roxy upper/nipples (2_3:5228)
    0x09a5_7311_ddde_c1fa, // Tan nipples (2_3:239)
];

/// All 7 nipple/upper-body BC7 diffuse sheet hashes (6 female + 1 male).
pub const NIPPLE_HASHES: [u64; 7] = [
    0x6121_0a63_220f_6879,
    0x96f2_c7a5_94e9_a3e5,
    0x27d8_5c83_d558_37f1,
    0x5e25_4997_3f2e_4663,
    0xd130_1a55_92bf_22b6,
    0x09a5_7311_ddde_c1fa,
    MALE_NIPPLE_HASH,
];

/// All 5 female lower-body / vulva BC7 diffuse sheet hashes.
pub const VULVA_HASHES: [u64; 5] = [
    0x6847_84bd_aaf9_dd3c, // Lucia lower/vulva (0_3:2740)
    0x613a_8007_2abe_54c4, // Mandy lower/vulva (0_3:2538)
    0x06c4_f867_d482_a5bf, // Vicki lower/vulva (3_3:141)
    0xcced_b4ae_4a2c_1a73, // Baelux/Roxy lower/vulva (3_3:5117)
    0xb5ff_6900_16fc_006b, // Tan lower/vulva (3_3:4542)
];

/// Shared female nipple UV0 centres on 512x1024 upper/nipple sheets (V down).
pub const NIPPLE_UV_L: [f32; 2] = [0.3745, 0.6695];
pub const NIPPLE_UV_R: [f32; 2] = [0.6200, 0.6695];
/// Jason male upper-body nipple UV0 centres on 512x1024 (`3_3:4827`).
pub const MALE_NIPPLE_UV_L: [f32; 2] = [0.3828, 0.6719];
pub const MALE_NIPPLE_UV_R: [f32; 2] = [0.6152, 0.6719];

pub const AREOLA_BASE_RU: f32 = 0.024;
pub const AREOLA_BASE_RV: f32 = 0.017;

/// Vertical UV band covering both female & male nipple centres at maximum areola scale (2.20x).
pub const AREOLA_V_MIN: f32 = 0.625;
pub const AREOLA_V_MAX: f32 = 0.720;

/// Vertical UV band covering both front vulva cleft (`0.056..0.130`) and mirrored underside labia (`0.169..0.223`).
pub const VULVA_V_MIN: f32 = 0.048;
pub const VULVA_V_MAX: f32 = 0.232;

static AREOLA_FEMALE: Mutex<Option<AreolaStyle>> = Mutex::new(None);
static AREOLA_MALE: Mutex<Option<AreolaStyle>> = Mutex::new(None);
static VULVA_ACTIVE: Mutex<Option<VulvaStyle>> = Mutex::new(None);

/// Penis skin tone (owner 12-18): the whole penis sheet is recoloured toward `rgb`, keeping its own shading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PenisStyle {
    pub rgb: [u8; 3],
    pub opacity: u8,
    pub brightness: u8,
    pub shading: u8,
}

static PENIS_ACTIVE: Mutex<Option<PenisStyle>> = Mutex::new(None);

/// Every penis colour sheet a card or saved look can wear (Jason's own tone and the game's other tones).
pub const PENIS_HASHES: [u64; 6] = [
    0xbce4_d91d_a236_89c7,
    0x0a5e_0ae4_e524_948b,
    0xd275_9993_9e20_342f,
    0x270a_1487_560e_55ce,
    0x3559_8434_4645_41b0,
    0x4642_4e1f_6976_5c64,
];

/// Recolours a penis sheet toward `style.rgb`: each texel keeps its luminance detail (relative to mid grey, scaled by
/// Shading), so creases and the head stay shaded; Brightness scales the result, Intensity blends it over the stock tone.
pub fn recolour_penis(rgba: &mut [[u8; 4]], style: PenisStyle) {
    if style.opacity == 0 {
        return;
    }
    let alpha = f32::from(style.opacity.min(100)) / 100.0;
    let bright = 0.70 + 0.60 * f32::from(style.brightness.min(100)) / 100.0;
    let shading = 2.0 * f32::from(style.shading.min(100)) / 100.0;
    let target = [f32::from(style.rgb[0]), f32::from(style.rgb[1]), f32::from(style.rgb[2])];
    for px in rgba.iter_mut() {
        let orig = rgb_of(px);
        let detail = (luma(orig).max(1.0) / 128.0).powf(shading).clamp(0.25, 2.0);
        let painted = [target[0] * bright * detail, target[1] * bright * detail, target[2] * bright * detail];
        let out = mix(orig, painted, alpha);
        for k in 0..3 {
            px[k] = out[k].round().clamp(0.0, 255.0) as u8;
        }
    }
}

pub extern "C" fn patch_penis_bc7(
    rgba_ptr: *mut u8,
    w: usize,
    h: usize,
    _y0: usize,
    _uv_w: usize,
    _uv_h: usize,
    _name_hash: u64,
    _user_data: usize,
) {
    if rgba_ptr.is_null() || w == 0 || h == 0 {
        return;
    }
    let style = *PENIS_ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(style) = style.filter(|s| s.opacity > 0) else { return };
    let rgba = unsafe { std::slice::from_raw_parts_mut(rgba_ptr.cast::<[u8; 4]>(), w * h) };
    recolour_penis(rgba, style);
}

/// Sets the penis tone and repaints its sheets when it changed.
pub fn set_penis(style: Option<PenisStyle>, host: Option<&WearAddonHost>) -> bool {
    let mut g = PENIS_ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
    if *g == style {
        return false;
    }
    *g = style;
    drop(g);
    if let Some(h) = host {
        for &hash in &PENIS_HASHES {
            let _ = (h.bump_bc7)(hash);
        }
    }
    true
}
/// The worn vulva shape (its variation) as Villain Wear last reported it; 0 = not reported (older Villain Wear).
static VULVA_SHAPE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
#[cfg(test)]
pub(crate) static TEST_SHADER_LOCK: Mutex<()> = Mutex::new(());

pub fn nipple_centres(name_hash: u64) -> ([f32; 2], [f32; 2]) {
    if name_hash == MALE_NIPPLE_HASH {
        (MALE_NIPPLE_UV_L, MALE_NIPPLE_UV_R)
    } else {
        (NIPPLE_UV_L, NIPPLE_UV_R)
    }
}

pub fn areola_radii(size: u8) -> (f32, f32) {
    let t = f32::from(size.min(100)) / 100.0;
    let scale = 0.40 + 1.80 * t;
    (AREOLA_BASE_RU * scale, AREOLA_BASE_RV * scale)
}

fn luma(c: [f32; 3]) -> f32 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}

fn ramp(x: f32, from: f32, to: f32) -> f32 {
    ((x - from) / (to - from)).clamp(0.0, 1.0)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

fn rgb_of(p: &[u8; 4]) -> [f32; 3] {
    [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])]
}

/// Paints seamless radial areola + raised nipple-tip pigment at both nipple UV0 centres.
#[allow(clippy::too_many_arguments)]
pub fn recolour_areola(
    rgba: &mut [[u8; 4]],
    w: usize,
    h: usize,
    y0: usize,
    uv_w: usize,
    uv_h: usize,
    centres: ([f32; 2], [f32; 2]),
    style: AreolaStyle,
) {
    if style.opacity == 0 || rgba.len() < w * h || w == 0 || h == 0 {
        return;
    }
    let (uv_l, uv_r) = centres;
    let (ru, rv) = areola_radii(style.size);
    let max_alpha = f32::from(style.opacity.min(100)) / 100.0;
    let tip_depth = (f32::from(style.tip.min(100)) / 100.0) * 0.30;
    let target = [f32::from(style.rgb[0]), f32::from(style.rgb[1]), f32::from(style.rgb[2])];
    let (uv_w, uv_h) = (uv_w.max(1) as f32, uv_h.max(1) as f32);

    let (mut ref_sum, mut ref_n) = (0.0f32, 0u32);
    for c in [uv_l, uv_r] {
        let sx = ((c[0] * uv_w) as usize).min(w.saturating_sub(1));
        let sy_abs = (c[1] * uv_h) as usize;
        if sy_abs >= y0 && sy_abs < y0 + h {
            ref_sum += luma(rgb_of(&rgba[(sy_abs - y0) * w + sx]));
            ref_n += 1;
        }
    }
    let skin_ref = if ref_n > 0 { (ref_sum / ref_n as f32).max(20.0) } else { 128.0 };

    for y in 0..h {
        let v = ((y0 + y) as f32 + 0.5) / uv_h;
        let dv = (v - uv_l[1]) / rv;
        if dv.abs() >= 1.05 {
            continue;
        }
        for x in 0..w {
            let u = (x as f32 + 0.5) / uv_w;
            let du_l = (u - uv_l[0]) / ru;
            let du_r = (u - uv_r[0]) / ru;
            let du = if du_l.abs() < du_r.abs() { du_l } else { du_r };
            if du.abs() >= 1.05 {
                continue;
            }
            let r = (du * du + dv * dv).sqrt();
            if r >= 1.05 {
                continue;
            }
            let edge = 1.0 - ramp(r, 0.58, 1.05);
            let smooth = edge * edge * (3.0 - 2.0 * edge);
            let w_blend = smooth * max_alpha;
            if w_blend <= 0.001 {
                continue;
            }
            let tip_w = (1.0 - ramp(r, 0.14, 0.42)) * tip_depth;
            let px = &mut rgba[y * w + x];
            let orig = rgb_of(px);
            let shade = (luma(orig) / skin_ref).clamp(0.65, 1.35);
            let tip_mul = 1.0 - tip_w;
            let painted = [
                target[0] * shade * tip_mul,
                target[1] * shade * tip_mul,
                target[2] * shade * tip_mul,
            ];
            let out = mix(orig, painted, w_blend);
            for k in 0..3 {
                px[k] = out[k].round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Paints custom vulva lip coloration across front cleft and mirrored underside labia strips.
pub fn recolour_vulva(
    rgba: &mut [[u8; 4]],
    w: usize,
    h: usize,
    y0: usize,
    uv_w: usize,
    uv_h: usize,
    style: VulvaStyle,
) {
    if style.opacity == 0 || rgba.len() < w * h || w == 0 || h == 0 {
        return;
    }
    let scale = 0.50 + 1.15 * (f32::from(style.spread.min(100)) / 100.0);
    let max_alpha = f32::from(style.opacity.min(100)) / 100.0;
    let inner_depth = (f32::from(style.inner.min(100)) / 100.0) * 0.34;
    let target = [f32::from(style.rgb[0]), f32::from(style.rgb[1]), f32::from(style.rgb[2])];
    let (uv_w, uv_h) = (uv_w.max(1) as f32, uv_h.max(1) as f32);

    let (mut ref_sum, mut ref_n) = (0.0f32, 0u32);
    for (su, sv) in [(0.455f32, 0.090f32), (0.545, 0.090), (0.5005, 0.094)] {
        let sx = ((su * uv_w) as usize).min(w.saturating_sub(1));
        let sy_abs = (sv * uv_h) as usize;
        if sy_abs >= y0 && sy_abs < y0 + h {
            ref_sum += luma(rgb_of(&rgba[(sy_abs - y0) * w + sx]));
            ref_n += 1;
        }
    }
    let skin_ref = if ref_n > 0 { (ref_sum / ref_n as f32).max(20.0) } else { 128.0 };

    let c_u = 0.5005f32;
    let c_v = 0.094f32;
    let c_ru = 0.013 * scale;
    let c_rv = 0.036f32;

    let u_v0 = 0.169f32;
    let u_v1 = 0.223f32;
    let u_hw = 0.011 * scale;

    for y in 0..h {
        let v = ((y0 + y) as f32 + 0.5) / uv_h;
        let in_front_v = ((v - c_v) / c_rv).abs() < 1.05;
        let in_under_v = v >= (u_v0 - 0.004) && v <= (u_v1 + 0.004);
        if !in_front_v && !in_under_v {
            continue;
        }
        let t_under = ((v - u_v0) / (u_v1 - u_v0)).clamp(0.0, 1.0);
        let u_mid_l = 0.047 - 0.027 * t_under;
        let under_v_fade =
            ramp(v, u_v0 - 0.004, u_v0 + 0.007) * (1.0 - ramp(v, u_v1 - 0.007, u_v1 + 0.004));

        for x in 0..w {
            let u = (x as f32 + 0.5) / uv_w;
            let mut outer_w = 0.0f32;
            let mut core_w = 0.0f32;

            if in_front_v {
                let du = (u - c_u) / c_ru;
                if du.abs() < 1.05 {
                    let dv = (v - c_v) / c_rv;
                    let r = (du * du + dv * dv).sqrt();
                    if r < 1.05 {
                        let edge = 1.0 - ramp(r, 0.52, 1.05);
                        outer_w = outer_w.max(edge * edge * (3.0 - 2.0 * edge));
                        let r_core = ((du / 0.45).powi(2) + (dv / 0.85).powi(2)).sqrt();
                        core_w = core_w.max(1.0 - ramp(r_core, 0.25, 1.0));
                    }
                }
            }

            if in_under_v && under_v_fade > 0.001 {
                let u_fold = u.min(1.0 - u);
                let du = (u_fold - u_mid_l).abs() / u_hw;
                if du < 1.05 {
                    let edge = 1.0 - ramp(du, 0.45, 1.05);
                    let w_u = edge * edge * (3.0 - 2.0 * edge) * under_v_fade;
                    outer_w = outer_w.max(w_u);
                    let c_u_w = (1.0 - ramp(du, 0.0, 0.55)) * under_v_fade;
                    core_w = core_w.max(c_u_w);
                }
            }

            let w_blend = outer_w * max_alpha;
            if w_blend <= 0.001 {
                continue;
            }
            let px = &mut rgba[y * w + x];
            let orig = rgb_of(px);
            let shade = (luma(orig) / skin_ref).clamp(0.65, 1.35);
            let inner_mul = 1.0 - core_w * inner_depth;
            let painted = [
                target[0] * shade * inner_mul,
                target[1] * shade * inner_mul,
                target[2] * shade * inner_mul,
            ];
            let out = mix(orig, painted, w_blend);
            for k in 0..3 {
                px[k] = out[k].round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

pub extern "C" fn patch_areola_bc7(
    rgba_ptr: *mut u8,
    w: usize,
    h: usize,
    y0: usize,
    uv_w: usize,
    uv_h: usize,
    name_hash: u64,
    _user_data: usize,
) {
    if rgba_ptr.is_null() || w == 0 || h == 0 {
        return;
    }
    let style = if name_hash == MALE_NIPPLE_HASH {
        *AREOLA_MALE.lock().unwrap_or_else(|e| e.into_inner())
    } else {
        *AREOLA_FEMALE.lock().unwrap_or_else(|e| e.into_inner())
    };
    let Some(style) = style.filter(|s| s.opacity > 0) else { return };
    let rgba = unsafe { std::slice::from_raw_parts_mut(rgba_ptr.cast::<[u8; 4]>(), w * h) };
    recolour_areola(rgba, w, h, y0, uv_w, uv_h, nipple_centres(name_hash), style);
}

pub extern "C" fn patch_vulva_bc7(
    rgba_ptr: *mut u8,
    w: usize,
    h: usize,
    y0: usize,
    uv_w: usize,
    uv_h: usize,
    _name_hash: u64,
    _user_data: usize,
) {
    if rgba_ptr.is_null() || w == 0 || h == 0 {
        return;
    }
    // The lip regions are measured on Shape A; Shapes B-D put their lips elsewhere on the same sheet, so painting
    // them there lands on bare skin (owner 12-18). Until their regions are measured, those shapes keep stock lips.
    if !paints_shape(VULVA_SHAPE.load(std::sync::atomic::Ordering::Relaxed)) {
        return;
    }
    let style = *VULVA_ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(style) = style.filter(|s| s.opacity > 0) else { return };
    let rgba = unsafe { std::slice::from_raw_parts_mut(rgba_ptr.cast::<[u8; 4]>(), w * h) };
    recolour_vulva(rgba, w, h, y0, uv_w, uv_h, style);
}

pub fn register_all(host: &WearAddonHost) {
    for &hash in &NIPPLE_HASHES {
        (host.register_bc7)(hash, AREOLA_V_MIN, AREOLA_V_MAX, patch_areola_bc7, 0);
    }
    for &hash in &PENIS_HASHES {
        (host.register_bc7)(hash, 0.0, 1.0, patch_penis_bc7, 0);
    }
    for &hash in &VULVA_HASHES {
        (host.register_bc7)(hash, VULVA_V_MIN, VULVA_V_MAX, patch_vulva_bc7, 0);
    }
}

pub fn set_areola_female(style: Option<AreolaStyle>, host: Option<&WearAddonHost>) -> bool {
    let mut g = AREOLA_FEMALE.lock().unwrap_or_else(|e| e.into_inner());
    if *g == style {
        return false;
    }
    *g = style;
    drop(g);
    if let Some(h) = host {
        for &hash in &FEMALE_NIPPLE_HASHES {
            let _ = (h.bump_bc7)(hash);
        }
    }
    true
}

pub fn set_areola_male(style: Option<AreolaStyle>, host: Option<&WearAddonHost>) -> bool {
    let mut g = AREOLA_MALE.lock().unwrap_or_else(|e| e.into_inner());
    if *g == style {
        return false;
    }
    *g = style;
    drop(g);
    if let Some(h) = host {
        let _ = (h.bump_bc7)(MALE_NIPPLE_HASH);
    }
    true
}

/// Whether the lip colour is painted for this worn shape (0 = unknown: an older Villain Wear, paint as before).
pub fn paints_shape(shape: u32) -> bool {
    shape == 0 || shape == crate::layers::DEFAULT_VAR
}

/// Records the worn vulva shape; repaints the sheets when that changes whether the lips are painted.
pub fn set_vulva_shape(shape: Option<u32>, host: Option<&WearAddonHost>) -> bool {
    let Some(shape) = shape else { return false };
    let old = VULVA_SHAPE.swap(shape, std::sync::atomic::Ordering::Relaxed);
    if old == shape || paints_shape(old) == paints_shape(shape) {
        return false;
    }
    if let Some(h) = host {
        for &hash in &VULVA_HASHES {
            let _ = (h.bump_bc7)(hash);
        }
    }
    true
}

pub fn set_vulva(style: Option<VulvaStyle>, host: Option<&WearAddonHost>) -> bool {
    let mut g = VULVA_ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
    if *g == style {
        return false;
    }
    *g = style;
    drop(g);
    if let Some(h) = host {
        for &hash in &VULVA_HASHES {
            let _ = (h.bump_bc7)(hash);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recolour_penis_moves_toward_the_tone_and_keeps_shading() {
        let mut px = vec![[200u8, 150, 130, 255], [100, 75, 65, 255]];
        recolour_penis(&mut px, PenisStyle { rgb: [0x60, 0x40, 0x30], opacity: 100, brightness: 50, shading: 50 });
        assert!(px[0][0] < 200 && px[0][0] > px[1][0], "darker tone, lighter texel stays lighter");
        let mut off = vec![[200u8, 150, 130, 255]];
        recolour_penis(&mut off, PenisStyle { rgb: [0, 0, 0], opacity: 0, brightness: 50, shading: 50 });
        assert_eq!(off[0], [200, 150, 130, 255], "intensity 0 leaves the stock tone");
    }

    #[test]
    fn recolour_areola_paints_both_centres_and_keeps_far_skin() {
        let (w, h) = (128, 256);
        let skin = [170, 130, 110, 255];
        let mut rgba = vec![skin; w * h];
        let style = AreolaStyle { rgb: [190, 90, 95], size: 50, opacity: 80, tip: 50 };
        recolour_areola(&mut rgba, w, h, 0, w, h, (NIPPLE_UV_L, NIPPLE_UV_R), style);
        let lx = (NIPPLE_UV_L[0] * w as f32) as usize;
        let rx = (NIPPLE_UV_R[0] * w as f32) as usize;
        let cy = (NIPPLE_UV_L[1] * h as f32) as usize;
        assert_ne!(rgba[cy * w + lx], skin, "left nipple centre painted");
        assert_ne!(rgba[cy * w + rx], skin, "right nipple centre painted");
        assert_eq!(rgba[10 * w + 10], skin, "far torso skin untouched");
    }

    #[test]
    fn recolour_vulva_tints_center_and_underside_islands_only() {
        let skin = [170, 130, 110, 255];
        let (w, h) = (128, 256);
        let mut px = vec![skin; w * h];
        let style = VulvaStyle { rgb: [190, 80, 95], spread: 50, opacity: 80, inner: 45 };
        recolour_vulva(&mut px, w, h, 0, w, h, style);
        let idx = |u: f32, v: f32| ((v * h as f32) as usize) * w + ((u * w as f32) as usize);
        assert_ne!(px[idx(0.5005, 0.094)], skin, "front center cleft should be tinted");
        assert_ne!(px[idx(0.034, 0.196)], skin, "left underside labia should be tinted");
        assert_ne!(px[idx(0.966, 0.196)], skin, "right underside labia should be tinted");
        assert_eq!(px[idx(0.35, 0.15)], skin, "surrounding thigh skin must stay untouched");
        assert_eq!(px[idx(0.50, 0.55)], skin, "lower leg skin must stay untouched");
    }

    #[test]
    fn patch_callbacks_respect_active_styles() {
        let _guard = TEST_SHADER_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (w, h) = (128, 256);
        let skin: [u8; 4] = [170, 130, 110, 255];
        let mut px = vec![skin; w * h];
        set_areola_female(None, None);
        patch_areola_bc7(px.as_mut_ptr().cast(), w, h, 0, w, h, FEMALE_NIPPLE_HASHES[0], 0);
        assert!(px.iter().all(|p| *p == skin));

        set_areola_female(Some(AreolaStyle { rgb: [200, 80, 90], size: 50, opacity: 80, tip: 40 }), None);
        patch_areola_bc7(px.as_mut_ptr().cast(), w, h, 0, w, h, FEMALE_NIPPLE_HASHES[0], 0);
        let lx = (NIPPLE_UV_L[0] * w as f32) as usize;
        let cy = (NIPPLE_UV_L[1] * h as f32) as usize;
        assert_ne!(px[cy * w + lx], skin);
        set_areola_female(None, None);
    }
}
