# Third-party assets

Record source, creator, license, attribution, and the date the license
was last verified. Development-only assets are not part of the runtime’s
required ship set.

## Scout — Aside original

- **Path:** `public/characters/scout/character.glb`
- **Role:** Built-in Package Character
- **Source:** `blender/scout.blend` (Blender 5.2)
- **Credits:** Aside-owned original mesh, rig, and idle / walk / talk Clips
- **License files:** `public/characters/scout/LICENSE.md` and `blender/LICENSE.md`
- **Package:** `public/characters/scout/`
- **Verified:** 2026-09-29
- **Distribution:** Ships with Aside. No third-party mesh.

Rubber Ducky was a superseded prototype Built-in Character and is not shipped.

## Fox — Khronos glTF sample

- **Path:** `public/characters/fox/Fox.glb`
- **Role:** Development-only Package Character (debug fixture)
- **Source:** https://github.com/KhronosGroup/glTF-Sample-Assets/tree/main/Models/Fox
- **Credits:**
  - Model: © 2014, PixelMannen — CC0 1.0 Universal
  - Rigging and animation: © 2014, tomkranis — CC BY 4.0 International
  - glTF conversion: © 2017, @AsoboStudio and @scurest — CC BY 4.0 International
- **License files:** `public/characters/fox/LICENSE.md`
- **Package:** `public/characters/fox/`
- **Verified:** 2026-09-06
- **Distribution:** Debug/dev only. Attribution remains in-tree.

## Spider-Man — Brand New Day (development only)

- **Path:** `Docs/asserts/spider-man_brand_new_day.glb`, `Docs/asserts/spider-man_brand_new_day_1k.glb`, and `Docs/asserts/spider-man_brand_new_day_mff.glb`
- **Role:** Development-only Package Character; not a required runtime asset. The MFF GLB is copied into `public/characters/spider-man/character.glb` during debug/dev and is not shipped.
- **Package:** `public/characters/spider-man/`
- **Presentation:** Manifest `rotateZDeg: 180` (Sketchfab FBX Z-up). Extra web/skill meshes are props, not the Character. Standing orientation is **still wrong** after that number (2026-09-07); accepted leftover on this debug-only Package.
- **Dev crash:** Do not let Tailwind/Vite scan `Docs/asserts/*.glb`. `src/App.css` uses `@import "tailwindcss" source("../src")`. If `bun tauri dev` dies with a ~32GB allocation while Aside stays in Task Manager, Vite crashed; kill leftover `aside.exe` before restarting.
- **Credits:**
  - Brand New Day / 1k: [Eskze on Sketchfab](https://skfb.ly/pMnX8) — CC BY 4.0
  - MFF: [Kabiidev on Sketchfab](https://skfb.ly/pNqRV) — CC BY 4.0
- **License files:** `Docs/asserts/License`
- **Character / trademark:** Marvel character rights are **not** established by the model-level CC BY license
- **Verified:** 2026-09-06
- **Distribution:** Do not ship in Aside builds unless character and trademark rights are separately verified
