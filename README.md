# VICBBE — Native CBBE / BodySlide & Naked Wardrobe for GTA 6

**Women Only Edition (`v1.0.0`)** — Currently focused on **Lucia, Mandy, and Vicki** (Jason wardrobe & male presets will be added in a future update).

Works on **both VODKA and LARP** (universal plugin DLL — no exe patching, compatible with **BBC Mods** and **VISF**).

---

## Features

1. **Native In-Game `WARDROBE → BODY STUDIO` Tab** (`mods/vi_body.dll`)
   - Live real-time body sculpting & preset switching directly inside GTA 6's Safehouse Wardrobe (keyboard, mouse, Xbox & DualSense controllers — instant live text & 3D body updates on Left/Right).
   - Native GTA 6 `Body_Shapes` morphs + bone sculpting + sculpted skin normal tiers (`Smooth`, `Athletic`, `Six-Pack Abs`, `Heavy`, or `Auto`).
   - Saves per-character auto-load presets for **Lucia**, **Mandy**, and **Vicky** (including world, cutscene, and VISF NPCs).
2. **Native In-Game `WARDROBE → OUTFITS → Naked` Option**
   - Appears natively right under `Underwear` and `Nightwear` inside the Safehouse Wardrobe `OUTFITS` tab for Lucia, Mandy, and Vicki.
   - Live 3D nude preview on hover; strips all 42 clothing, underwear, footwear, headwear, and accessory/jewelry slots atomically while preserving head, hair, eyes, skin, nails, piercings, body shape, and character-matched nipples/areolas/genitals.
   - Stays naked when switching over to **`BODY STUDIO`** to sculpt your body and after exiting the Wardrobe.
3. **Noob-Friendly `VI-Body-Preset-Installer.exe`**
   - Drag & drop (or browse) **any Skyrim CBBE / 3BA / BHUNP / UNP / OBody `.xml`, Nexus `.zip` archive, `.json`, or preset pack folder** straight into GTA 6!
   - **Additive & non-destructive:** adds new presets alongside your existing installed body types without wiping your library or assignments (only seeds the starter pack if your presets folder is empty).
   - **Live 200 ms hot-reload:** assign presets to Lucia, Mandy, or Vicky in the app and watch them update live in-game without restarting.
4. **Included 7-Preset Female Starter Pack** (`starter-presets/`)
   - `CBBE Curvy Hourglass`
   - `Bombshell Voluptuous`
   - `Fit Fantasy Body v3 - Preset` (calibrated from Skyrim CBBE 3BBB Body Amazing)
   - `Vicky Custom`
   - `Fit Athletic Six-Pack`
   - `Slim Petite`
   - `Thick & Soft Curves`

---

## Quick Install

### Option A: 1-Click via BBC Mod Manager (Recommended)
Install or update via **[BBC Mod Manager](https://github.com/fxceless/bbc-mods/releases/latest)** — includes `vi_body.dll`, the 7-preset female starter pack, and `VI-Body-Preset-Installer.exe`.

### Option B: Manual Install (VODKA or LARP)
1. Make sure you have the universal BBC Mods loader (`xinput1_4.dll` + `bbc_mods.dll`) installed in your VODKA root (or LARP `bin\`).
2. Download **`VICBBE-v1.0.0.zip`** from **[Releases](https://github.com/fxceless/VICBBE/releases/latest)** and extract it into your VODKA / LARP folder:
   - `mods/vi_body.dll`
   - `mods/body_studio/presets/*.json` (7 starter presets — only copy files you don't already have if upgrading)
   - `VI-Body-Preset-Installer.exe`
3. Launch the game and open any female character's **Safehouse Wardrobe**:
   - **`OUTFITS → Naked`** to preview & equip 100% nude.
   - **`BODY STUDIO`** tab to cycle presets (`Left / Right`) or scrub live body sliders.
   - Run **`VI-Body-Preset-Installer.exe`** anytime to drag & drop new Skyrim CBBE / 3BA / OBody `.xml` or `.zip` presets from Nexus Mods!

---

## Building From Source

Requires Rust (MSVC toolchain on Windows):

```powershell
cargo test
cargo build --release -p vi-body -p preset-installer
```

Outputs:
- `target/release/vi_body.dll`
- `target/release/VI-Body-Preset-Installer.exe`

---

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
