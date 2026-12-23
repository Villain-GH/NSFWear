//! NSFW bare body layers, whole-body presets, adults-only gate, strip rules, and skin/shape
//! metaped item resolution.
//!
//! Age-gate data tables (`CHILD_MODELS`, `CHILD_ITEMS`): credit KLVS and Z-ROX (GPL-3.0-or-later).

use std::ffi::c_void;

use crate::abi::{
    CatLookupFn, CategoryDesc, GENDER_ANY, GENDER_FEMALE, GENDER_MALE, ItemDesc, LiveSkinEntry,
    SKIN_ACTION_CHILD, SKIN_ACTION_REWRITE, SKIN_ACTION_UNCHANGED, SkinResolution, SkinTextures,
    StrSlice, TabDesc, VIEW_NONE, VIEW_PELVIS_CLOSE, VIEW_UPPER, VIEW_WHOLE,
};

pub const LUCIA_KEY: u64 = 0x6b13_b6b4_3f95_9856;
pub const JASON_KEY: u64 = 0xfbf1_dae4_1545_b75d;

pub const DEFAULT_VAR: u32 = 0x44e2_1c90;

pub const CAT_PRESETS: &str = "NSFW Whole Body";
pub const CAT_UPPER: &str = "NSFW Upper Body";
pub const CAT_GENITALS: &str = "NSFW Genitals";
pub const CAT_PUBIC: &str = "NSFW Pubic Hair";

pub const CATEGORIES: [&str; 4] = [CAT_PRESETS, CAT_UPPER, CAT_GENITALS, CAT_PUBIC];

/// Preset "Barbie Doll": every piece of clothing off AND the nipple, genital and pubic layers off.
pub const PRESET_BARBIE: u32 = 0xfffe_0b01;
/// Preset "NSFW": every piece of clothing off, the edited body's own nipple / genital / pubic layers on.
pub const PRESET_NSFW: u32 = 0xfffe_0b02;

/// Working base anchor IDs for dynamic skin-matched bare-body layer children.
pub const VULVA_ID: u32 = 0x5ba5_864b;
pub const NIPPLES_ID: u32 = 0xc4a5_0ff5;
pub const PENIS_ID: u32 = 0x7d49_e472;

pub const LUCIA_LOWER_COLOUR: u64 = 0x6847_84bd_aaf9_dd3c; // 0_3:2740
pub const LUCIA_LOWER_NORMAL: u64 = 0x5091_e86d_e619_6bc3; // 3_3:2021
pub const LUCIA_LOWER_H4C: u64 = 0x6520_8491_df90_04ae;
pub const LUCIA_UPPER_COLOUR: u64 = 0x6121_0a63_220f_6879; // 1_3:2450
pub const LUCIA_NIPPLE_COLOUR: u64 = 0xcb95_198f_8a74_cb70; // 1_3:3786 (metaped +0x10 hash)
pub const LUCIA_UPPER_NORMAL: u64 = 0x9d33_7dab_ca63_6906; // 2_3:3949
pub const LUCIA_UPPER_H4C: u64 = 0x79a6_a00e_abdb_393e;
pub const JASON_PENIS_COLOUR: u64 = 0xbce4_d91d_a236_89c7; // core_restofworld:124
pub const PENIS_NORMAL: u64 = 0x7ebe_aac6_3e69_73e9; // core_restofworld:82
pub const PENIS_H4C: u64 = 0x2ced_923d_4808_078b;

/// Vulva (`5ba5864b`, `bodygenitalsgen_fr1_008`) map-19 material override (`data.rpf` 27785):
/// neutralizing its 3 dark `0x1c85bdf6` tint entries to `#ffffff` matches Lucia's lower-body skin tone.
pub const VULVA_MAT_KEY: u32 = 0x886c_025c;
pub const VULVA_SHADERS: [u32; 8] = [
    0x7604_40b0,
    0x7604_40b0,
    0x7604_40b0,
    0x7604_40b0,
    0x7604_40b0,
    0x7604_40b0,
    0x7604_40b0,
    0x4538_137f,
];

/// Virtual card IDs for split Vulva shapes, Penis shapes/tones, and selectable Nipple skin tones.
pub const VULVA_SHAPE_B: u32 = 0xfffb_3101;
pub const VULVA_SHAPE_C: u32 = 0xfffb_3102;
pub const VULVA_SHAPE_D: u32 = 0xfffb_3103;
pub const PENIS_EXT_AUTO: u32 = 0xfffb_3110;
pub const PENIS_FLACCID_ALT: u32 = 0xfffb_3111;
pub const PENIS_EXT_FAIR: u32 = 0xfffb_3112;
pub const PENIS_EXT_MEDIUM: u32 = 0xfffb_3113;
pub const PENIS_EXT_OLIVE: u32 = 0xfffb_3114;
pub const PENIS_EXT_DARK: u32 = 0xfffb_3115;
pub const PENIS_EXT_DEEP: u32 = 0xfffb_3116;
pub const NIPPLES_FAIR: u32 = 0xfffb_3121;
pub const NIPPLES_LIGHT: u32 = 0xfffb_3122;
pub const NIPPLES_OLIVE: u32 = 0xfffb_3123;
pub const NIPPLES_TAN: u32 = 0xfffb_3124;
pub const NIPPLES_DEEP: u32 = 0xfffb_3125;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    WholeBody,
    UpperBody,
    Genitals,
    PubicHair,
}

