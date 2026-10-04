---
status: superseded by ADR-0016
date: 2026-09-19
---

# Rubber Ducky is the Built-in Character

The Phase 3 Built-in Character is an Aside-owned original rubber duck, Package ID `rubber-ducky`, display name Rubber Ducky. It always ships, stays enabled, and becomes Selected when the previous selection is unavailable. Fox remains in-tree as a debug fixture like Spider-Man; `fox` stays a reserved ID and is no longer the fallback.

Fox is a Khronos sample with talk mapped to idle. Shipping it as the product face would leave Aside without its own performer. Licensed stock (Kenney, Quaternius, Styloo) is legal as a production base but would reopen “whose face is this.” Famous meshes (Talking Tom, Godot logo robot, Mixamo, Sketchfab IP) fail character rights or Format 0 redistribution. A duck we model ourselves is IP-safe, readable at overlay size, and matches a programmer audience (rubber-duck debugging) without being a pet in product copy.

## Rejected

- Keep Fox as the shippable Built-in Character.
- Ship an unmodified CC0 robot or Kenney human as the face.
- Talking Tom, Mixamo clips in the Package folder, CaptainRipley Godot-logo robot, GDQuest CC-BY-NC-SA.
- Literal water on the Stage; a biped toy-robot; hats or non-yellow paint that hide the duck.
- Chunky / big-head stylization. The silhouette is a normal bath toy, not a cartoon mascot.

## Consequences

- Format `0` Package: `public/characters/rubber-ducky/`, real Clips (idle bob, walk waddle, talk beak), classic yellow vinyl bath duck (normal toy proportions, not a bigger head), orange beak, black eyes, no hat, no water mesh. Silhouette reference: `Docs/research/rubber-ducky-reference.png`.
- Authoring is Blender 5.2 plus Blender MCP, not Mixamo and not a Character Creator UI.
- Fallback, reserved built-in ID, and Settings **Built-in** row move from Fox to Rubber Ducky when the Package exists. Until that GLB ships, Fox remains the runtime fallback.
- Rest-pose Fallback, Capability language, macOS, and unsigned artifacts stay later work.
