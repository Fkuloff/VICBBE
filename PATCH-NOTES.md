## VICBBE v1.3.0 (WIP) — Calf Bone + Native Skin Details (Cellulite, Stretchmarks, Tanlines) & 3D Body Hair

- **Native Skin Overlays (WIP — Live in Wardrobe `BODY STUDIO` & Pause Menu → `Mod Settings` → `Body: Skin & Hair`):**
  - **Cellulite (`0–100%`):** native GTA 6 lower-body tangent-normal dimpling (`0xA4C3_F474`) on thighs, hips, and glutes.
  - **Stretchmarks (`0–100%` + Area selector):** native pure-normal stretchmarks (`Hips & Thighs`, `Hips & Butt`, or `Full Body`).
  - **Tanlines & Sunburn (`0–100%` + Style selector):** native Mode 4 chromophore silhouettes (`Bikini`, `Halter Bikini`, `Tank & Shorts`, `Crop & Bikini`, `Sunburn Bikini`) dynamically calibrated at runtime against each character's real `CSkinTone` (`0x1427BE5E0` / `0x1427BE570`) and GTA 6's `skinalbedolut` 3D LUT — producing warm golden-bronze tanlines across Mandy, Vicky, Lucia, and Jason while leaving native Mode 5 areolae/nipples 100% untouched.
- **Native 3D Strand Body Hair (WIP — Live in Wardrobe `BODY STUDIO` & Pause Menu → `Mod Settings` → `Body: Skin & Hair`):**
  - **Pubic Hair (`Default`, `Shaved`, `Light`, `Natural`, `Full Bush`) + 22 Native Hair Colors:** equips native GTA 6 3D pubic hair strands (`0x7E84_3F4D`, `0x1058_A252`, `0x3ABE_D547` / male `mr1` variants) with live `ResolveStrandHair` (`0x053F_FD00`) color-set overrides.
  - **Armpit Hair (`Default`, `Shaved`, `Stubble`, `Light`, `Regular`, `Thick`) + 22 Native Hair Colors:** equips native 3D armpit hair (`0x86E0_5E94` / male `mr1` variants) with native `Shave_Bodyhair` trim length presets, `lod_presets` thickness scaling, and cached head-hair color fallback.
- **Stage 1 Calf Sculpting & Lower-Body Slider Fixes:**
  - Added **`Calf Hyper Bone`** (`BM_L_Calf` / `BM_R_Calf` radial bone scaling with child bone propagation and `GM_L01_*_Calf*` garment refit) alongside uncapped `gcweightcalf` / `gcmusclecalf` ranges.
  - Fixed lower-body & tone sliders not visibly refreshing normal tiers (`LookupFlex31266` + `ApplyBodyshape` rig sync) and removed the 100% slider clamp bug.
- **Full Compatibility Preserved:** includes **VI OBody** (v1.2.0 native real-time NPC body switcher & world auto-distribution) and **Jason Wardrobe Body Studio (WIP)** (v1.1.0) with strict male/female preset isolation.

---

## VICBBE v1.2.0 — VI OBody Native Real-Time NPC Body Switcher & World Auto-Distribution

- **VI OBody Native Floating NPC Preset Switcher (`O` on Keyboard / `LB + D-Pad Down` on Controller):**
  - Look directly at any female NPC in the world (street NPCs, club/Fappages NPCs, story characters — or yourself when playing as Lucia, Mandy, or Vicki) and press **`O`** (or **`LB + D-Pad Down`**) to open GTA 6's native translucent floating scrollable list (`generic_dynamic_list`) while keeping the NPC live in 3D right in front of you.
  - **Real-time live morph preview:** scrolling through installed CBBE presets morphs the targeted NPC live on every row highlight (`EV_ITEM_FOCUSED`) with native Keyboard, Mouse, Xbox, and DualSense controls; pressing **`A` / `Enter` / Click** commits the preset and closes cleanly, while **`B` / `Esc` / Right-Click** cancels and restores her exact original vanilla/pre-preview body shape.
  - **Hold Targeted NPC Still:** gently pauses only the targeted NPC while you browse presets so she doesn't walk away mid-preview (configurable toggle).
  - **In-window actions:** `Random Installed CBBE Preset`, `Save Preset For This NPC Model` (persisted in `mods/body_studio/obody.json` by `model_key64` or `assignments.json` for story slots), `Switch Target` (toggle between stared NPC and playable female character), and `Vanilla Stock (Reset)`.
