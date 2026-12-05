# Murgi Client Core

Client-only Fabric mod for Minecraft 1.21.11, Java 21. The Loom build requires
JDK 25 to run Gradle plus a JDK 21 toolchain for compilation. Build with `./gradlew build`;
the remapped artifact is `build/libs/murgi-client-core.jar`. The Murgi HUD is
on by default. Assign “Toggle Murgi HUD” in Minecraft's Controls to toggle it;
the preference is saved in `config/murgiclient.properties`.

The splash and title-screen hooks target vanilla Minecraft. Mods such as
PolyPlus that cancel the vanilla splash or draw their own Compose-based menus
can bypass these hooks; compatibility must be tested against each mod version.
