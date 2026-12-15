//! C-ABI contract (`version = 1`) between PengVIn's `villain-wear::addon_host` and external
//! Villain Wear extension mods exporting `villain_wear_addon_v1`.
//!
//! Keep this file byte-for-byte identical to `villain-wear/src/addon_host.rs`'s ABI types.

use std::ffi::{c_char, c_void};

pub const WEAR_ADDON_ABI_VERSION: u32 = 1;

pub const GENDER_ANY: u8 = 0;
pub const GENDER_FEMALE: u8 = 1;
pub const GENDER_MALE: u8 = 2;

pub const VIEW_NONE: u8 = 255;
pub const VIEW_WHOLE: u8 = 0;
pub const VIEW_UPPER: u8 = 1;
pub const VIEW_PELVIS_CLOSE: u8 = 14;

pub const SKIN_ACTION_UNCHANGED: u8 = 0;
pub const SKIN_ACTION_REWRITE: u8 = 1;
pub const SKIN_ACTION_CHILD: u8 = 2;

/// Borrowed UTF-8 string slice across the C ABI (not NUL-terminated).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct StrSlice {
    pub ptr: *const u8,
    pub len: usize,
}

// SAFETY: Static string slices referenced by `StrSlice` are immutable UTF-8 byte arrays.
unsafe impl Send for StrSlice {}
unsafe impl Sync for StrSlice {}

impl StrSlice {
    pub const EMPTY: Self = Self { ptr: std::ptr::null(), len: 0 };

    pub const fn from_str(s: &'static str) -> Self {
        Self { ptr: s.as_ptr(), len: s.len() }
    }

    /// # Safety
    /// Caller must ensure `self.ptr` is valid for `self.len` UTF-8 bytes for lifetime `'a`.
    pub unsafe fn as_str<'a>(self) -> &'a str {
        if self.ptr.is_null() || self.len == 0 {
            return "";
        }
        let bytes = unsafe { std::slice::from_raw_parts(self.ptr, self.len) };
        std::str::from_utf8(bytes).unwrap_or("")
    }
}

/// CPU BC7 texel patch callback invoked by `pengvin-gpu` on decoded RGBA8 rows `y0..y0 + h`.
/// `rgba_ptr` points to `w * h * 4` bytes (`[u8; 4]` per texel).
pub type Bc7PatchFn = extern "C" fn(
    rgba_ptr: *mut u8,
    w: usize,
    h: usize,
    y0: usize,
    uv_w: usize,
    uv_h: usize,
    name_hash: u64,
    user_data: usize,
);

/// One category chip registered by an extension tab.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CategoryDesc {
    /// Catalog category name (e.g. `"NSFW Upper Body"`).
    pub name: StrSlice,
    /// Short chip label shown in the tab's category bar (e.g. `"Upper body"`).
    pub chip_label: StrSlice,
    /// Camera framing code (`VIEW_WHOLE`, `VIEW_UPPER`, `VIEW_PELVIS_CLOSE`, or `VIEW_NONE`).
    pub view: u8,
}

/// One catalog item or whole-body preset registered by an extension tab.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ItemDesc {
    pub id: u32,
    /// `GENDER_ANY` (0), `GENDER_FEMALE` (1), or `GENDER_MALE` (2).
    pub gender: u8,
    /// Index into `TabDesc::categories`.
    pub category_index: u8,
    /// True if worn by default for this body.
    pub own_default: bool,
    /// True if this item is a virtual whole-body preset rather than a game item.
    pub is_preset: bool,
    pub name: StrSlice,
    /// Empty slice if no variant label.
    pub variant: StrSlice,
    /// Drawable name (empty for presets).
    pub drawable: StrSlice,
}

/// Target ped's live `(colour, normal, h4c)` skin texture hashes (`colour == 0` means absent).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkinTextures {
    pub colour: u64,
    pub normal: u64,
    pub h4c: u64,
}

/// Resolution plan for one `(item, var)` pair returned by `ResolveSkinItemFn`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkinResolution {
    /// `SKIN_ACTION_UNCHANGED` (0), `SKIN_ACTION_REWRITE` (1), or `SKIN_ACTION_CHILD` (2).
    pub action: u8,
    /// When `action == SKIN_ACTION_CHILD`: if true and the synthetic child is not yet live,
    /// rewrite `(item, var)` to `(base, fallback_var)` so virtual/NPC IDs never reach the game.
    pub force_base: bool,
    pub base: u32,
    pub var: u32,
    pub fallback_var: u32,
    pub drawable: u64,
    pub colour: u64,
    pub normal: u64,
    pub h4c: u64,
}

