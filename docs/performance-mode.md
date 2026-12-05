# FPS Boost and launcher activity

FPS Boost defaults to on for grouped profiles. The Home dock toggle is saved
in launcher settings. It is not shown for isolated instances. For a launch
with the toggle on, the launcher adds the requested G1 tuning only when its
existing JVM advisor selected G1, the JVM is Java 8–25, and no user GC/G1
flags conflict. Custom collectors and JVM settings are left alone. Its
existing adaptive memory default is retained (3 GiB on a typical 8 GiB laptop)
and an explicit memory setting always wins. The flags are not a guarantee of
higher FPS; performance and compatibility depend on the JVM and modpack.

When `options.txt` does not exist, grouped profiles receive initial low-cost
graphics options before launching. Existing files, including customized
keybinds, are never rewritten. Once Minecraft has saved the file, turning
FPS Boost off does not revert its graphics options; they can be changed in
Minecraft. A shared game directory shares these options between instances.

The Home dock's verify button runs the same integrity verification/repair as
instance settings and reports files it could not replace. It doesn't delete
user files. While a game runs, the global UI animation clock, background
parallax, and player-preview ticker pause and resume when the last game exits.
Critical game monitoring, crash detection, network events and other background
tasks continue; this is not a promise of zero CPU/GPU usage.

Remote art already uses a memory-backed query cache. Ordinary local cover
bytes are retained for ten minutes across tab switches; user-picked image
previews are kept fresh instead. Browse and wardrobe search already use a
trailing-edge debounce.

## Remaining work

FPS Boost does **not** yet download or maintain the requested Modrinth stack.
That needs version- and loader-specific dependency/conflict resolution,
ownership tracking, and safe handling of disabled or existing mods. In
particular, the grouped 1.8.9 profile uses Ornithe, not modern Fabric. The
current Murgi Client Core JAR remains limited to 1.21.11 Fabric; no new
compatibility is claimed for the other versions. In-game profiling, visual
validation, game launch tests and frame-time measurements remain necessary;
the HUD optimization has not been shown to cost less than 1 ms.
