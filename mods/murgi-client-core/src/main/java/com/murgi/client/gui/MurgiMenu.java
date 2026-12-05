package com.murgi.client.gui;

import java.lang.reflect.Constructor;
import com.murgi.client.MurgiClientCore;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.multiplayer.JoinMultiplayerScreen;
import net.minecraft.client.gui.screens.multiplayer.SafetyScreen;
import net.minecraft.client.gui.screens.options.OptionsScreen;
import net.minecraft.client.gui.screens.worldselection.SelectWorldScreen;
import net.minecraft.network.chat.Component;

/** Replaces the title screen before another mod can initialize its own menu. */
public final class MurgiMenu extends Screen {
    public MurgiMenu() {
        super(Component.literal("Murgi Client"));
    }

    @Override
    protected void init() {
        int x = width / 2 - 100;
        int y = Math.max(55, height / 2 - 35);
        addRenderableWidget(button(x, y, "Singleplayer", b -> minecraft.setScreen(new SelectWorldScreen(this))));
        Button multiplayer = button(x, y + 24, "Multiplayer", b -> minecraft.setScreen(
                minecraft.options.skipMultiplayerWarning ? new JoinMultiplayerScreen(this) : new SafetyScreen(this)));
        multiplayer.active = minecraft.allowsMultiplayer();
        addRenderableWidget(multiplayer);
        addRenderableWidget(button(x, y + 48, "Mods", b -> openMods()));
        addRenderableWidget(button(x, y + 72, "Options", b -> minecraft.setScreen(new OptionsScreen(this, minecraft.options))));
        addRenderableWidget(button(x, y + 96, "Quit", b -> minecraft.stop()));
    }

    private Button button(int x, int y, String label, Button.OnPress action) {
        return new RedButton(x, y, Component.literal(label), action);
    }

    private void openMods() {
        if (FabricLoader.getInstance().isModLoaded("modmenu")) {
            try {
                Class<?> type = Class.forName("com.terraformersmc.modmenu.gui.ModsScreen");
                Constructor<?> constructor = type.getConstructor(Screen.class);
                minecraft.setScreen((Screen) constructor.newInstance(this));
                return;
            } catch (ReflectiveOperationException | LinkageError | ClassCastException error) {
                // Keep the button usable even when Mod Menu changes its API.
            }
        }
        minecraft.setScreen(new InstalledModsScreen(this));
    }

    @Override
    public boolean shouldCloseOnEsc() { return false; }

    @Override
    public void renderBackground(GuiGraphics graphics, int mouseX, int mouseY, float delta) {
        graphics.fill(0, 0, width, height, 0xFF121216);
    }

    @Override
    public void render(GuiGraphics graphics, int mouseX, int mouseY, float delta) {
        super.render(graphics, mouseX, mouseY, delta);
        int cx = width / 2;
        int y = Math.max(55, height / 2 - 35);
        graphics.fill(cx - 8, y - 37, cx + 8, y - 26, 0xFFE61919);
        graphics.fill(cx - 5, y - 41, cx - 2, y - 35, 0xFFE61919);
        graphics.fill(cx + 2, y - 41, cx + 5, y - 35, 0xFFE61919);
        graphics.drawCenteredString(font, "MURGI CLIENT", cx, y - 20, 0xFFF2F4F8);
        graphics.drawString(font, "Fabric | " + MurgiClientCore.WINDOW_TITLE, 8, height - 14, 0xFFAAAAAF, false);
    }

    private static final class RedButton extends Button {
        RedButton(int x, int y, Component text, OnPress action) {
            super(x, y, 200, 20, text, action, DEFAULT_NARRATION);
        }
        @Override
        protected void renderContents(GuiGraphics graphics, int mouseX, int mouseY, float delta) {
            int color = !active ? 0xFF55555C : isHoveredOrFocused() ? 0xFFFF3535 : 0xFFE61919;
            graphics.fill(getX(), getY(), getRight(), getBottom(), color);
            graphics.drawCenteredString(Minecraft.getInstance().font, getMessage(), getX() + getWidth() / 2, getY() + 6, 0xFFFFFFFF);
        }
    }
}
