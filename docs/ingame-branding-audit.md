# In-game branding audit

## What is in this checkout

This repository is the launcher. It does **not** contain the PolyPlus,
Polydium, OneConfig or OneClient Fabric mod projects or their built JARs.
`packages/oneclient_polyplus` is a Rust API client, not the game mod. The
bundle catalog and archives come from the external Polyfrost metadata service;
mod artifacts are downloaded and verified by the content store. Mod IDs,
project IDs, package names and dependency identifiers must remain unchanged.

The launcher already supplies `Murgi Client` for `${launcher_name}` in Minecraft
launch arguments, but that does not override a mod's own window-title code.
Existing bundle/package controls operate on actual upstream artifacts; they are
not a catalog of independently built MurgiPlus or Murgidium releases.

## Limited override included here

For grouped Minecraft 1.21.11 Fabric profiles (and isolated profiles with an
enabled managed `polyplus` mod), the launcher installs `MurgiClient-BrandOverride.zip` and selects it
at the end of the resource-pack list. It covers only the English resource
translation keys in `assets/polyplus/lang/en_us.json`. It never overwrites a
conflicting file, preserves unrelated options and other pack ordering, and
is deselected on other launches when the generated pack is still present.
Malformed options and filesystem failures are logged and do not stop launch.
The generated pack is not imported into the package catalog as a user's mod.
The archive is reproducible with `python3 packages/oneclient_core/assets/brand_override/build.py`.
Its pack format is specifically for Minecraft 1.21.11; other versions are not
claimed as supported. Actual in-game behavior still needs Minecraft testing.

## What this does not rebrand

Inspection of upstream PolyPlus at `4ad8c128c34ca227fc43a007deba8896c7edf663`
shows that its startup artwork is loaded with `Class.getResourceAsStream` and
that the main-menu wordmark, colors and `OneClientWindowTitle` are code, not
Minecraft resource-pack lookups. A resource pack cannot replace those, Fabric
mod metadata, or Kotlin/Java class literals. FancyMenu configuration also
cannot take over those screens unless FancyMenu is installed and integrated;
this launcher does not install or configure it. The resource pack alone cannot replace the splash, menu, watermark, accent,
window title, mod display metadata or Polydium UI. Nor does it provide a
custom-mod release feed or Admin Panel management.

Finishing the requested rebrand requires maintained, tested versions of the
mod sources (or an explicitly compatible client-side addon that replaces the
screens and title) for each supported Minecraft/mod version, plus a trusted
artifact catalog and launcher integration. PolyPlus and the separate OneClient
project carry GPL-3.0 licenses; the inspected Polydium project carries the
PolyForm Shield license, including a noncompete condition. Check permissions
and distribution obligations before forking, modifying or redistributing any
of them. Upstream sources are separate projects and may change after this audit.

## Murgi Client Core

`mods/murgi-client-core` adds a client-side Fabric mod for Minecraft 1.21.11.
It embeds a window-title override, a vanilla loading-overlay replacement, a
custom title menu and a toggleable FPS HUD. The menu intercepts the vanilla
title screen before PolyPlus can initialize its replacement. It also contains a
best-effort optional hook for the inspected PolyPlus startup implementation.
It does not change upstream JAR metadata; runtime compatibility with PolyPlus
and all menu actions still needs testing. Other versions need separately built
and tested compatibility variants; 1.8.9 uses Ornithe rather than Fabric. See the mod README for its build and HUD controls.
