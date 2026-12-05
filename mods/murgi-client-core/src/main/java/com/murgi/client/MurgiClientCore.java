package com.murgi.client;

import com.mojang.blaze3d.platform.InputConstants;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Properties;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.resources.Identifier;
import org.lwjgl.glfw.GLFW;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class MurgiClientCore implements ClientModInitializer {
    public static final String WINDOW_TITLE = "Murgi Client - Minecraft " + FabricLoader.getInstance()
            .getModContainer("minecraft").map(mod -> mod.getMetadata().getVersion().getFriendlyString()).orElse("unknown");
    private static final Logger LOGGER = LoggerFactory.getLogger("murgiclient");
    private static final Path SETTINGS = FabricLoader.getInstance().getConfigDir().resolve("murgiclient.properties");
    private static boolean hudEnabled = true;
    private static int lastFps = -1;
    private static String fpsLabel = "";
    private static int fpsLabelWidth;

    @Override
    public void onInitializeClient() {
        loadSettings();
        var category = KeyMapping.Category.register(Identifier.fromNamespaceAndPath("murgiclient", "hud"));
        var toggle = KeyBindingHelper.registerKeyBinding(new KeyMapping(
                "key.murgiclient.toggle_hud", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_UNKNOWN, category));
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (toggle.consumeClick()) {
                hudEnabled = !hudEnabled;
                saveSettings();
            }
        });
        HudElementRegistry.addLast(Identifier.fromNamespaceAndPath("murgiclient", "hud"), (graphics, tickCounter) -> {
            Minecraft client = Minecraft.getInstance();
            if (!hudEnabled || client.level == null || client.options.hideGui) return;
            int fps = client.getFps();
            if (fps != lastFps) {
                lastFps = fps;
                fpsLabel = "MURGI CLIENT | " + fps + " FPS";
                fpsLabelWidth = client.font.width(fpsLabel);
            }
            graphics.fill(6, 6, fpsLabelWidth + 19, 23, 0xD9121216);
            graphics.fill(6, 6, 9, 23, 0xFFE61919);
            graphics.drawString(client.font, fpsLabel, 13, 11, 0xFFF2F4F8, false);
        });
    }

    private static void loadSettings() {
        Properties properties = new Properties();
        if (Files.isRegularFile(SETTINGS)) {
            try (InputStream input = Files.newInputStream(SETTINGS)) {
                properties.load(input);
                hudEnabled = Boolean.parseBoolean(properties.getProperty("hudEnabled", "true"));
            } catch (IOException error) {
                LOGGER.warn("Could not read Murgi HUD settings", error);
            }
        }
    }

    private static void saveSettings() {
        Properties properties = new Properties();
        properties.setProperty("hudEnabled", Boolean.toString(hudEnabled));
        try {
            Files.createDirectories(SETTINGS.getParent());
            try (OutputStream output = Files.newOutputStream(SETTINGS)) {
                properties.store(output, "Murgi Client Core");
            }
        } catch (IOException error) {
            LOGGER.warn("Could not save Murgi HUD settings", error);
        }
    }
}
