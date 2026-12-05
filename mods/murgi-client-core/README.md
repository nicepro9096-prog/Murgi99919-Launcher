# Murgi Client Core

Client-only Fabric mod for Minecraft 1.21.11, Java 21. The Loom build requires
JDK 25 to run Gradle plus a JDK 21 toolchain for compilation. Build with `./gradlew build`;
the remapped artifact is `build/libs/murgi-client-core.jar`. The Murgi HUD is
on by default. Assign “Toggle Murgi HUD” in Minecraft's Controls to toggle it;
the preference is saved in `config/murgiclient.properties`.

The splash and title-screen hooks target vanilla Minecraft. An optional
compatibility hook asks supported PolyPlus versions to leave the vanilla
startup overlay enabled instead of using their own. Other mods can still
replace the splash. The title screen is replaced before initialization, preventing PolyPlus from
opening its Compose menu. The Mods button opens Mod Menu when installed and
otherwise shows a paginated read-only list of loaded mods. Compatibility must be tested against each installed mod version.
