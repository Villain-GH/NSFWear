<a name="top"></a>

<h1 align="center">NSFWear</h1>

<h3 align="center">The optional adult add-on for Villain Wear.<br>Bare body layers, genital cards, and areola, lip and penis tone customizers, as one drop-in file.</h3>

<p align="center">
  <a href="https://github.com/Villain-GH/NSFWear/releases/latest"><img src="https://img.shields.io/github/v/release/Villain-GH/NSFWear?style=for-the-badge&label=release&color=b91c1c" alt="Latest release"></a>
  <a href="https://github.com/Villain-GH/NSFWear/releases"><img src="https://img.shields.io/github/downloads/Villain-GH/NSFWear/total?style=for-the-badge&label=downloads&color=2f855a" alt="Downloads"></a>
  <a href="https://github.com/Villain-GH/NSFWear/stargazers"><img src="https://img.shields.io/github/stars/Villain-GH/NSFWear?style=for-the-badge&color=ffd678" alt="Stars"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-8a5cff?style=for-the-badge" alt="License: GPL-3.0-or-later"></a>
  <br>
  <img src="https://img.shields.io/badge/adults-only-1f1f2e?style=for-the-badge" alt="Adults only">
  <img src="https://img.shields.io/badge/needs-Villain%20Wear%200.2.2%2B-1f1f2e?style=for-the-badge" alt="Needs Villain Wear 0.2.2 or newer">
  <img src="https://img.shields.io/badge/runs%20on-Windows%20%7C%20Linux%20(PengVIn)-1f1f2e?style=for-the-badge" alt="Runs on Windows and Linux (PengVIn)">
</p>

<p align="center"><b>
  <a href="#quick-install">Install</a> ·
  <a href="#what-it-adds">Features</a> ·
  <a href="#turning-it-off">Turning it off</a> ·
  <a href="#troubleshooting">Troubleshooting</a> ·
  <a href="https://github.com/Villain-GH/NSFWear/issues">Report a bug</a> ·
  <a href="#build-from-source">Source</a> ·
  <a href="https://github.com/Villain-GH/Villain-Wear">Villain Wear</a>
</b></p>

---

NSFWear is an optional add-on for **[Villain Wear](https://github.com/Villain-GH/Villain-Wear)**. Villain Wear on its own is SFW: its modesty guard never leaves the preview bare. With NSFWear installed beside it, Villain Wear shows an NSFW tab with the add-on's layers and customizers, and a Settings row to switch them off again.

- **Windows:** **`nsfwear.dll`**, beside `villain-wear.dll` in your launcher's `mods\` folder.
- **Linux:** a native PengVIn mod, **`libnsfwear.so`** in its own folder. You switch it on in the PengVIn Launcher's **Mods** tab.

**Download** from the **[latest release](https://github.com/Villain-GH/NSFWear/releases/latest)**:

| System | File |
|---|---|
| Windows | `nsfwear.dll` |
| Linux (PengVIn) | `NSFWear-v<version>-PengVIn.tar.gz` |

**Author:** Villain ([Villain-GH](https://github.com/Villain-GH))
**License:** GNU General Public License v3.0 or later (`GPL-3.0-or-later`)

## What it adds

### Body layers
- **Bare body layers** for Lucia and Jason, as cards on the NSFW tab, with presets and strip rules.
- **Vulva shapes A to D** for Lucia, one card each.
- **Penis shapes** for Jason: Flaccid, Flaccid (Alt Shape) and Extended.
- **Nipple cards** and the adult animations.

### Customizers (Linux)
- **Areola:** colour, size and softness, with 10 tones from light to dark.
- **Vulva Lips:** colour with the same 10 tones (Shape A for now).
- **Penis Tone:** recolours the penis to any of 10 skin tones, with Intensity, Brightness and Shading sliders.
- Each panel keeps its own pick. Picking a tone for the lips doesn't change the areola.

The customizers recolour the game's textures as they load, through PengVIn's texture hook, so they are off on Windows.

### Moving characters
Villain Wear's character files (Looks tab, Export) carry NSFWear's pieces and tones in an encoded block, out of the plain text. Importing the file on another install brings them back only where NSFWear is installed.

## Quick install

### Windows
1. Close the game.
2. Put **`nsfwear.dll`** in the same folder as `villain-wear.dll` (your launcher's `mods\` folder).
3. If Windows blocks it: right-click `nsfwear.dll`, choose **Properties** and tick **Unblock**.
4. Start the game and open Villain Wear. The NSFW tab is there.

### Linux (PengVIn)
1. Close the title.
2. In the PengVIn Launcher, open **Mods > Browse** and install NSFWear.
3. Switch NSFWear on in the **Mods** tab. Villain Wear has to be on too.
4. Start the title.

To install by hand instead, extract `NSFWear-v<version>-PengVIn.tar.gz` into your PengVIn mods folder (**Mods > Open folder** shows it), so you have `NSFWear/libnsfwear.so` and `NSFWear/mod.toml` in it. Before you switch to the version in **Browse**, delete that folder.

## Turning it off
- **For now:** Villain Wear's **Settings** page has an **NSFW content** row while NSFWear is installed. Switching it off hides the NSFW tab and its layers.
- **For good:** delete `nsfwear.dll` (Windows), or remove NSFWear or switch it off in the PengVIn Launcher's **Mods** tab (Linux). Villain Wear is SFW again.

## Troubleshooting
- **No NSFW tab:** check that NSFWear sits beside Villain Wear and that Villain Wear is 0.2.2-alpha.5 or newer. On Linux, both have to be on in the Launcher's **Mods** tab. Villain Wear's log (`villain-wear.log`) says at start whether it loaded the add-on.
- **Colours don't change on Windows:** expected. The customizers need PengVIn's texture hook.
- Report problems in [Issues](https://github.com/Villain-GH/NSFWear/issues) with your `villain-wear.log`.

## Build from source
```sh
cargo build --release                                  # Linux: target/release/libnsfwear.so
cargo build --release --target x86_64-pc-windows-msvc  # Windows: nsfwear.dll (MSVC toolchain or an xwin sysroot)
```
On Linux, put `libnsfwear.so` and `mod.toml` together in a `NSFWear` folder in your PengVIn mods folder.

<p align="right"><a href="#top">Back to top</a></p>
