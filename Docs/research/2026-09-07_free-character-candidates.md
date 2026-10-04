# Free-to-use Character candidates (2026-09-07)

Research for the Phase 3 Built-in Character. Q1 is already settled: an Aside-owned Character becomes the built-in fallback; Fox stays a debug fixture. This note scores **redistributable** GLB characters against Format 0, not art moodboards.

Verified: 2026-09-07; expanded 2026-09-19 (Talking Tom / Outfit7 EULA, Styloo, Mixamo Community FAQ, Quaternius itch CC0 on-page). Follow-up the same day: CaptainRipley Godot robot rejected (logo/trademark); GDQuest 3D Characters rejected (CC-BY-NC-SA).

## Aside constraints

A shippable Built-in Character Package must:

- be a flat folder with one self-contained GLB ([`Docs/CHARACTER_PACKAGE_FORMAT_0.md`](../CHARACTER_PACKAGE_FORMAT_0.md));
- declare `idle`, `walk`, and `talk` Action mappings; idle must exist in the model; walk/talk may Fall back to idle, but this Character is supposed to keep **real** Clips;
- live in git and in the installed Package folder; Settings can **Show in Explorer**, so the GLB is an extractable file, not an embedded game blob;
- be IP-safe for the *character*, not only the mesh file (Spider-Man taught that CC BY on a Sketchfab file is not Marvel rights);
- record source, license, and verification date in [`THIRD_PARTY_ASSETS.md`](../../THIRD_PARTY_ASSETS.md) if we ship it.

Fox already occupies the Khronos sample slot (`Survey` / `Walk` / `Run`; talk mapped to `Survey`).

## License classes

| Class | Redistribute the GLB in a Package folder? | Use as Aside's face? |
| --- | --- | --- |
| **CC0** (Kenney, Quaternius, KayKit, Styloo) | Yes. Attribution not required; still record it. Do not claim to be the original author. | Legal. Product identity is still a third-party mesh unless we modify it. |
| **CC BY 4.0** (Fox rig/conversion, Cesium samples) | Yes, with attribution. | Legal if no extra trademark. Fox is this mix (model CC0 + rig CC BY). |
| **CC BY + trademark / logo limits** (Cesium Man, Godot robot) | Attribution / CC0 on the mesh is not enough. | No. Logo/mark restrictions. |
| **CC BY-NC-SA** (GDQuest 3D Characters) | No for a shipped commercial app. ShareAlike would bind derivatives. | No. |
| **Poser EULA** (BrainStem) | No for a shipped Character. | No. |
| **Mixamo / Adobe stock characters and clips** | No: Adobe's Mixamo FAQ forbids distributing raw character or animation files. | No for a Format 0 Package. |
| **Sketchfab CC BY / CC0 on a known IP** | File license ≠ character rights. | No, unless rights are separately verified. |

## Talking Tom (Outfit7) — not a candidate

A Sketchfab "CC Attribution" Talking Tom is the same legal shape as Spider-Man, plus Format 0 has no rest-pose Fallback yet. Lack of Clips is a second, smaller problem.

### The TurboSquid origin story does not help

Internet write-ups say Andrey Kravchenko's TurboSquid **"CAT CARTOON"** (2004) was bought by Outfit7 under TurboSquid's royalty-free license and became Talking Tom. Even if that purchase story is accurate:

- Outfit7 was the buyer. Aside was not. Their RF license does not travel to a later Sketchfab dump.
- Talking Tom is Outfit7's **character, name, and trade dress**, not "the 2004 cat mesh with a new name."
- A typical Sketchfab listing marked CC Attribution by an unrelated uploader cannot license Outfit7's character. Same failure as Marvel + a CC BY Sketchfab Spider-Man.

### Outfit7's own terms