impl Group {
    pub const fn category_index(self) -> u8 {
        match self {
            Group::WholeBody => 0,
            Group::UpperBody => 1,
            Group::Genitals => 2,
            Group::PubicHair => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layer {
    pub id: u32,
    pub gender: u8,
    pub group: Group,
    pub name: &'static str,
    pub variant: &'static str,
    pub drawable: &'static str,
    pub own: bool,
}

const fn layer_rec(
    id: u32,
    gender: u8,
    group: Group,
    name: &'static str,
    variant: &'static str,
    drawable: &'static str,
    own: bool,
) -> Layer {
    Layer { id, gender, group, name, variant, drawable, own }
}

const F: u8 = GENDER_FEMALE;
const M: u8 = GENDER_MALE;
use Group::{Genitals as GEN, PubicHair as PUB, UpperBody as UP};

/// All 20 bare body layers: 6 female nipples, 5 male chest/body hair, 4 auto-match vulvas,
/// 3 penis shapes, 1 female pubic hair, 1 male pubic hair.
pub const LAYERS: [Layer; 20] = [
    // Female upper body: Auto-Match + 5 distinct game nipple tones
    layer_rec(0xc4a5_0ff5, F, UP, "Nipples (Match Body)", "Auto", "bodynipplesgen_fr1_000_regular_ws00_full", true),
    layer_rec(NIPPLES_FAIR, F, UP, "Nipples — Fair", "Fair", "bodynipplesgen_fr1_000_regular_ws00_full", false),
    layer_rec(NIPPLES_LIGHT, F, UP, "Nipples — Light Warm", "Light Warm", "bodynipplesgen_fr1_000_regular_ws00_full", false),
    layer_rec(NIPPLES_OLIVE, F, UP, "Nipples — Medium Olive", "Medium Olive", "bodynipplesgen_fr1_000_regular_ws00_full", false),
    layer_rec(NIPPLES_TAN, F, UP, "Nipples — Golden Tan", "Golden Tan", "bodynipplesgen_fr1_000_regular_ws00_full", false),
    layer_rec(NIPPLES_DEEP, F, UP, "Nipples — Deep Brown", "Deep Brown", "bodynipplesgen_fr1_000_regular_ws00_full", false),
    // Male upper body: chest & body hair
    layer_rec(0xb202_4167, M, UP, "Chest Hair", "Jason (Curly Regular)", "chesthairfull_mr1_003_curly_regular_full", false),
    layer_rec(0x8367_5bce, M, UP, "Chest Hair", "Curly Regular B", "chesthairfull_mr1_003_curly_regular_full", false),
    layer_rec(0x9092_f625, M, UP, "Chest Hair", "Curly Regular C", "chesthairfull_mr1_003_curly_regular_full", false),
    layer_rec(0x6edd_85ef, M, UP, "Body Hair", "Straight Regular", "bodyhairfull_mr1_000_straight_regular_full", false),
    layer_rec(0xa645_d992, M, UP, "Body Hair", "Curly Thick", "bodyhairfull_mr1_003_curly_thick_full", false),
    // Female genitals: 4 auto-matched distinct shapes
    layer_rec(0x5ba5_864b, F, GEN, "Vulva — Regular (Match Body)", "Shape A", "bodygenitalsgen_fr1_008_regular_ws00_full", true),
    layer_rec(VULVA_SHAPE_B, F, GEN, "Vulva — Shape B", "Shape B", "bodygenitalsgen_fr1_008_regular_ws00_full_alt_00", false),
    layer_rec(VULVA_SHAPE_C, F, GEN, "Vulva — Shape C", "Shape C", "bodygenitalsgen_fr1_008_regular_ws00_full_alt_01", false),
    layer_rec(VULVA_SHAPE_D, F, GEN, "Vulva — Shape D", "Shape D", "bodygenitalsgen_fr1_008_regular_ws00_full_alt_02", false),
    // Male genitals: the 3 shapes; the skin tone is the Penis Tone panel (owner 12-18). The old tone cards'
    // ids still resolve (penis_override) so saved looks keep working.
    layer_rec(0x7d49_e472, M, GEN, "Penis — Flaccid", "Flaccid", "bodygenitalsgen_mr1_000_regular_ws00_full_alt_00", true),
    layer_rec(PENIS_FLACCID_ALT, M, GEN, "Penis — Flaccid (Alt Shape)", "Alt Shape", "bodygenitalsgen_mr1_000_regular_ws00_full", false),
    layer_rec(PENIS_EXT_AUTO, M, GEN, "Penis — Extended", "Extended", "bodygenitalsgen_mr1_000_regular_ws00_full_alt_01", false),
    // Pubic hair
    layer_rec(0x1058_a252, F, PUB, "Pubic Hair", "Curly", "bodyhairgenitals_fr1_000_curly_thick_full", true),
    layer_rec(0x7697_8833, M, PUB, "Pubic Hair", "Curly", "genitalhairfull_mr1_000_curly_thick_full", true),
];

/// Duplicate/NPC male genital item IDs recognized by `bare_group` for strip/replace compatibility.
pub const EXTRA_MALE_GENITAL_IDS: [u32; 3] = [0xf0b4_20a0, 0x0e67_5c06, 0x557e_ea34];
/// Byte-identical duplicate pubic hair records recognized by `bare_group`.
pub const EXTRA_PUBIC_IDS: [u32; 2] = [0x87f5_8d72, 0x5a0a_328b];
/// Pack-only NPC female nipple records (`cat 0x560bfb65`).
pub const NPC_NIPPLE_IDS: [u32; 5] = [0x1e03_60b1, 0x42d6_759a, 0x768f_20fb, 0xc132_81a0, 0xc4f3_abea];

/// Everything over the bare upper body: stripped while previewing `"NSFW Upper Body"`.
pub const NSFW_STRIP_UPPER: [&str; 13] = [
    "T-Shirts & Tops",
    "Shirts",
    "Hoodies",
    "Sweatshirts",
    "Jackets & Coats",
    "Vests & Gilets",
    "Body Armor",
    "Dresses & Jumpsuits",
    "Coveralls & Unitards",
    "Outfits & Uniforms",
    "Animal Suits",
    "Bodysuits & Swimsuits",
    "Bras & Bikini Tops",
];

/// Everything over the groin: stripped while previewing `"NSFW Genitals"` or `"NSFW Pubic Hair"`.
pub const NSFW_STRIP_LOWER: [&str; 18] = [
    "Pants",
    "Shorts",
    "Skirts",
    "Dresses & Jumpsuits",
    "Coveralls & Unitards",
    "Outfits & Uniforms",
    "Animal Suits",
    "Bodysuits & Swimsuits",
    "Underwear",
    "Bikini Bottoms & Leggings",
    "Leggings",
    "T-Shirts & Tops",
    "Shirts",
    "Hoodies",
    "Sweatshirts",
    "Jackets & Coats",
    "Vests & Gilets",
    "Body Armor",
];

/// Uncatalogued invisible bras sitting over the bare chest.
pub const NSFW_HIDDEN_UPPER: [u32; 3] = [0x4940_0ca6, 0xcbed_6043, 0xe904_5a2a];

/// Sorted child model keys: always refused (16 model keys; credit KLVS / Modmee).
pub const CHILD_MODELS: [u64; 16] = [
    0x0c35475ba077197d,
    0x180f4a1fcba671d1,
    0x1e0657d18fecfd68,
    0x372f027e73771625,
    0x4139e30af99494b2,
    0x5640fc525a6c67c8,
    0x5c23677fdad9f94a,
    0x6203a0911ec9ed9f,
    0x669280337599ef83,
    0x6f31987ffd4073ca,
    0x7a7c358777e165ac,
    0xab96ad1e06cf4c34,
    0xabf0779886518a80,
    0xd10733beee09ddd1,
    0xea64bd339fbed457,
    0xff2c0baff73f3582,
];

/// Sorted child wardrobe item IDs: anyone wearing one of these is refused (103 items; credit Z-ROX).
pub const CHILD_ITEMS: [u32; 103] = [
    0x045f5069, 0x057426be, 0x05d59394, 0x076f333d, 0x07c9ac14, 0x07cf6956, 0x08e26574, 0x08f7455f,
    0x0a5370d1, 0x0ae5211f, 0x0cbda0d0, 0x110e4512, 0x11cc6fb3, 0x16a854c0, 0x170f82f2, 0x1781fca8,
    0x1cd00f22, 0x1f004555, 0x20f16ff4, 0x2106e209, 0x224558a7, 0x297d8354, 0x2aeb9589, 0x2e400d8b,
    0x2fdc12fb, 0x2ffc8488, 0x31672105, 0x3245bd99, 0x33cad45c, 0x33e5db6d, 0x3467ae70, 0x350f320f,
    0x36c7cd3e, 0x3a0d288e, 0x4093b7fe, 0x41291987, 0x4513ff0f, 0x49f1af87, 0x4a93bd7e, 0x4c5273dc,
    0x5211d923, 0x544c85a8, 0x5d0d6478, 0x5ed6fa6b, 0x627f71fa, 0x6498dace, 0x68f8f72c, 0x69023e23,
    0x6b94b3c2, 0x6bef4d12, 0x6c812d57, 0x77a1b98c, 0x77e39298, 0x79e955fe, 0x7c327620, 0x80553fb9,
    0x824a61ce, 0x84824f5a, 0x886e1854, 0x8a307c5b, 0x8d5dd36e, 0x929d5ad2, 0x92c9e5eb, 0x9772bed5,
    0x999790f1, 0x9d8bdf4a, 0x9eaffd65, 0xa23818c0, 0xa5c1ed79, 0xaec7bfba, 0xb24624a5, 0xb4b28d55,
    0xb5ed8222, 0xb7be229a, 0xb9473739, 0xba1d2470, 0xc259d1ef, 0xc2c72372, 0xc2fdff5c, 0xc39c3ae4,
    0xc5df3398, 0xc5f9e0f1, 0xc6720541, 0xcb8d2d96, 0xd192b743, 0xd2d2eea2, 0xd2dd7dea, 0xda5490d4,
    0xdd764c3a, 0xdf19aa2b, 0xe2c97eb5, 0xe31d2415, 0xea9f1fef, 0xeb806d01, 0xec43c1eb, 0xf2b974f3,
    0xf42ea71b, 0xf4b86f9d, 0xf4d91eb1, 0xf5cb5fa2, 0xf79bc99e, 0xf96cc689, 0xfaa80a68,
];

pub const CHILD_WORDS: [&str; 12] = [
    "kid", "kids", "toddler", "baby", "babies", "child", "children", "infant", "teen", "teens",
    "teenager", "cousin",
];

pub fn child_name(name: &str) -> bool {
    name.to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphabetic())
        .any(|w| CHILD_WORDS.contains(&w))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Unknown,
    ChildModel,
    ChildName,
    ChildItem,
}

impl Refusal {
    pub const fn text(self) -> &'static str {
        match self {
            Refusal::Unknown => "NSFW: the character could not be identified.",
            Refusal::ChildModel | Refusal::ChildName | Refusal::ChildItem => {
                "NSFW is for adults only."
            }
        }
    }
}

/// Adults-only gate: refused for unknown model (`0`), child model key, child word in model name,
/// or any worn child item.
pub fn gate_named(model: u64, name: &str, worn: &[u32]) -> Result<(), Refusal> {
    if model == 0 {
        return Err(Refusal::Unknown);
    }
    if CHILD_MODELS.binary_search(&model).is_ok() {
        return Err(Refusal::ChildModel);
    }
    if child_name(name) {
        return Err(Refusal::ChildName);
    }
    if worn.iter().any(|i| CHILD_ITEMS.binary_search(i).is_ok()) {
        return Err(Refusal::ChildItem);
    }
    Ok(())
}

pub fn is_preset(id: u32) -> bool {
    id == PRESET_BARBIE || id == PRESET_NSFW
}

pub fn is_nsfw_category(cat: &str) -> bool {
    CATEGORIES.contains(&cat)
}

pub fn preset_keeps(cat: &str) -> bool {
    matches!(
        cat,
        "Hairstyles"
            | "Hair Color"
            | "Facial Hair"
            | "Facial Hair & Brow Color"
            | "Eyebrows"
            | "Makeup"
            | "Nails"
            | "Grills"
    ) || cat == "Tattoos"
        || cat.ends_with(" Tattoos")
}

pub fn layer(id: u32) -> Option<&'static Layer> {
    LAYERS.iter().find(|x| x.id == id)
}