- **Optional OBody World Auto-Distribution & Pause Menu → `Mod Settings` → `OBody: NPC Switcher` Tab:**
  - Configure Keyboard Keybind, Controller Combo, Max Stare Range (`6–20 m`), Hold Targeted NPC Still, **World Auto-Distribution (Female NPCs)** (deterministic per-NPC preset variety across spawned ambient female NPCs with optional blacklist in `obody.json`), and Clear Saved NPC Models.
- **Strict Gender Isolation Preserved Across All World NPCs:**
  - Enforces `is_compatible_with_gender` across every OBody preview, per-instance override, saved model assignment, and auto-distribution path so male/Jason presets never appear on female NPCs and female presets never apply to male peds.

---

## VICBBE v1.1.0 — Jason Body Studio (WIP) & Strict Gender Isolation

- **Native Jason Safehouse Wardrobe `BODY STUDIO` & `OUTFITS → Naked` (WIP):**
  - Injects natively into **both** GTA 6 Safehouse Wardrobe catalog roots: Jason (`0x5843_69CB`) and Lucia / Mandy / Vicki (`0xD1F7_F979`).
  - Jason's `BODY STUDIO` tab provides **34 male-only rows** (pecs, chest fullness, shoulders, back/lats, neck/traps, biceps, triceps, forearms, abs/core, obliques, belly/waist, love handles, glutes, hips, thighs, calves, waist/thigh bone scale, plus male anatomy: penis length/girth/head & scrotum size, skin normal tier, uncapped limits, and Save/Create/Delete Preset).
  - Native `OUTFITS → Naked` works cleanly on Jason as well as Lucia, Mandy, and Vicki — including equipping Naked and tabbing directly back to `BODY STUDIO` to sculpt live at 60 FPS.
- **Strict Male / Female Preset & Slider Isolation:**
  - Female presets (`Lucia`, `Mandy`, `Vicky`) can no longer appear on or apply to `Jason`, and male presets (`Jason`) can no longer appear on or apply to `Lucia`, `Mandy`, or `Vicky` — enforced across Wardrobe `BODY STUDIO`, Pause Menu → `Mod Settings` → `Body Studio`, `VI-Body-Preset-Installer.exe`, and `state::effective_preset()`.
  - Female `BODY STUDIO` shows **31 female-only rows** (zero male anatomy sliders); male `BODY STUDIO` shows **34 male-only rows** (zero female breast morphs/bones).
- **5 Built-In Jason Male Starter Presets** (`starter-presets/` + auto-seeded additively without touching existing user presets):
  - `Jason Muscular Bulk`, `Jason Shredded Athletic`, `Jason Heavy Brawler`, `Jason Lean Runner`, and `Jason Hung Alpha`.
- **`VI-Body-Preset-Installer.exe`:**
  - Supports **Jason** (male HIMBO / BodySlide `.xml` / `.zip` / `.json`) alongside **Lucia, Mandy, and Vicki** (female CBBE / 3BA / BHUNP / UNP / OBody) with gender-filtered character pickers.

---

## VICBBE v1.0.2
- Fixed Wardrobe slider focus snap-back and added in-menu `Save New Preset`, `Save Preset`, and `Delete Custom Preset` buttons.

---

## VICBBE v1.0.1
- Standalone nude pack streaming, `0x92f4b557` genital whitelisting, Vicki tanned genitals, and Mandy Areola Patch documentation.

---

## VICBBE v1.0.0
- Initial release: native Safehouse Wardrobe `BODY STUDIO` tab, native `OUTFITS → Naked`, 7-preset female starter pack, and `VI-Body-Preset-Installer.exe`.