/// Snapshot of one live synthetic skin child held by `villain-wear::add_items_logic`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveSkinEntry {
    pub base: u32,
    pub var: u32,
    pub drawable: u64,
    pub colour: u64,
    pub normal: u64,
    pub h4c: u64,
    /// `0` if refused / not allocated, otherwise the live synthetic child item ID.
    pub child_id: u32,
}

/// Target eligibility gate. Returns `true` when allowed; when `false`, writes an optional
/// static UTF-8 refusal message into `*out_reason`.
pub type GateFn = extern "C" fn(
    model: u64,
    name_ptr: *const u8,
    name_len: usize,
    worn_ptr: *const u32,
    worn_len: usize,
    out_reason: *mut StrSlice,
) -> bool;

/// Returns `true` when `id` is a whole-body preset owned by this extension.
pub type IsPresetFn = extern "C" fn(id: u32) -> bool;

/// Returns `true` when `id` is an extension-managed body-layer item that must never be
/// auto-hidden (`dropped.rs`) or fast-pathed through single-piece dress (`probe_logic.rs`).
pub type IsProtectedItemFn = extern "C" fn(id: u32) -> bool;

/// Maps a virtual or NPC-table extension item ID to its real main-table metaped anchor ID.
pub type FitAnchorFn = extern "C" fn(id: u32) -> u32;

/// Host callback supplied to `PresetLookFn` to resolve a base item's category name.
/// Writes UTF-8 bytes into `out_buf[..out_cap]` and returns byte length (`0` if uncategorized).
pub type CatLookupFn = extern "C" fn(
    ctx: *mut c_void,
    item: u32,
    out_buf: *mut u8,
    out_cap: usize,
) -> usize;

/// Composes a whole-body preset look over `base[..base_len]`. Returns `true` if `preset` belongs
/// to this extension and filled `out_look` / `out_stripped`.
pub type PresetLookFn = extern "C" fn(
    preset: u32,
    body: u8,
    base_ptr: *const u32,
    base_len: usize,
    cat_ctx: *mut c_void,
    cat_lookup: CatLookupFn,
    out_look: *mut u32,
    out_look_cap: usize,
    out_look_len: *mut usize,
    out_stripped: *mut u32,
    out_stripped_cap: usize,
    out_stripped_len: *mut usize,
) -> bool;

/// Returns `true` if items in category `cat` should be stripped while this extension's tab is open.
pub type TabStripCatFn = extern "C" fn(cat_ptr: *const u8, cat_len: usize) -> bool;

/// Returns `true` if an item in `worn_cat` should be stripped while previewing `preview_cat`.
pub type PreviewStripCatFn = extern "C" fn(
    preview_cat_ptr: *const u8,
    preview_cat_len: usize,
    worn_cat_ptr: *const u8,
    worn_cat_len: usize,
) -> bool;

/// Returns camera view code (`VIEW_WHOLE`, `VIEW_UPPER`, `VIEW_PELVIS_CLOSE`, or `VIEW_NONE`)
/// for a category or chip owned by this extension.
pub type CategoryViewFn = extern "C" fn(cat_ptr: *const u8, cat_len: usize) -> u8;

/// Resolves an extension item `(item, var)` into a direct rewrite or synthetic skin child spec.
/// Returns `true` if handled (`out` written).
pub type ResolveSkinItemFn = extern "C" fn(
    item: u32,
    var: u32,
    lower_skin: SkinTextures,
    upper_skin: SkinTextures,
    out: *mut SkinResolution,
) -> bool;

/// Returns `true` when `worn[..worn_len]` satisfies `item` via a live synthetic skin child or
/// resolved virtual base.
pub type WornSatisfiesItemFn = extern "C" fn(
    worn_ptr: *const u32,
    worn_len: usize,
    item: u32,
    live_skins_ptr: *const LiveSkinEntry,
    live_skins_len: usize,
) -> bool;

/// Returns `true` when `id` should be hidden while covered by upper or lower clothing.
pub type HideUnderClothesFn = extern "C" fn(id: u32, has_upper: bool, has_lower: bool) -> bool;

