# Wear_NSFW

Optional, standalone drop-in NSFW add-on mod for **Villain Wear** on **PengVIn**.

**Author:** Villain ([Villain-GH](https://github.com/Villain-GH))  
**License:** GPL-3.0-or-later

## Install
1. Copy `dist/Wear_NSFW/` (`mod.toml` + `libwear_nsfw.so`) into PengVIn's `/mods` (or `/mods/plugins`) folder.
2. Launch PengVIn — Villain Wear automatically detects `Wear_NSFW` and unlocks the NSFW tab, bare body layers, Areola & Vulva Lips customizers, and adult animations.

## Uninstall
Delete `Wear_NSFW/` from `/mods` (or set `enabled = false` in `mod.toml`) to return Villain Wear to 100% SFW.

## Build from Source
```bash
cargo build --release
cp target/release/libwear_nsfw.so dist/Wear_NSFW/
```