pub fn bare_group(id: u32) -> Option<Group> {
    if let Some(x) = layer(id) {
        return Some(x.group);
    }
    if penis_override(id).is_some() {
        return Some(Group::Genitals);
    }
    if NPC_NIPPLE_IDS.contains(&id) {
        return Some(Group::UpperBody);
    }
    if EXTRA_MALE_GENITAL_IDS.contains(&id) {
        return Some(Group::Genitals);
    }
    if EXTRA_PUBIC_IDS.contains(&id) {
        return Some(Group::PubicHair);
    }
    None
}

pub fn virtual_pair(id: u32) -> Option<(u32, u32)> {
    Some(match id {
        VULVA_SHAPE_B => (VULVA_ID, 0x9d90_363b),
        VULVA_SHAPE_C => (VULVA_ID, 0x8f1d_1955),
        VULVA_SHAPE_D => (VULVA_ID, 0xc152_fdc0),
        PENIS_EXT_AUTO
        | PENIS_FLACCID_ALT
        | PENIS_EXT_FAIR
        | PENIS_EXT_MEDIUM
        | PENIS_EXT_OLIVE
        | PENIS_EXT_DARK
        | PENIS_EXT_DEEP => (PENIS_ID, DEFAULT_VAR),
        NIPPLES_FAIR | NIPPLES_LIGHT | NIPPLES_OLIVE | NIPPLES_TAN | NIPPLES_DEEP => {
            (NIPPLES_ID, DEFAULT_VAR)
        }
        _ => return None,
    })
}