Primary: [talkingtomandfriends.com/eula/en](https://talkingtomandfriends.com/eula/en) (Outfit7 EULA; `outfit7.com/eula/` redirects to the same text).

- Limited license is personal, non-commercial, non-transferable. "Any commercial use is prohibited."
- License limitations forbid commercially exploiting "characters, design, 2D or 3D models, artwork" and forbid copying, distributing, or making derivative works of the Application without prior written authorization.
- User-content rules: "You are not allowed to create new applications, products, and/or content based on Outfit7 Intellectual Property Rights, **even if such content would be free.**"
- Intellectual Property Rights include "characters, character names, … artwork" plus trademark and trade dress.

Licensing Tom as a partner character is a commercial deal, not a CC download ([outfit7.com/partners](https://www.outfit7.com/partners)).

### Format 0

A still mesh is `idle_clip_missing`. Rest-pose Fallback is deferred and was never meant for the Built-in Character, which must keep real idle/walk/talk Clips.

Even with Clips, Tom cannot ship: Outfit7's face would sit in git and behind Show in Explorer.

Do not Import Talking Tom as a debug stand-in. Fox already covers that slot.

## Mixamo (Adobe)

Stock characters (Remy and the rest) plus Mixamo clips: usable inside a *finished* product, **not** redistributable as raw files.

Primary: [Adobe Community Mixamo FAQ](https://community.adobe.com/questions-696/mixamo-faq-licensing-royalties-ownership-eula-and-tos-589400) (posted as Mixamo FAQ text):

- Yes: video games, DLC, movies, merchandise.
- No: "Blueprints, templates, or asset packages for video game engines which redistribute character or animation raw files as the product"; "Any type of free distribution of character or animation raw files."
- "the only thing you can't do is distribute the raw character and animation files."

Aside's Package folder with Show in Explorer is that shape. Baking Mixamo clips into a CC0 mesh and shipping the GLB still ships raw animation data next to `manifest.json`. Mixamo stays out of the Built-in Package.

Formality split (do not treat HelpX as the redistribution rule):

- [Adobe HelpX Mixamo FAQ](https://helpx.adobe.com/creative-cloud/faq/mixamo-faq.html) (updated 2021-09-14) allows royalty-free use in games; it does **not** print a raw-file ban.
- [Mixamo Additional Terms](https://wwwimages2.adobe.com/content/dam/cc/en/legal/servicetou/Mixamo-Addl-Terms-en_US-20210623.pdf) (2021-06-23) add an AI/ML training ban; they also do **not** restate a raw-file ban.
- The Community FAQ table is still the text that forbids redistributing character or animation raw files. A Format 0 GLB next to `manifest.json` is that shape.

Authoring with Mixamo *inside* Aside is already out of scope (handoff: no Mixamo in the app).

## Catalogs

### Khronos glTF Sample Assets

Source: [KhronosGroup/glTF-Sample-Assets](https://github.com/KhronosGroup/glTF-Sample-Assets).

| Model | License (from that model's README) | Clips | Verdict |
| --- | --- | --- | --- |
| **Fox** | Model CC0 (PixelMannen); rig/animation CC BY 4.0 (tomkranis); glTF conversion CC BY 4.0 | `Survey`, `Walk`, `Run` | Already the debug fixture. No talk. |
| **Cesium Man** | CC BY 4.0 **with Cesium trademark / logo limitations** | Skinned walk-style demo | Not shippable as Aside's face. |
| **Rigged Figure** | CC BY 4.0 (Cesium) | Skinning test, untextured | Engine fixture, not a Character. |
| **BrainStem** | Smith Micro **Poser EULA** (Keith Hunter). Looks like a robot; legally not CC. | Articulated robot demo | Do not ship. |

Khronos is a validator zoo. Fox is the only sample that is already a glanceable Character with a clean-enough license, and we are retiring it from the Built-in slot.

### Kenney

Primary license: [kenney.nl/support](https://kenney.nl/support) — all asset-page packs are CC0; attribution optional (“Kenney”); do not use the Kenney logo. Pack pages repeat CC0 (e.g. [Blocky Characters](https://kenney.nl/assets/blocky-characters), [Animated Characters 1](https://opengameart.org/content/animated-characters-1)).

| Pack | What you get | Idle / walk / talk | Overlay fit |
| --- | --- | --- | --- |
| [Animated Characters 1](https://opengameart.org/content/animated-characters-1) | Low-poly human skins, CC0 | **idle, jump, running**. No walk, no talk | Prototype humanoid. Reads as a Kenney game guy. |
| [Blocky Characters](https://kenney.nl/assets/blocky-characters) | 18 skins, 27 animations, GLTF | Broader clip set; confirm names in the zip | Blocky Minecraft-adjacent. |
| [Mini Characters](https://kenney.nl/assets/mini-characters) | Tiny chibi-style (2024) | Separate `idle.fbx`-style clips per [Kenney import guide](https://kenney.nl/knowledge-base/game-assets-3d/importing-characters-and-animations) | Small Stage size is good; still a stock Kenney face. |
| Protagonists / Retro / Survivors | More Kenney humans | Same family: idle / run / jump, not talk | Same problem. |

Kenney is the cleanest **license**. It is a weak **identity**: everyone has seen these packs, and talk still has to be authored.

### Quaternius

Newer packs state CC0 on the pack page, e.g. [Universal Base Characters](https://quaternius.com/packs/universalbasecharacters.html) and [Universal Animation Library](https://quaternius.com/packs/universalanimationlibrary.html) (March 2025; 120+ locomotion + emotes, glTF, retargetable humanoid; "Free to use in personal, educational and commercial projects. (CC0 License)").

| Pack | Notes |
| --- | --- |
| [LowPoly Robot / Animated Robot](https://quaternius.itch.io/lowpoly-robot) | Itch page now prints **CC0 License** and lists 14 clips: idle, jump, dance, punch, **run**, death, sitting, standing, thumbs up, **wave**, yes, no. No walk. FBX in the zip (convert to GLB). Official pack page [quaternius.com/packs/animatedrobot.html](https://quaternius.com/packs/animatedrobot.html) still says only "free to use in personal and commercial projects" without printing CC0; itch + author comment (7 years ago) + [Poly Pizza CC0 listing](https://poly.pizza/m/QCm7qe9uNJ) are the license evidence. Keep the zip LICENSE if we use it. |
| Sci-Fi Essentials / Animated Mech | CC0 on current kit pages. Combat enemies and mechs, not a desk companion. |
| Universal Base Characters + Universal Animation Library | Best **humanoid** CC0 production path: mix hair/body, retarget idle/walk, hunt an emote for talk. Still a Quaternius base, not an Aside original until modified. |

### Styloo — Robot character (added 2026-09-19)

Primary: [styloo.itch.io/robot-character](https://styloo.itch.io/robot-character). Itch **Asset license: Creative Commons Zero v1.0 Universal**. Author comment: "it's cc0, you can do whatever you want." FBX + GLTF zip; Blend available.

Listed clips: `iddle`, `walking`, `walkstart`, `walkstop`, `jump`, `hello animation`, plus combat (`attackspin`, `attackwithhand`, `attackminigun`, `grab`).

Closest pack to Format 0 **real** Actions: idle + walk + a greeting that can map to talk. Downsides: combat-robot silhouette (minigun / spin attacks); author notes the weapon can be removed without breaking animation. Still a stock itch robot unless restyled.

### CaptainRipley / AGChow — Godot 3D platformer robot — reject (trademark)

Primary: [github.com/AGChow/3D-Godot-Robot-Platformer-Character](https://github.com/AGChow/3D-Godot-Robot-Platformer-Character) (`LICENSE` is CC0 1.0 Universal); [itch purchase page](https://captainripley.itch.io/godot-3d-robot-character/purchase) (“Free Rigged and Animated robot character for Godot 3D **based on the Godot Logo**”); Godot Asset Library [asset 1467](https://godotengine.org/asset-library/asset/1467) (CC0).

CC0 waives copyright, not trademark ([CC0 §4(a)](https://creativecommons.org/publicdomain/zero/1.0/legalcode)). Godot Press Kit: “Only use the logo and icon to represent Godot, not your own project” ([godotengine.org/press](https://godotengine.org/press/)). Same failure mode as Cesium Man: the mesh file can be free while the face is someone else's mark. Do not use as the Built-in Character.

### GDQuest 3D Characters — reject (NC + mascot)

Owner: [github.com/gdquest-demos/godot-4-3D-Characters](https://github.com/gdquest-demos/godot-4-3D-Characters). Current `LICENSE`: demo code MIT; “Art assets (image textures and 3D models) are **CC-BY-NC-SA 4.0**.” A shipped commercial Aside Package fails NonCommercial; ShareAlike would bind derivatives. OpenGameArt mirrors that still say CC-BY are stale. Skip.

### KayKit (Kay Lousberg)

Itch listings: CC0, no attribution required; do not resell unmodified copies or claim authorship. Files: FBX + GLTF.

- [Adventurers](https://kaylousberg.itch.io/kaykit-adventurers): 5 dungeon characters, basic movement; CC0 on the page.
- [Character Animations](https://kaylousberg.itch.io/kaykit-character-animations): 161 humanoid clips, CC0, FBX + GLTF. Categories include idle, walking, and simulation emotes (waving, cheering). Talk can be a wave. Designed for KayKit rigs; retargeting to other humanoids is allowed but "might not look good."
- [Mystery Monthly Series 4](https://kaylousberg.itch.io/kaykit-series-4) includes two Robots and an Animatronic, also CC0 — but the itch bundle is **paid** ($19.99). License is free; the download is not.

Fantasy adventurers are the wrong genre for a workday Aside unless we deliberately want a stage-knight.

### Poly Haven

[License](https://polyhaven.com/license): all assets CC0, redistribution allowed. Catalog is HDRIs, textures, and environment/prop models, not a rigged Character library. Not a candidate source.

### Sketchfab / random CC-BY GLBs

Same failure mode as Spider-Man and Talking Tom: file license can be CC BY 4.0 while the character is someone else's IP. Still meshes often have **zero** animation names; rest-pose Fallback is deferred. Do not shop Sketchfab for the Built-in Character.

### Ready Player Me, VRoid Hub, avatar makers

User-avatar platforms. Terms are not “ship this as Aside's default performer.” Skip.

## Gap that every catalog shares

Almost no free pack ships a dedicated **talk** Clip. Typical sets are idle + walk/run + jump/emotes.

The useful stand-ins, when the pack actually lists them:

| Pack | Idle | Locomotion | Talk stand-in |
| --- | --- | --- | --- |
| Styloo robot | `iddle` | `walking` | `hello animation` |
| Quaternius robot | `idle` | `run` only | `wave` / `thumbs up` / `yes` |
| KayKit animations | idle | walk | wave / cheer |
| Kenney Animated Characters 1 | idle | running | none |
| Fox (current fixture) | `Survey` | `Walk` | none (mapped to `Survey`) |

Format 0 can map talk → idle (Fox does). The original-Character slice asked for real Clips. Plan on **authoring or retargeting one talk/gesture Clip** even if the mesh is CC0, unless we accept a listed hello/wave as talk.

## How this meets Q1

Q1 was an **Aside-owned** Character, not “license a famous free mesh as-is.”

CC0 still helps as a **production path**:

1. Start from a Quaternius / Styloo / Kenney / KayKit mesh.
2. Change silhouette, materials, and proportion enough that it is not the stock pack on sight.
3. Bake idle, walk, and a real talk Clip into one GLB.
4. Attribute the base in `THIRD_PARTY_ASSETS.md` even when CC0 does not require it.

Shipping an unmodified Kenney Mini, Quaternius robot, or Styloo robot as the Built-in Character would be **appropriately licensed**, and would reopen Q1 (licensed stock vs original).

## Practical shortlist (if we use a free base)

1. **Styloo Robot character** — only pack that lists idle + walk + hello. Convert/embed to one GLB; strip the weapon; restyle or it stays a combat robot.
2. **Quaternius LowPoly Robot** — closest to the recommended construct archetype; itch now prints CC0; convert to GLB; locomotion is **run**, not walk; map talk to wave/yes; add a walk or accept run.
3. **Quaternius Universal Base Character + Universal Animation Library** — best clip coverage for a tiny humanoid; customize hair/colors; still needs a talk mapping from an emote.
4. **Kenney Mini Characters** — CC0, overlay-scale, instantly recognizable as Kenney unless reworked.
5. **KayKit Adventurers + Character Animations** — CC0, free, GLTF; dungeon genre unless heavily restyled.

Do not shortlist: Mixamo stock, BrainStem, Cesium Man, CaptainRipley Godot-logo robot, GDQuest (CC-BY-NC-SA), Sketchfab IP (including Talking Tom), unmodified Fox as the Built-in Character.