/// Full descriptor passed to `WearAddonHost::register_tab`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TabDesc {
    pub tab_name: StrSlice,
    pub settings_toggle_label: StrSlice,
    pub settings_toggle_desc: StrSlice,
    pub model_browser_section: StrSlice,
    pub model_browser_button: StrSlice,
    pub categories: *const CategoryDesc,
    pub categories_len: usize,
    pub items: *const ItemDesc,
    pub items_len: usize,
    pub hidden_strip_ids: *const u32,
    pub hidden_strip_ids_len: usize,
    pub hidden_strip_cat: StrSlice,
    pub unlock_extra_anims: bool,
    pub gate: GateFn,
    pub is_preset: IsPresetFn,
    pub is_protected_item: IsProtectedItemFn,
    pub fit_anchor: FitAnchorFn,
    pub preset_look: PresetLookFn,
    pub tab_strip_cat: TabStripCatFn,
    pub preview_strip_cat: PreviewStripCatFn,
    pub category_view: CategoryViewFn,
    pub resolve_skin_item: ResolveSkinItemFn,
    pub worn_satisfies_item: WornSatisfiesItemFn,
    pub hide_under_clothes: HideUnderClothesFn,
}

/// One colour swatch preset in an extension customizer panel.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SwatchPreset {
    pub name: StrSlice,
    pub rgb: [u8; 3],
}

/// RGB colour + 3 percentage sliders (`0..=100`) shared between UI and extension customizer.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelValue {
    pub rgb: [u8; 3],
    pub sliders: [u8; 3],
}

/// Output from `PanelMenuTickFn` telling the host UI whether this panel is available for the
/// current target and whether it should synchronize its UI value from disk.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelTickOut {
    pub available: bool,
    pub sync_ui: bool,
    pub loaded_has_value: bool,
    pub loaded_value: PanelValue,
}

pub type PanelMenuTickFn = extern "C" fn(
    target_model: u64,
    is_female: bool,
    tex_enabled: bool,
    ui_has_value: bool,
    ui_value: PanelValue,
    ui_has_hover: bool,
    ui_hover: PanelValue,
    out: *mut PanelTickOut,
);

pub type PanelWearSaveFn = extern "C" fn(
    model: u64,
    has_value: bool,
    value: PanelValue,
);

pub type PanelMenuClosedFn = extern "C" fn(player_model: u64);

pub type PanelLiveModelChangedFn = extern "C" fn(player_model: u64, force_reset: bool);

/// Descriptor passed to `WearAddonHost::register_panel` for an RGB + 3-slider customizer chip.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PanelDesc {
    pub tab_name: StrSlice,
    pub chip_name: StrSlice,
    pub camera_view: u8,
    pub allow_male_opt_in: bool,
    pub default_hue: f32,
    pub default_value: PanelValue,
    pub swatch_header: StrSlice,
    pub presets: *const SwatchPreset,
    pub presets_len: usize,
    pub sliders: [StrSlice; 3],
    pub disabled_msg: StrSlice,
    pub unavailable_msg: StrSlice,
    pub active_label: StrSlice,
    pub idle_hint: StrSlice,
    pub male_gate_label: StrSlice,
    pub on_menu_tick: PanelMenuTickFn,
    pub on_wear_save: PanelWearSaveFn,
    pub on_menu_closed: PanelMenuClosedFn,
    pub on_live_model_changed: PanelLiveModelChangedFn,
}

/// Host function table passed by `villain-wear::addon_host` into `villain_wear_addon_v1`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WearAddonHost {
    pub version: u32,
    pub data_dir: *const c_char,
    pub log: extern "C" fn(*const u8, usize),
    pub register_bc7: extern "C" fn(
        name_hash: u64,
        v_min: f32,
        v_max: f32,
        patch: Bc7PatchFn,
        user_data: usize,
    ),
    pub bump_bc7: extern "C" fn(name_hash: u64) -> bool,
    pub neutralize_material: extern "C" fn(mat_key: u32, shaders: *const u32, count: usize),
    pub register_tab: extern "C" fn(desc: *const TabDesc),
    pub register_panel: extern "C" fn(desc: *const PanelDesc) -> usize,
}

// SAFETY: `WearAddonHost` holds function pointers and an immutable startup C string pointer.
unsafe impl Send for WearAddonHost {}
unsafe impl Sync for WearAddonHost {}