pub fn fixed_nipple_colour(id: u32) -> Option<u64> {
    Some(match id {
        NIPPLES_FAIR => 0xea09_699e_6bf9_66d8,
        NIPPLES_LIGHT => 0xd707_1f8b_a24e_3738,
        NIPPLES_OLIVE => 0xcb95_198f_8a74_cb70,
        NIPPLES_TAN => 0xe142_8006_16f9_56b4,
        NIPPLES_DEEP => 0xd9b0_7c74_70e9_753d,
        _ => return None,
    })
}

pub fn penis_override(id: u32) -> Option<(u64, Option<u64>)> {
    const FLACCID: u64 = 0x6506_24f1_43ac_9263;
    const FLACCID_ALT: u64 = 0xc68b_6d52_0426_963b;
    const EXTENDED: u64 = 0x533f_0b0f_74ee_1373;
    Some(match id {
        PENIS_ID => (FLACCID, None),
        PENIS_FLACCID_ALT => (FLACCID_ALT, None),
        0x1d30_f999 => (FLACCID, Some(0x0a5e_0ae4_e524_948b)),
        PENIS_EXT_AUTO => (EXTENDED, None),
        0x91a0_aa3b => (EXTENDED, Some(0xbce4_d91d_a236_89c7)),
        PENIS_EXT_FAIR => (EXTENDED, Some(0xd275_9993_9e20_342f)),
        PENIS_EXT_MEDIUM => (EXTENDED, Some(0x270a_1487_560e_55ce)),
        PENIS_EXT_OLIVE => (EXTENDED, Some(0x0a5e_0ae4_e524_948b)),
        PENIS_EXT_DARK => (EXTENDED, Some(0x3559_8434_4645_41b0)),
        PENIS_EXT_DEEP => (EXTENDED, Some(0x4642_4e1f_6976_5c64)),
        _ => return None,
    })
}

pub fn fit_anchor(id: u32) -> u32 {
    if penis_override(id).is_some() {
        return PENIS_ID;
    }
    virtual_pair(id).map_or(id, |(b, _)| b)
}

/// Logs the body's lower skin texture once per (card, texture) when a "Match Body" penis card resolves: the cards
/// still show Jason's own tone because no table maps body skin to penis texture yet, and this records the pairs.
fn note_match_body_skin(item: u32, lower: u64) {
    static SEEN: std::sync::Mutex<Vec<(u32, u64)>> = std::sync::Mutex::new(Vec::new());
    let mut g = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if g.contains(&(item, lower)) {
        return;
    }
    g.push((item, lower));
    crate::customizers::log_line(&format!("NSFWear: match-body card {item:08x} on lower skin colour {lower:016x}"));
}

pub fn resolve_skin_item_rust(
    item: u32,
    var: u32,
    lower_skin: SkinTextures,
    upper_skin: SkinTextures,
) -> SkinResolution {
    if let Some(colour) = fixed_nipple_colour(item) {
        if colour == LUCIA_NIPPLE_COLOUR {
            return SkinResolution {
                action: SKIN_ACTION_REWRITE,
                base: NIPPLES_ID,
                var: DEFAULT_VAR,
                fallback_var: DEFAULT_VAR,
                ..SkinResolution::default()
            };
        }
        return SkinResolution {
            action: SKIN_ACTION_CHILD,
            force_base: true,
            base: NIPPLES_ID,
            var: DEFAULT_VAR,
            fallback_var: DEFAULT_VAR,
            drawable: 0,
            colour,
            normal: LUCIA_UPPER_NORMAL,
            h4c: LUCIA_UPPER_H4C,
        };
    }

    if let Some((drawable, fixed_colour)) = penis_override(item) {
        if item == PENIS_ID && fixed_colour.is_none() {
            if var == 0 || var == DEFAULT_VAR {
                return SkinResolution {
                    action: SKIN_ACTION_REWRITE,
                    base: PENIS_ID,
                    var: 0x339e_bdba,
                    fallback_var: 0x339e_bdba,
                    ..SkinResolution::default()
                };
            }
            return SkinResolution::default();
        }
        if fixed_colour.is_none() {
            note_match_body_skin(item, lower_skin.colour);
        }
        let colour = fixed_colour.unwrap_or(JASON_PENIS_COLOUR);
        return SkinResolution {
            action: SKIN_ACTION_CHILD,
            force_base: true,
            base: PENIS_ID,
            var: DEFAULT_VAR,
            fallback_var: DEFAULT_VAR,
            drawable,
            colour,
            normal: PENIS_NORMAL,
            h4c: PENIS_H4C,
        };
    }

    let (eff_item, eff_var, is_virtual) = match virtual_pair(item) {
        Some((b, v)) => (b, v, true),
        None => (item, var, false),
    };
    let style_var = if eff_var == 0 { DEFAULT_VAR } else { eff_var };

    let target = match eff_item {
        VULVA_ID => {
            if lower_skin.colour != 0 {
                if (lower_skin.colour, lower_skin.normal, lower_skin.h4c)
                    != (LUCIA_LOWER_COLOUR, LUCIA_LOWER_NORMAL, LUCIA_LOWER_H4C)
                    || style_var != DEFAULT_VAR
                {
                    Some(lower_skin)
                } else {
                    None
                }
            } else if style_var != DEFAULT_VAR {
                Some(SkinTextures {
                    colour: LUCIA_LOWER_COLOUR,
                    normal: LUCIA_LOWER_NORMAL,
                    h4c: LUCIA_LOWER_H4C,
                })
            } else {
                None
            }
        }
        NIPPLES_ID => {
            if upper_skin.colour != 0
                && upper_skin.colour != LUCIA_UPPER_COLOUR
                && upper_skin.colour != LUCIA_NIPPLE_COLOUR
                && (upper_skin.colour, upper_skin.normal, upper_skin.h4c)
                    != (LUCIA_NIPPLE_COLOUR, LUCIA_UPPER_NORMAL, LUCIA_UPPER_H4C)
            {
                Some(upper_skin)
            } else {
                None
            }
        }
        _ => None,
    };

    if let Some(tex) = target {
        SkinResolution {
            action: SKIN_ACTION_CHILD,
            force_base: is_virtual,
            base: eff_item,
            var: style_var,
            fallback_var: style_var,
            drawable: 0,
            colour: tex.colour,
            normal: tex.normal,
            h4c: tex.h4c,
        }
    } else if is_virtual {
        SkinResolution {
            action: SKIN_ACTION_REWRITE,
            base: eff_item,
            var: style_var,
            fallback_var: style_var,
            ..SkinResolution::default()
        }
    } else {
        SkinResolution::default()
    }
}

