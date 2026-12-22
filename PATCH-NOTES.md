## VICBBE v1.5.3 — OBody outfit and face restoration

The [reporter of #8 confirmed the fix](https://github.com/fxceless/VICBBE/issues/8#issuecomment-7931464778) with BBC Mods v0.7.73 and Body Studio v1.5.3. Mandy’s face stayed intact and her original outfit returned. The same ambient NPC redressed after every toggle cycle at a normal pace, without a **Retry restore** prompt.

- **Preparing...** means OBody is waiting for assets. Press again to cancel before the outfit changes. OBody cancels incomplete clothing requests that could drop the head or other original pieces.
- **Restoring...** keeps the original outfit saved while the game finishes applying changes. OBody checks the restored pieces and colors twice before releasing the backup. If **Retry restore** appears, keep the NPC nearby and select it again.

Close the game and replace `vi_body.dll` in `mods` for VODKA or `bin/mods` for LARP. Keep your presets and grooming files. Start with an intact outfit. This update cannot recover an outfit lost in an earlier session.

---

## VICBBE v1.5.2 — Body Studio wardrobe stability

Body Studio now uses smaller clothing lists for its wardrobe sliders. This reduces script memory use and may prevent a crash shortly after loading a save with a customized character.

**Keep your presets, outfits and grooming files.** No reset or reinstall is needed. The update keeps worn clothing first when choosing which items make a slider visible.

If the crash returns or a slider disappears, please include your launcher version, `vi-body.log`, `bbc-mods.log` and the latest game crash report with your bug report. Copy the logs before restarting the game.

---

## VICBBE v1.5.1 — Jason body controls, clothing stores and stability

- **Keep Jason's in-game muscle level.** In Pause → Mod Settings → Body Studio, turn off **Jason Body Presets** to keep his physique while Lucia uses her own preset. Turning the switch back on restores the selected preset. Face edits stay active independently.
- **Vanilla Stock (Off)** now uses the game's current physique when you switch away from a custom body. Face-only edits leave muscle controls and automatic skin normals alone.
- **Clothing stores** now keep the active character's preset while you browse, preview or buy clothes. Body Studio checks the visible wardrobe rows before using preset controls.
- **Uncapped Slider Limits** follows the selected preset. Loading settings no longer saves a new Custom preset for that option.
- **Crash mitigation.** Body Studio now lets the game process accessory removals during outfit changes. Some scripted scenes may temporarily remove accessories. This addresses a suspected trigger for [issue #79](https://github.com/fxceless/bbc-mods/issues/79). The reported crash still needs confirmation from affected players.

---

## VICBBE v1.5.0 — Character Swap, Nine Body Studio Categories & Appearance Fixes

**Character Swap** lets you choose a compatible face, hair and body independently. You can keep a different mix for each character and save the mix with a face preset.

### Nine categories in Body Studio

1. Presets
2. Character Swap
3. Face, Skin & Eyes
4. Hair, Brows & Lashes
5. Makeup, Lips & Nails
6. Piercings & Grills
7. Tattoos
8. Body Shape & Morphs
9. Skin Details & Body Hair

### Appearance and presets

- Clothes update as you browse. The preview keeps more of your current look, including the custom face, hair, tattoos and unrelated clothing, during rapid changes.
- Hair selections, salon changes, tattoos, piercings and accessories restore more reliably across outfit changes and reloads. The active character's appearance stays separate from the other character's settings.
- Outfit filtering follows the active character. The Naked option coordinates with the wardrobe so the previous outfit does not keep coming back.
- Body and face presets have safer save, rename and delete handling. A failed rename keeps the original, and name collisions and NPC assignments are handled more carefully.
- OBody handles Back within its own menu, reports failed saves and retries appearance changes when the target becomes available.

**Known issue.** When leaving the wardrobe, Lucia may briefly appear without hair or Jason's new hairstyle may appear a moment late.

### Updating

For the complete wardrobe changes, use [BBC Mods v0.7.62](https://github.com/fxceless/bbc-mods/releases/tag/v0.7.62) with the game closed. The bundle includes Body Studio v1.5.0, the mixed-outfit fixes and the Mandy and Vicki Outfit Unequip Options. The standalone Body Studio ZIP only updates Body Studio. When updating manually, keep your existing presets.

---

## VICBBE v1.4.5 — Persistent Piercings, Tattoos, Hair & Accessories Across Outfits and Save Reloads

- **Fixed Body Studio Piercings, Earrings, Tattoos & Hair Resetting on Outfit Switches and Save Reloads:**
  - Persisted Body Studio piercings, earrings, tattoos, and grooming pieces across Safehouse, Car, and Store Wardrobe outfit changes as well as save reloads (`grooming_state.json`), while keeping Clothing Store / Salon / Tattoo Parlor purchases synced cleanly on shop exit.
  - Added Wardrobe-exit settle coordination so `SHOP_MENU` preview-ped despawns and outfit saves never race or overwrite Body Studio edits.
- **Fixed Earbuds, Glasses/Shades, Hats & Other Accessories Being Stripped Automatically on Save Reload and Indoors:**
  - Added a native engine accessory guard (`accessory_guard.rs`) that blocks vanilla GTA 6's automatic interior, animation, and post-reload accessory stripping (`REQ_REMOVE`, `REQ_REMOVE_BY_TAG`, `REQ_REMOVE_SLOT`, `RemoveItemFromPedAndInventory`, `TakeOffSlotSafe`, `RemoveHeadphones`) for earbuds, headphones, glasses/shades, specs, hats, masks, necklaces, watches, bracelets, rings, scarves, gloves, and bags.
  - Captures save-loaded accessories directly from the game's real save loader and restores any dropped by post-load scripts, while keeping **manual unequipping** in the Wardrobe, Clothing Shops, Weapon/Items Wheel, `OUTFITS -> Naked`, and BBC Undress working 100% natively.

---

## VICBBE v1.4.4 — Wardrobe Outfit Save Fix & Grooming/Skin Tone Persistence

- **Fixed Safehouse Wardrobe Outfit Saving Locked (`"Current outfit can't be saved"` / Padlock `🔒`, Fixes `bbc-mods#62`):**
  - Separated the injected `OUTFITS -> Naked` (`0xBEBE_90A0`) node onto its own dedicated standard-clothing (`0x04D4_C7F4`) non-worn item buffer instead of sharing `Body Studio`'s multi-tab clothing & accessory pool.
  - Hooked `GET_CATALOG_ITEMS` (`0x143E9B7A0`) and `GET_CATALOG_ITEMS_BY_HASH` (`0x143E9BF10`) to live-filter `OUTFITS -> Naked` against all currently worn pieces/variants on both the player ped and Wardrobe preview clone, preventing `08d17348` (`FN_806c52` / `FN_806c1c`) from false-locking `Current Outfit` when wearing tops, bottoms, shoes, or accessories (hats, glasses, necklaces, earrings, watches, bracelets) on both Jason and Lucia.
- **Fixed Grooming & Skin Tone Persistence Across Wardrobe Edits & Save/Load:**
  - Restricted Body Studio `put_pieces_atomic` writes during active Safehouse Wardrobe sessions strictly to the onscreen Wardrobe preview clone ped (`ped != player_ped`), syncing committed edits to `player_ped` cleanly on Wardrobe exit so `ShopController` / `OUTFIT_TBL` stays in sync when saving outfits.
  - Added `IsBodySlot` (`0x1411D6060`) Wardrobe grooming guard & post-Wardrobe sync so hair, Clean Shaven, makeup, and skin tone stay persistent across clothing changes and save/load transitions.

---

## VICBBE v1.4.3 — Eye Color Fix, Separate Chest/Arm Hair, Male Makeup & Grooming, Skin Tone Persistence & Tanlines

- **Fixed Eye Color Swapping (Procedural Eye Override + Variation Cache Bypass):**
  - Hooked `SubmitPedEyes` (`0x0512_8FF0`) to clear the per-ped `t136` procedural eye preset index (`v49 = -1`) for tracked story protagonists whenever a non-Default `EyeColor` is selected, preventing Jason's stock procedural blue preset (`0xa1c395d3`) from overriding `diffusetex` while preserving full native corneal refraction, pupil dilation, sclera tinting, and instant revert to `Default`.
  - Salted `HashVariationItems` (`0x01C7_5040`) deterministically on appearance/hair changes and removed the stale material-override flag write so `ResolvePieceAssets` and `BindCompTextures` always stream and bind the selected iris texture cleanly.
- **Separated Jason Chest Hair & Arm Hair + Armpit/Pubic Hair Fixes:**
  - Added independent **`Chest Hair`** and **`Arm Hair`** toggles on Jason driven natively on GPU via `GetHairCutMask` (`0x0556_7FB0`) using disjoint verified `SLOT_BODYUPPERS` subgroup masks (`UPPER_CHEST_HAIR_MASK` / `UPPER_ARM_HAIR_MASK`) so you can keep chest hair without arm hair or arm hair without chest hair without touching armpit strands.
  - Includes armpit hair apply/visibility/arms-up preview and distinct **Natural** vs **Full Thick Bush** pubic hair tiers.
- **Fixed Skin Tone Persistence & Save-Reload Safety:**
  - Persisted selected `SLOT_SKINTONE` across clothing changes, outfit swaps, and save reloads with a post-spawn settle delay so newly loaded saves never crash from overlapping async ped composes.
- **Unlocked Unisex Makeup for Jason, `Clear All Makeup` & Jason Clean Shaven:**
  - Unlocked full mix-and-match makeup options (eyeshadow, eyeliner, foundation, blush, lipstick, lip gloss, lip liner) on Jason alongside Lucia, Mandy, and Vicki.
  - Added a 1-click **`Clear All Makeup`** option for both male and female characters and fixed **`Clean Shaven`** on Jason so beards/stubble remove completely.
- **Fixed Cellulite/Stretchmarks Separation & Male / Dark-Skin Tanlines:**
  - Separated Cellulite and Stretchmarks onto pure single-layer Mode-6 presets so adjusting stretchmarks no longer forces cellulite to 100%.
  - Added verified male-only tanline & sunburn silhouettes (`Shirtless & Trunks`, `Shirtless & Boardshorts`, `Tank & Shorts`, `T-Shirt & Shorts`, `Beach Sunburn`) for Jason and calibrated Mode-4 melanin contrast for dark skin tones.

---

## VICBBE v1.4.2 — VI OBody Overhaul & Make NPC Naked Toggle

- **NEW — Native `Make NPC Naked` Toggle Inside VI OBody (`ON` / `OFF`):**
  - Added a dedicated **`Make NPC Naked`** (or **`Make Naked`** when targeting yourself) toggle right below `Random Preset` in VI OBody.
  - Snapshots the targeted ped's exact worn outfit, strips all 42 clothing/underwear/footwear/accessory slots atomically, and applies skin-tone-matched nude anatomy for **Lucia**, **Mandy**, **Vicki**, and all 4 ambient female skin-tone tiers (`613`-entry head hash lookup table with automatic main-thread nude pack preloading on `EveryFrameStream`).
  - Added a per-NPC `APPLY_OUTFIT` re-dress guard (never blocking the local player's Wardrobe or Clothing Stores) so companion NPC Lucia stays naked instead of snapping her clothes back on every ~300 ms, and restores the exact saved pre-strip outfit when toggled back `OFF`.
- **NEW — Inline `Save New Preset (Type Name)` Directly Inside VI OBody:**
  - Added Wardrobe Body Studio's inline native preset naming directly inside OBody (full keyboard typing + controller character picker, blinking cursor, and input swallowing) so you can type a custom name and save any NPC's body preset on the spot.
- **VI OBody Selection, Persistence & Coexistence Fixes:**
  - Changed OBody browsing to **select-only**: hovering presets no longer mutates the NPC's body; clicking/pressing `A` / `Enter` applies and persists the preset to disk while keeping the OBody menu open.
  - Fixed companion Lucia disappearing when closing OBody by never freezing story protagonists' `aiTaskTree` in `HELD_NPC_PED`.
  - Moved all `vi_body` local `CTheText` and datamodel hashes to the disjoint `0xBEBE_9000..=0xBEBE_97FF` range, eliminating the hash collision that overwrote VISF Pester phone app names.

---

## VICBBE v1.4.1 — Barber Shop & Non-Wardrobe Shop Fix

- **Fixed Barber Shop Hairstyle Selection Equipping Body Studio Preset on Jason:**
  - Added immediate Safehouse Wardrobe / Body Studio teardown in `GET_CATALOG_SUBCATEGORIES` (`hook_cat_subcats`) whenever any non-wardrobe shop catalog is queried (Barber Shop `0x50D3_744E` / `0xE993_EC0D`, Hair Salons, Nail Salons, Clothing Stores, and Tattoo Parlors).
  - Fixed `cat_list_contains_hash` reading `cl[3]` (`+0x18`, always `0`) instead of `cl[1]` (`+0x08`, `elems_ptr`) and gated `on_ui_event_cb` so non-wardrobe `CategoryList` updates can never remap Jason's `body_tab_idx` onto Barber Shop tabs.
  - Added an authoritative live `SHOP_ROOT` `ItemSource` verification guard in `hook_ui_push_event` and `tick` so `SHOP_MENU` `Select` / `Adjust` / `Option` inputs are never swallowed or routed into `select_row()` outside the Safehouse Wardrobe `BODY STUDIO` tab.
  - Added `wardrobe_naked::on_non_wardrobe_catalog()` cleanup so Naked Wardrobe session state never lingers into shops or salons.

---

## VICBBE v1.4.0 — Full Hair, Makeup, Facepaint, Tattoos, Piercings, Ethnicity & Skin Shade Studio + Jason Bodybuilder Lv5

- **Full Native Salon & Grooming Studio Inside Safehouse Wardrobe `BODY STUDIO` (with Native Salon Zoom Camera):**
  - **Native Salon Face-Zoom Camera:** Automatically transitions to the game's real salon/barbershop close-up face camera (`wardrobe_cam.rs`) whenever hovering hair, makeup, facepaint, piercings, eyes, lips, or ethnicity rows, and zooms smoothly back out for body sliders.
  - **All Player + NPC Hairstyles (Strictly Gender-Isolated):** Full access to `231` female and `257` male hairstyles plus `52`/`63` hair colors and Jason facial hair styles & colors, right inside `BODY STUDIO`.
  - **Fully Mix-and-Match Makeup & Nails:** Independent rows for **Full Makeup Presets**, **Eyeshadow**, **Eyeliner**, **Face / Foundation**, **Blush**, **Lipstick**, **Lip Gloss**, **Lip Liner**, **Eyebrow Styles & 305 Eyebrow Colors**, **Eyelashes & Lash Colors**, **Fingernails**, and **Toenails**.
  - **Gender-Isolated 3D Lip Sculpting (`FaceEngine` DOFs):** Real 3D lip shape presets (`face_lips.rs`), strictly isolated between female and male characters.
  - **Native Layer-0 Facepaint (`CPedDecoration` / `PS_DecorationBlend`):** `15` native facepaint styles, `21` custom linear RGB colors, `4` cosmetic PBR finishes (**Glossy**, **Wet Gloss**, **Satin**, **Matte**), and `0–100%` opacity — rendered natively underneath all retail makeup so lipstick, eyeshadow, eyeliner, and blush layer cleanly on top of every facepaint style without flour grain.
  - **Separated Earrings, Piercings & Teeth/Grillz:** Independent mix-and-match rows for **Earrings**, **Earlobe**, **Left/Right Upper Ear**, **Nose**, **Lip**, and **Left/Right Eyebrow** piercings, plus **Teeth / Grillz** with live automatic mouth-open preview while browsing.
  - **Full-Body Native Tattoos:** Independent zone rows for **Head / Neck**, **Left Arm**, **Right Arm**, **Hands / Fingers**, **Chest**, **Back**, **Left Leg**, and **Right Leg** (`CPedDecoration` coexistence keeps facepaint intact alongside tattoos).
- **Ethnicity / Race, Body Skin Shade, Skin Tone & Iris Eye Colors (Lucia, Mandy, Vicky & Jason):**
  - **6 Ethnic Head Skin Sets** (`African`, `East Asian`, `Caucasian`, `Hispanic / Latino`, `Middle Eastern`, `South Asian`), **6 Body Skin Shades** (`Porcelain Fair`, `Light`, `Warm Golden`, `Olive / Medium`, `Rich Brown`, `Deep Ebony`, plus `Match Ethnicity`), **132 Native Skin Tones**, and **13 Native Iris Eye Colors**.
  - **Seamless Head-to-Toe & Full Nude Anatomy Matching:** Matches head, neck, torso, legs, 3D nipples (`SLOT_BODYNIPPLES`), female genitals (`SLOT_FEMALE_GENITALS`), and male genitals (`SLOT_MALE_GENITALS`) cleanly while preserving original normal/spec maps, muscle definition, and tattoos.
  - **Full `Mandy-Areola-Patcher` Compatibility Across Every Shade:** Keeps Mandy's patched `27d85c83d55837f1` intact on `Default` and `Light` / `Caucasian`, uses clean unpatched Light skin (`0xD226_1FF5_75ED_0C50`) for Lucia & Vicky so they never double-stack areolas, injects native `fr1` Mode-5 areolas (`0x961F_56BD`) for Mandy on the other 5 shades, calibrates Mode-5 areola color (`PackMode5Overlays`) without altering original shape/mask/UVs, and matches dark-skin vulva overlays (`0xDDD2_3F50` / `0x775F_AC07`) seamlessly.
- **Jason Bodybuilder Lv5 & Jacked Male Body Types:**
  - Proportionate male Level 5 steroid/bodybuilder normals & jacked male NPC body presets for Jason (strictly male-isolated).
- **Independent Custom Face Presets + On-Screen Naming:**
  - Save, name/rename, load, and delete **Face Presets** (hair, makeup, lips, facepaint, piercings, grillz, eyes, ethnicity, skin shade) independently from **Body Presets**, plus custom naming for Body Presets so switching body types never wipes your face look.

---

## VICBBE v1.3.2 — Native Body Sweat & Glossy Body Oil (All Characters)

- **Native Body Sweat (`0–100%`, Live Per-Frame — Zero Reload):**
  - Hooked `UpdatePedShaderInstance` (`0x050B_59F0`) + `MarkInstanceBufDirty` (`0x050B_6BD0`) to drive the game's native per-ped sweat shader parameter (`3b316b01 + 0x6C`), activating `MS_PedTransformPreSkinD` vertex-masked sweat and `PS_DeferredPedTexturedNC` Mode 9 anatomical sweat zones & glistening clearcoat sheen without soaking clothes.
  - Updates immediately as you slide `0–100%` and automatically restores natural gameplay sweat & drying at `0%`.
- **Native Body Oil (`0–100%`, Skin-Only Glossy Film):**
  - Injects the game's native Skin Overlay Mode 7 roughness presets (`0x9E0C_FF2E` Upper, `0x8542_9D5C` Lower, and `0x33C3_BE42` Head/Neck at `55%` strength for a seamless neck transition) and hooks `PackMode7Overlays` (`0x00AD_1D90`) to apply retail mirror-gloss roughness (`0x37A5_9AD2_8D73_8CAD`, mean `0.028`) uniformly across skin only (never clothes, hair, or skin albedo) with zero waist or neck seams.
- **Full Native UI & Preset Persistence (Lucia, Mandy, Vicky & Jason):**
  - Added **`Body Sweat`** and **`Body Oil`** sliders (`0–100%`, KB+M & controller) to Safehouse Wardrobe → **`BODY STUDIO`** (`53` female rows) and Pause Menu → **`Mod Settings → Body: Skin & Hair`**, persisted in presets and stackable cleanly together.

---

## VICBBE v1.3.1 — Lucia Steroid Bodybuilder (Lv4 & Lv5 Native Normals, Full Female Muscle Sliders & Buff Starter Presets)

- **Native Tier 4 & Tier 5 Bodybuilder Sculpted Normal/Cavity Maps (`0x31266ed5`):**
  - Added **`Ripped / Shredded (Lv4)`** (`0x0B4D_677A`, retail Lucia kit `0x4eec8703`) and **`Bodybuilder / Steroid (Lv5)`** (`0x88B3_7D85`, retail Lucia Chapter 4 *Making Gainz* steroid kit `0x60b2aa8f` with deep muscle cuts & vascularity) to `Skin Normals` in Wardrobe `BODY STUDIO`, Pause Menu → `Mod Settings`, and `NormalTier::Auto`.
  - Works natively on **Lucia** via `LookupFlex31266` tag remapping AND on **Mandy & Vicky** via verified static `FlexTex31266` structs while preserving diffuse & areolas 100% (Jason gracefully caps at `SixPackAbs` `0xB81F_A1E0`).
- **Complete Female `BODY STUDIO` Upper-Body Muscle & Mass Sliders (`51` female rows):**
  - Replaced the dead 0-bone `gcmusclebiceps` female row with the real active `LOD0_Body_Shapes_Female` channels: **Obliques Muscle**, **Shoulders Muscle**, **Shoulder Width**, **Back / Lats Muscle**, **Back Fullness**, **Neck / Traps**, **Upper Arm Muscle**, **Upper Arm Fullness**, **Forearms Muscle**, and **Forearm Fullness**.
- **2 New Built-In Female Bodybuilder Starter Presets** (`starter-presets/`, usable immediately on Lucia, Mandy, Vicky, and via VI OBody):
  - **`Lucia Steroid Bodybuilder (Lv5)`** — exact retail Chapter 4 *Making Gainz* Level 5 steroid morphs (`0x60b2aa8f`) + `Bodybuilder` (`0x88B3_7D85`) vascular normals.
  - **`Female Jacked Bodybuilder`** (Uncapped) — extreme muscular female physique with massive cut quads, broad delts & lats, thick muscular arms, razor-sharp six-pack abs, natural athletic bust, and Lv5 vascularity.

---

## VICBBE v1.3.0 (WIP) — Calf Bone + Native Skin Details (Cellulite, Stretchmarks, Tanlines) & 3D Body Hair

- **Native Skin Overlays (WIP — Live in Wardrobe `BODY STUDIO` & Pause Menu → `Mod Settings` → `Body: Skin & Hair`):**
  - **Cellulite (`0–100%`):** native in-game lower-body tangent-normal dimpling (`0xA4C3_F474`) on thighs, hips, and glutes.
  - **Stretchmarks (`0–100%` + Area selector):** native pure-normal stretchmarks (`Hips & Thighs`, `Hips & Butt`, or `Full Body`).
  - **Tanlines & Sunburn (`0–100%` + Style selector):** native Mode 4 chromophore silhouettes (`Bikini`, `Halter Bikini`, `Tank & Shorts`, `Crop & Bikini`, `Sunburn Bikini`) dynamically calibrated at runtime against each character's real `CSkinTone` (`0x1427BE5E0` / `0x1427BE570`) and the game's `skinalbedolut` 3D LUT — producing warm golden-bronze tanlines across Mandy, Vicky, Lucia, and Jason while leaving native Mode 5 areolae/nipples 100% untouched.
- **Native 3D Strand Body Hair (WIP — Live in Wardrobe `BODY STUDIO` & Pause Menu → `Mod Settings` → `Body: Skin & Hair`):**
  - **Pubic Hair (`Default`, `Shaved`, `Light`, `Natural`, `Full Bush`) + 22 Native Hair Colors:** equips native in-game 3D pubic hair strands (`0x7E84_3F4D`, `0x1058_A252`, `0x3ABE_D547` / male `mr1` variants) with live `ResolveStrandHair` (`0x053F_FD00`) color-set overrides.
  - **Armpit Hair (`Default`, `Shaved`, `Stubble`, `Light`, `Regular`, `Thick`) + 22 Native Hair Colors:** equips native 3D armpit hair (`0x86E0_5E94` / male `mr1` variants) with native `Shave_Bodyhair` trim length presets, `lod_presets` thickness scaling, and cached head-hair color fallback.
- **Stage 1 Calf Sculpting & Lower-Body Slider Fixes:**
  - Added **`Calf Hyper Bone`** (`BM_L_Calf` / `BM_R_Calf` radial bone scaling with child bone propagation and `GM_L01_*_Calf*` garment refit) alongside uncapped `gcweightcalf` / `gcmusclecalf` ranges.
  - Fixed lower-body & tone sliders not visibly refreshing normal tiers (`LookupFlex31266` + `ApplyBodyshape` rig sync) and removed the 100% slider clamp bug.
- **Full Compatibility Preserved:** includes **VI OBody** (v1.2.0 native real-time NPC body switcher & world auto-distribution) and **Jason Wardrobe Body Studio (WIP)** (v1.1.0) with strict male/female preset isolation.

---

## VICBBE v1.2.0 — VI OBody Native Real-Time NPC Body Switcher & World Auto-Distribution

- **VI OBody Native Floating NPC Preset Switcher (`O` on Keyboard / `LB + D-Pad Down` on Controller):**
  - Look directly at any female NPC in the world (street NPCs, club/Fappages NPCs, story characters — or yourself when playing as Lucia, Mandy, or Vicki) and press **`O`** (or **`LB + D-Pad Down`**) to open the game's native translucent floating scrollable list (`generic_dynamic_list`) while keeping the NPC live in 3D right in front of you.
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
  - Injects natively into **both** the Xbox title Safehouse Wardrobe catalog roots: Jason (`0x5843_69CB`) and Lucia / Mandy / Vicki (`0xD1F7_F979`).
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
