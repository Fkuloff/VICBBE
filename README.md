# VICBBE — Native CBBE / BodySlide, Face/Hair/Makeup Studio & Naked Wardrobe for an Xbox title

**Body Studio v1.5.3** includes a candidate fix for [OBody outfit and face restoration on Mandy and ambient NPCs](https://github.com/fxceless/VICBBE/issues/8). OBody now waits for assets and checks the restored outfit before clearing its backup. Keep your presets and grooming files. [Read the release notes](PATCH-NOTES.md).

To keep Jason's in-game muscle level, turn off **Jason Body Presets** under Pause → Mod Settings → Body Studio. Lucia keeps her selected preset. Jason's face edits remain active, and turning the switch back on restores his saved body preset.

Works on **both VODKA and LARP** (universal plugin DLL — no exe patching, compatible with **BBC Mods** and **VISF**).

> [!IMPORTANT]
> **No Support for Third-Party Mods or Other Frameworks:** We do **not** provide support or compatibility for other mods or other people's frameworks/loaders. Do **not** ask or open issues requesting support for external mods or frameworks — it will not happen.

---

## Features

### Body Studio categories

Use **Character Swap** to mix compatible faces, hair and bodies. Each character keeps a separate selection. The wardrobe has nine Body Studio categories.

1. Presets
2. Character Swap
3. Face, Skin & Eyes
4. Hair, Brows & Lashes
5. Makeup, Lips & Nails
6. Piercings & Grills
7. Tattoos
8. Body Shape & Morphs
9. Skin Details & Body Hair

### Appearance and preset fixes

- Live clothing previews retain more of your custom appearance. Hair, tattoos, piercings and accessories restore more reliably after outfit changes and reloads.
- Outfit filtering follows the active character. Mixed clothing and the Naked option coordinate with the bundled wardrobe component.
- Preset saves, renames and deletes handle conflicts more safely. OBody keeps Back inside its menu, reports save errors and retries when the selected character is ready.
- Lucia may briefly appear without hair when leaving the wardrobe. Jason's new hairstyle may still appear a moment late.

### Features in the wardrobe

1. **Native In-Game `WARDROBE → BODY STUDIO` Tab** (`mods/vi_body.dll`)
   - Live real-time body sculpting & preset switching directly inside the game's Safehouse Wardrobe (keyboard, mouse, Xbox & DualSense controllers — instant in-place live text & 3D body updates on Left/Right without losing slider focus).
   - Native **`Save New Preset`**, **`Save Preset`**, and **`Delete Custom Preset`** buttons right inside the Wardrobe **`BODY STUDIO`** menu (plus **`Save as New Preset`** in Pause Menu → `Mod Settings` → `Body Studio`) so you can create, save, and manage multiple custom presets in-game.
   - native in-game `Body_Shapes` morphs + bone sculpting (including **Calf Hyper Bone**) + sculpted skin normal tiers (`Smooth`, `Athletic`, `Six-Pack Abs`, `Heavy`, or `Auto`) + **WIP Native Skin Overlays** (**Cellulite**, **Stretchmarks**, **Tanlines / Sunburn**) and **3D Strand Body Hair** (**Pubic Hair** & **Armpit Hair** with 22 native hair colors).
   - **Strict gender separation:** female presets & sliders are strictly isolated to **Lucia, Mandy, and Vicki**, while male presets & sliders (including male musculature + anatomy) are strictly isolated to **Jason**.
   - Saves per-character auto-load presets for **Lucia**, **Mandy**, **Vicky**, and **Jason** (including world, cutscene, and VISF NPCs).
2. **Native In-Game `WARDROBE → OUTFITS → Naked` Option (100% Standalone Anatomy)**
   - Appears natively inside the Safehouse Wardrobe `OUTFITS` tab for **Lucia, Mandy, Vicki, and Jason**.
   - Live 3D nude preview on hover; strips all 42 clothing, underwear, footwear, headwear, and accessory/jewelry slots atomically while preserving head, hair, eyes, skin, nails, piercings, and body shape.
   - **Automatic standalone pack streaming & genital whitelisting** (no VISF required): streams and equips exact character-matched 3D nipples, areolas, pubic hair, and skin-tone-matched vaginas for **Lucia** (`0xC4A5_0FF5` / `0x5BA5_864B`), **Mandy** (`0x768F_20FB` / `0x1EE1_EFB2`), and **Vicki** (`0xC4F3_ABEA` / `0xB6EB_5CA8` / `0x0D0F_4C0D` / `0xCE4D_EE0E`).
   - Stays naked when switching over to **`BODY STUDIO`** to sculpt your body and after exiting the Wardrobe.
3. **VI OBody — Native Real-Time NPC Body Switcher & World Auto-Distribution**
   - Stare at any female NPC in the world (or open on yourself as Lucia / Mandy / Vicki) and press **`O`** on keyboard or **`LB + D-Pad Down`** on controller to open the game's native floating scrollable CBBE preset list right in free-roam.
   - Scroll to preview every installed CBBE preset live in real time while the targeted NPC holds still in front of you; press **`A` / `Enter` / Click** to apply, **`B` / `Esc`** to cancel and revert cleanly, or use **`Save Preset For This NPC Model`**, **`Random`**, **`Switch Target`**, and **`Vanilla Stock`**.
   - Customize keybinds, stare range, hold-still, and optional **World Auto-Distribution (Female NPCs)** directly under **Pause Menu → `Mod Settings` → `OBody: NPC Switcher`**.
4. **Noob-Friendly `VI-Body-Preset-Installer.exe`**
   - Drag & drop (or browse) **any Skyrim CBBE / 3BA / BHUNP / UNP / HIMBO / OBody `.xml`, Nexus `.zip` archive, `.json`, or preset pack folder** straight into the game!
   - **Additive & non-destructive:** adds new presets alongside your existing installed body types without wiping your library or assignments (only seeds the starter pack if your presets folder is empty).
   - **Live 200 ms hot-reload:** assign gender-matched presets to Lucia, Mandy, Vicky, or Jason in the app and watch them update live in-game without restarting (and newly imported female presets appear live in OBody too).
5. **Included 14-Preset Starter Pack** (`starter-presets/` — 9 Female + 5 Male)
   - **Female (Lucia / Mandy / Vicki):** `CBBE Curvy Hourglass`, `Bombshell Voluptuous`, `Fit Fantasy Body v3 - Preset`, `Vicky Custom`, `Fit Athletic Six-Pack`, `Slim Petite`, `Thick & Soft Curves`, `Lucia Steroid Bodybuilder (Lv5)`, `Female Jacked Bodybuilder`
   - **Male (Jason — WIP):** `Jason Muscular Bulk`, `Jason Shredded Athletic`, `Jason Heavy Brawler`, `Jason Lean Runner`, `Jason Hung Alpha`

---

## Required One-Time Patch: Mandy Chest Areolas (Required for BOTH VICBBE & VISF)

- **Lucia & Vicki:** Full nude anatomy (nipples, areolas, and skin-tone-matched vagina) works **100% automatically out of the box** — zero texture patches required.
- **Mandy:** VICBBE automatically streams, whitelists, and equips Mandy's 3D nipples (`0x768F_20FB`) and skin-tone-matched vagina (`0x1EE1_EFB2`), **but** stock game ships Mandy's chest diffuse texture (`#988` inside `data\ttdb\peds\ttdb_peds_1_3.ttpf`) with smooth, unpainted skin over the chest area.
- **Required for BOTH `VICBBE` standalone and `VISF`:** Run **`Mandy-Areola-Patcher.exe`** (available in **[VISF Releases](https://github.com/fxceless/VISF/releases/latest)**) — **or** click **Apply Mandy Areola Patch** inside **[BBC Mod Manager](https://github.com/fxceless/bbc-mods/releases/latest)** — **once** (takes ~2 seconds, saves `ttdb_peds_1_3.ttpf.bbc-orig`, 1-click Restore anytime). Apply it once and **both** `VICBBE` and `VISF` automatically use the patched chest areolas.

---

## Quick Install

### Option A: 1-Click via BBC Mod Manager (Recommended)
Close the game and open BBC Mod Manager with your existing VODKA or LARP folder selected. With auto-update enabled, the manager checks online and installs the new mod pack. Otherwise, choose **Update Mods**. Check that mod support shows **v0.7.69**. Updating the manager app itself is a separate step. [Get BBC Mod Manager](https://github.com/fxceless/bbc-mods/releases/latest). The mod pack already includes Body Studio, the starter presets and the preset installer.

### Option B: Manual Install (VODKA or LARP)
1. Update the universal BBC Mods loader and wardrobe component to [BBC Mods v0.7.69](https://github.com/fxceless/bbc-mods/releases/tag/v0.7.69) for the full mix-and-match and unequip features.
2. For standalone installation, download [VICBBE-v1.5.3.zip](https://github.com/fxceless/VICBBE/releases/tag/v1.5.3) and copy the files with the game closed.
   - Place the plugin at `mods/vi_body.dll` on VODKA or `bin/mods/vi_body.dll` on LARP.
   - `mods/body_studio/presets/*.json` (14 starter presets — only copy files you don't already have if upgrading)
   - Put `VI-Body-Preset-Installer.exe` in the launcher folder.
3. *(Required once for Mandy's chest areolas — needed for both `VICBBE` and `VISF`):* Run **`Mandy-Areola-Patcher.exe`** (or click **Apply Mandy Areola Patch** in BBC Mod Manager).
4. Launch the game and open **Lucia's or Jason's Safehouse Wardrobe**:
   - **`OUTFITS → Naked`** to preview & equip 100% nude.
   - **`BODY STUDIO`** tab to cycle presets (`Left / Right`), scrub live body sliders, and click **`Save New Preset`** or **`Save Preset`** to create/save your own custom presets right inside the menu.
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