/// The vulva shape the body wears: the variation of its live skin child, or Shape A when only the stock item is worn.
/// None when no vulva layer is worn.
pub fn worn_vulva_shape(worn: &[u32], live: &[LiveSkinEntry]) -> Option<u32> {
    let child = live.iter().find(|l| l.base == VULVA_ID && l.child_id != 0 && worn.contains(&l.child_id));
    match child {
        Some(l) => Some(if l.var == 0 { DEFAULT_VAR } else { l.var }),
        None => worn.contains(&VULVA_ID).then_some(DEFAULT_VAR),
    }
}

pub fn worn_satisfies_item_rust(worn: &[u32], item: u32, live_skins: &[LiveSkinEntry]) -> bool {
    if let Some(colour) = fixed_nipple_colour(item) {
        if colour == LUCIA_NIPPLE_COLOUR && worn.contains(&NIPPLES_ID) {
            return true;
        }
        return live_skins.iter().any(|l| {
            l.base == NIPPLES_ID
                && l.colour == colour
                && if l.child_id != 0 {
                    worn.contains(&l.child_id)
                } else {
                    worn.contains(&NIPPLES_ID)
                }
        });
    }
    if let Some((drawable, fixed_colour)) = penis_override(item) {
        if item == PENIS_ID && fixed_colour.is_none() && worn.contains(&PENIS_ID) {
            return true;
        }
        let colour = fixed_colour.unwrap_or(JASON_PENIS_COLOUR);
        return live_skins.iter().any(|l| {
            l.base == PENIS_ID
                && l.drawable == drawable
                && l.colour == colour
                && if l.child_id != 0 {
                    worn.contains(&l.child_id)
                } else {
                    worn.contains(&PENIS_ID)
                }
        });
    }
    if let Some((base, var)) = virtual_pair(item) {
        if base == VULVA_ID {
            return live_skins.iter().any(|l| {
                l.base == VULVA_ID
                    && l.var == var
                    && if l.child_id != 0 {
                        worn.contains(&l.child_id)
                    } else {
                        worn.contains(&VULVA_ID)
                    }
            });
        }
        return worn.contains(&base);
    }
    if item != VULVA_ID && item != NIPPLES_ID && item != PENIS_ID {
        return false;
    }
    live_skins
        .iter()
        .any(|l| l.base == item && l.child_id != 0 && worn.contains(&l.child_id))
}

// ------------------------------------------------------------------------------------------------ C-ABI callbacks

#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn abi_gate(
    model: u64,
    name_ptr: *const u8,
    name_len: usize,
    worn_ptr: *const u32,
    worn_len: usize,
    out_reason: *mut StrSlice,
) -> bool {
    let name = if !name_ptr.is_null() && name_len > 0 {
        let bytes = unsafe { std::slice::from_raw_parts(name_ptr, name_len) };
        std::str::from_utf8(bytes).unwrap_or("")
    } else {
        ""
    };
    let worn: &[u32] = if !worn_ptr.is_null() && worn_len > 0 {
        unsafe { std::slice::from_raw_parts(worn_ptr, worn_len) }
    } else {
        &[]
    };
    match gate_named(model, name, worn) {
        Ok(()) => true,
        Err(refusal) => {
            if !out_reason.is_null() {
                unsafe { out_reason.write(StrSlice::from_str(refusal.text())) };
            }
            false
        }
    }
}

pub extern "C" fn abi_is_preset(id: u32) -> bool {
    is_preset(id)
}

pub extern "C" fn abi_is_protected_item(id: u32) -> bool {
    bare_group(id).is_some()
}

pub extern "C" fn abi_fit_anchor(id: u32) -> u32 {
    fit_anchor(id)
}

#[allow(clippy::not_unsafe_ptr_arg_deref, clippy::too_many_arguments)]
pub extern "C" fn abi_preset_look(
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
) -> bool {
    if !is_preset(preset) {
        return false;
    }
    let base: &[u32] = if !base_ptr.is_null() && base_len > 0 {
        unsafe { std::slice::from_raw_parts(base_ptr, base_len) }
    } else {
        &[]
    };
    let barbie = preset == PRESET_BARBIE;
    let mut look: Vec<u32> = Vec::with_capacity(base.len() + 4);
    let mut stripped: Vec<u32> = Vec::new();
    let mut cat_buf = [0u8; 128];

    for &b in base {
        if b == 0 || look.contains(&b) || stripped.contains(&b) || is_preset(b) {
            continue;
        }
        let layer = bare_group(b).is_some();
        let off = if layer {
            barbie
        } else if NSFW_HIDDEN_UPPER.contains(&b) {
            true
        } else {
            let n = cat_lookup(cat_ctx, b, cat_buf.as_mut_ptr(), cat_buf.len()).min(cat_buf.len());
            if n > 0 {
                let c = std::str::from_utf8(&cat_buf[..n]).unwrap_or("");
                !c.starts_with("slot:")
                    && c != "People's Pieces"
                    && !preset_keeps(c)
                    && !is_nsfw_category(c)
            } else {
                false
            }
        };
        if off {
            stripped.push(b);
        } else {
            look.push(b);
        }
    }

    if !barbie && (body == GENDER_FEMALE || body == GENDER_MALE) {
        for x in LAYERS.iter().filter(|x| x.own && x.gender == body) {
            let has_group = look.iter().any(|&i| bare_group(i) == Some(x.group));
            if !has_group {
                look.push(x.id);
            }
        }
    }

    look.truncate(out_look_cap);
    look.sort_unstable();
    stripped.truncate(out_stripped_cap);
    stripped.sort_unstable();

    if !out_look.is_null() && !look.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(look.as_ptr(), out_look, look.len()) };
    }
    if !out_look_len.is_null() {
        unsafe { out_look_len.write(look.len()) };
    }
    if !out_stripped.is_null() && !stripped.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(stripped.as_ptr(), out_stripped, stripped.len()) };
    }
    if !out_stripped_len.is_null() {
        unsafe { out_stripped_len.write(stripped.len()) };
    }
    true
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn abi_tab_strip_cat(cat_ptr: *const u8, cat_len: usize) -> bool {
    if cat_ptr.is_null() || cat_len == 0 {
        return false;
    }
    let bytes = unsafe { std::slice::from_raw_parts(cat_ptr, cat_len) };
    let Ok(c) = std::str::from_utf8(bytes) else { return false };
    !c.starts_with("slot:")
        && c != "People's Pieces"
        && !preset_keeps(c)
        && !is_nsfw_category(c)
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn abi_preview_strip_cat(
    preview_cat_ptr: *const u8,
    preview_cat_len: usize,
    worn_cat_ptr: *const u8,
    worn_cat_len: usize,
) -> bool {
    if preview_cat_ptr.is_null() || preview_cat_len == 0 || worn_cat_ptr.is_null() || worn_cat_len == 0
    {
        return false;
    }
    let p_bytes = unsafe { std::slice::from_raw_parts(preview_cat_ptr, preview_cat_len) };
    let w_bytes = unsafe { std::slice::from_raw_parts(worn_cat_ptr, worn_cat_len) };
    let (Ok(p), Ok(w)) = (std::str::from_utf8(p_bytes), std::str::from_utf8(w_bytes)) else {
        return false;
    };
    match p {
        CAT_UPPER => NSFW_STRIP_UPPER.contains(&w),
        CAT_GENITALS | CAT_PUBIC => NSFW_STRIP_LOWER.contains(&w),
        _ => false,
    }
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn abi_category_view(cat_ptr: *const u8, cat_len: usize) -> u8 {
    if cat_ptr.is_null() || cat_len == 0 {
        return VIEW_NONE;
    }
    let bytes = unsafe { std::slice::from_raw_parts(cat_ptr, cat_len) };
    let Ok(c) = std::str::from_utf8(bytes) else { return VIEW_NONE };
    match c {
        CAT_GENITALS | CAT_PUBIC | "Genitals" | "Pubic hair" | "Vulva Lips" | "Penis Tone" => VIEW_PELVIS_CLOSE,
        CAT_UPPER | "Upper body" | "Areola" => VIEW_UPPER,
        CAT_PRESETS | "Whole body" => VIEW_WHOLE,
        _ => VIEW_NONE,
    }
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn abi_resolve_skin_item(
    item: u32,
    var: u32,
    lower_skin: SkinTextures,
    upper_skin: SkinTextures,
    out: *mut SkinResolution,
) -> bool {
    let res = resolve_skin_item_rust(item, var, lower_skin, upper_skin);
    if res.action == SKIN_ACTION_UNCHANGED {
        return false;
    }
    if !out.is_null() {
        unsafe { out.write(res) };
    }
    true
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn abi_worn_satisfies_item(
    worn_ptr: *const u32,
    worn_len: usize,
    item: u32,
    live_skins_ptr: *const LiveSkinEntry,
    live_skins_len: usize,
) -> bool {
    let worn: &[u32] = if !worn_ptr.is_null() && worn_len > 0 {
        unsafe { std::slice::from_raw_parts(worn_ptr, worn_len) }
    } else {
        &[]
    };
    let live: &[LiveSkinEntry] = if !live_skins_ptr.is_null() && live_skins_len > 0 {
        unsafe { std::slice::from_raw_parts(live_skins_ptr, live_skins_len) }
    } else {
        &[]
    };
    worn_satisfies_item_rust(worn, item, live)
}

pub extern "C" fn abi_hide_under_clothes(id: u32, has_upper: bool, has_lower: bool) -> bool {
    if has_lower && penis_override(id).is_some() {
        return true;
    }
    layer(id).is_some_and(|x| {
        (has_lower && x.group == Group::Genitals && x.gender == GENDER_MALE)
            || (has_upper && x.group == Group::UpperBody && x.gender == GENDER_FEMALE)
    })
}

// ------------------------------------------------------------------------------------------------ static descriptors

pub static CATEGORIES_DESC: [CategoryDesc; 4] = [
    CategoryDesc {
        name: StrSlice::from_str(CAT_PRESETS),
        chip_label: StrSlice::from_str("Whole body"),
        view: VIEW_WHOLE,
    },
    CategoryDesc {
        name: StrSlice::from_str(CAT_UPPER),
        chip_label: StrSlice::from_str("Upper body"),
        view: VIEW_UPPER,
    },
    CategoryDesc {
        name: StrSlice::from_str(CAT_GENITALS),
        chip_label: StrSlice::from_str("Genitals"),
        view: VIEW_PELVIS_CLOSE,
    },
    CategoryDesc {
        name: StrSlice::from_str(CAT_PUBIC),
        chip_label: StrSlice::from_str("Pubic hair"),
        view: VIEW_PELVIS_CLOSE,
    },
];

const fn build_items_desc() -> [ItemDesc; 2 + LAYERS.len()] {
    let mut out = [ItemDesc {
        id: 0,
        gender: GENDER_ANY,
        category_index: 0,
        own_default: false,
        is_preset: false,
        name: StrSlice::EMPTY,
        variant: StrSlice::EMPTY,
        drawable: StrSlice::EMPTY,
    }; 2 + LAYERS.len()];
    out[0] = ItemDesc {
        id: PRESET_BARBIE,
        gender: GENDER_ANY,
        category_index: 0,
        own_default: false,
        is_preset: true,
        name: StrSlice::from_str("Barbie Doll"),
        variant: StrSlice::EMPTY,
        drawable: StrSlice::EMPTY,
    };
    out[1] = ItemDesc {
        id: PRESET_NSFW,
        gender: GENDER_ANY,
        category_index: 0,
        own_default: false,
        is_preset: true,
        name: StrSlice::from_str("NSFW"),
        variant: StrSlice::EMPTY,
        drawable: StrSlice::EMPTY,
    };
    let mut i = 0;
    while i < LAYERS.len() {
        let x = LAYERS[i];
        out[i + 2] = ItemDesc {
            id: x.id,
            gender: x.gender,
            category_index: x.group.category_index(),
            own_default: x.own,
            is_preset: false,
            name: StrSlice::from_str(x.name),
            variant: StrSlice::from_str(x.variant),
            drawable: StrSlice::from_str(x.drawable),
        };
        i += 1;
    }
    out
}

pub static ITEMS_DESC: [ItemDesc; 2 + LAYERS.len()] = build_items_desc();

pub fn tab_desc() -> TabDesc {
    TabDesc {
        tab_name: StrSlice::from_str("NSFW"),
        settings_toggle_label: StrSlice::from_str("NSFW tab"),
        settings_toggle_desc: StrSlice::from_str("Show the NSFW bare body tab (adults only)"),
        model_browser_section: StrSlice::from_str("NSFW"),
        model_browser_button: StrSlice::from_str("Open the NSFW tab"),
        categories: CATEGORIES_DESC.as_ptr(),
        categories_len: CATEGORIES_DESC.len(),
        items: ITEMS_DESC.as_ptr(),
        items_len: ITEMS_DESC.len(),
        hidden_strip_ids: NSFW_HIDDEN_UPPER.as_ptr(),
        hidden_strip_ids_len: NSFW_HIDDEN_UPPER.len(),
        hidden_strip_cat: StrSlice::from_str(CAT_UPPER),
        unlock_extra_anims: true,
        gate: abi_gate,
        is_preset: abi_is_preset,
        is_protected_item: abi_is_protected_item,
        fit_anchor: abi_fit_anchor,
        preset_look: abi_preset_look,
        tab_strip_cat: abi_tab_strip_cat,
        preview_strip_cat: abi_preview_strip_cat,
        category_view: abi_category_view,
        resolve_skin_item: abi_resolve_skin_item,
        worn_satisfies_item: abi_worn_satisfies_item,
        hide_under_clothes: abi_hide_under_clothes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_and_presets_counts_and_uniqueness() {
        assert_eq!(LAYERS.len(), 20);
        assert_eq!(ITEMS_DESC.len(), 2 + LAYERS.len());
        assert!(ITEMS_DESC.iter().all(|item| item.id != 0));
        for (i, a) in LAYERS.iter().enumerate() {
            assert!(LAYERS[i + 1..].iter().all(|b| b.id != a.id));
            assert!(CHILD_ITEMS.binary_search(&a.id).is_err());
            assert!(!is_preset(a.id));
        }
        assert!(is_preset(PRESET_BARBIE) && is_preset(PRESET_NSFW));
        assert!(CHILD_MODELS.windows(2).all(|w| w[0] < w[1]));
        assert!(CHILD_ITEMS.windows(2).all(|w| w[0] < w[1]));
        assert!(CHILD_MODELS.binary_search(&LUCIA_KEY).is_err());
        assert!(CHILD_MODELS.binary_search(&JASON_KEY).is_err());
    }

    #[test]
    fn adults_only_gate_enforces_all_signifiers() {
        assert_eq!(gate_named(LUCIA_KEY, "player_story001_01", &[0x1]), Ok(()));
        assert_eq!(gate_named(JASON_KEY, "player_story000_01", &[]), Ok(()));
        assert_eq!(gate_named(0, "", &[]), Err(Refusal::Unknown));
        assert_eq!(gate_named(CHILD_MODELS[0], "", &[]), Err(Refusal::ChildModel));
        assert_eq!(gate_named(0x1234, "cs_tomas_toddler", &[]), Err(Refusal::ChildName));
        assert_eq!(gate_named(0x1234, "a_f_y_aa_sugarbaby_00", &[]), Ok(()));
        assert_eq!(gate_named(0x1234, "m_mny_kidnp_m_00", &[]), Ok(()));
        assert_eq!(gate_named(LUCIA_KEY, "", &[CHILD_ITEMS[3]]), Err(Refusal::ChildItem));
    }

    #[test]
    fn skin_item_resolution_and_worn_checks() {
        // Explicit olive nipples equal Lucia's native nipple texture -> direct rewrite to NIPPLES_ID
        let r = resolve_skin_item_rust(
            NIPPLES_OLIVE,
            DEFAULT_VAR,
            SkinTextures::default(),
            SkinTextures::default(),
        );
        assert_eq!(r.action, SKIN_ACTION_REWRITE);
        assert_eq!((r.base, r.var), (NIPPLES_ID, DEFAULT_VAR));

        // Explicit fair nipples -> synthetic child
        let r2 = resolve_skin_item_rust(
            NIPPLES_FAIR,
            DEFAULT_VAR,
            SkinTextures::default(),
            SkinTextures::default(),
        );
        assert_eq!(r2.action, SKIN_ACTION_CHILD);
        assert!(r2.force_base);
        assert_eq!(r2.base, NIPPLES_ID);
        assert_eq!(r2.colour, 0xea09_699e_6bf9_66d8);

        // Penis extended deep -> synthetic child on PENIS_ID
        let r3 = resolve_skin_item_rust(
            PENIS_EXT_DEEP,
            DEFAULT_VAR,
            SkinTextures::default(),
            SkinTextures::default(),
        );
        assert_eq!(r3.action, SKIN_ACTION_CHILD);
        assert!(r3.force_base);
        assert_eq!(r3.base, PENIS_ID);
        assert_eq!(r3.normal, PENIS_NORMAL);
        assert_eq!(r3.h4c, PENIS_H4C);

        let live = [LiveSkinEntry {
            base: PENIS_ID,
            var: DEFAULT_VAR,
            drawable: r3.drawable,
            colour: r3.colour,
            normal: r3.normal,
            h4c: r3.h4c,
            child_id: 0xfffb_3005,
        }];
        assert!(worn_satisfies_item_rust(&[0xfffb_3005], PENIS_EXT_DEEP, &live));

        assert!(!worn_satisfies_item_rust(&[0x1111], PENIS_EXT_DEEP, &live));
    }

    #[test]
    fn worn_vulva_shape_follows_the_live_child() {
        let child = |var, id| LiveSkinEntry { base: VULVA_ID, var, drawable: 0, colour: 0, normal: 0, h4c: 0, child_id: id };
        assert_eq!(worn_vulva_shape(&[1, 2], &[]), None);
        assert_eq!(worn_vulva_shape(&[VULVA_ID], &[]), Some(DEFAULT_VAR));
        assert_eq!(worn_vulva_shape(&[0xfffb_3007], &[child(0x9d90_363b, 0xfffb_3007)]), Some(0x9d90_363b));
        assert_eq!(worn_vulva_shape(&[VULVA_ID], &[child(0x9d90_363b, 0xfffb_3007)]), Some(DEFAULT_VAR), "a child not worn does not count");
        assert!(crate::shaders::paints_shape(DEFAULT_VAR) && crate::shaders::paints_shape(0));
        assert!(!crate::shaders::paints_shape(0x9d90_363b));
    }

    #[test]
    fn preset_look_strips_clothes_and_handles_barbie_vs_nsfw() {
        extern "C" fn mock_cat(
            _ctx: *mut c_void,
            item: u32,
            out_buf: *mut u8,
            out_cap: usize,
        ) -> usize {
            let s = match item {
                0x1 => "Pants",
                0x2 => "Hairstyles",
                0x3 => "Left Arm Tattoos",
                _ => "",
            };
            let n = s.len().min(out_cap);
            unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), out_buf, n) };
            n
        }
        let base = [0x1, 0x2, 0x3, 0x4940_0ca6, NIPPLES_ID];
        let mut look = [0u32; 16];
        let mut stripped = [0u32; 16];
        let (mut look_n, mut strip_n) = (0usize, 0usize);

        assert!(abi_preset_look(
            PRESET_BARBIE,
            GENDER_FEMALE,
            base.as_ptr(),
            base.len(),
            std::ptr::null_mut(),
            mock_cat,
            look.as_mut_ptr(),
            look.len(),
            &mut look_n,
            stripped.as_mut_ptr(),
            stripped.len(),
            &mut strip_n,
        ));
        assert_eq!(&look[..look_n], &[0x2, 0x3]);
        assert_eq!(&stripped[..strip_n], &[0x1, 0x4940_0ca6, NIPPLES_ID]);

        assert!(abi_preset_look(
            PRESET_NSFW,
            GENDER_FEMALE,
            base.as_ptr(),
            base.len(),
            std::ptr::null_mut(),
            mock_cat,
            look.as_mut_ptr(),
            look.len(),
            &mut look_n,
            stripped.as_mut_ptr(),
            stripped.len(),
            &mut strip_n,
        ));
        assert!(look[..look_n].contains(&0x2));
        assert!(look[..look_n].contains(&0x3));
        assert!(look[..look_n].contains(&NIPPLES_ID));
        assert!(look[..look_n].contains(&VULVA_ID));
        assert!(look[..look_n].contains(&0x1058_a252));
        assert_eq!(&stripped[..strip_n], &[0x1, 0x4940_0ca6]);
    }

    #[test]
    fn legacy_penis_tone_ids_stay_protected_stripped_and_hidden() {
        extern "C" fn empty_cat(_: *mut c_void, _: u32, _: *mut u8, _: usize) -> usize {
            0
        }
        let legacy = [
            0x1d30_f999,
            0x91a0_aa3b,
            PENIS_EXT_FAIR,
            PENIS_EXT_MEDIUM,
            PENIS_EXT_OLIVE,
            PENIS_EXT_DARK,
            PENIS_EXT_DEEP,
        ];
        for id in legacy {
            assert_eq!(bare_group(id), Some(Group::Genitals), "bare_group for {id:08x}");
            assert!(abi_is_protected_item(id), "protected for {id:08x}");
            assert!(abi_hide_under_clothes(id, false, true), "hide under lower for {id:08x}");
            assert!(!abi_hide_under_clothes(id, true, false), "do not hide under upper only for {id:08x}");

            let base = [id];
            let mut look = [0u32; 8];
            let mut stripped = [0u32; 8];
            let (mut look_n, mut strip_n) = (0usize, 0usize);
            assert!(abi_preset_look(
                PRESET_BARBIE,
                GENDER_MALE,
                base.as_ptr(),
                base.len(),
                std::ptr::null_mut(),
                empty_cat,
                look.as_mut_ptr(),
                look.len(),
                &mut look_n,
                stripped.as_mut_ptr(),
                stripped.len(),
                &mut strip_n,
            ));
            assert_eq!(&look[..look_n], &[] as &[u32]);
            assert_eq!(&stripped[..strip_n], &[id], "Barbie Doll must strip legacy {id:08x}");
        }
        let pt = "Penis Tone";
        assert_eq!(abi_category_view(pt.as_ptr(), pt.len()), VIEW_PELVIS_CLOSE);
    }
}
