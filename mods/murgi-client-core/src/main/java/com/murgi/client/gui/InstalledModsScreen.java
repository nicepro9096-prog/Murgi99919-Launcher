package com.murgi.client.gui;

import java.util.List;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

/** Paged read-only fallback when the optional Mod Menu mod is absent. */
final class InstalledModsScreen extends Screen {
    private final Screen parent;
    private final List<String> mods = FabricLoader.getInstance().getAllMods().stream()
            .map(mod -> mod.getMetadata().getName() + " " + mod.getMetadata().getVersion().getFriendlyString())
            .sorted(String.CASE_INSENSITIVE_ORDER).toList();
    private int page;

    InstalledModsScreen(Screen parent) {
        super(Component.literal("Installed mods"));
        this.parent = parent;
    }
    private int pageSize() { return Math.max(1, (height - 70) / 12); }
    @Override
    protected void init() {
        addRenderableWidget(Button.builder(Component.literal("Previous"), b -> page = Math.max(0, page - 1))
                .bounds(width / 2 - 155, height - 28, 70, 20).build());
        addRenderableWidget(Button.builder(Component.literal("Done"), b -> onClose())
                .bounds(width / 2 - 75, height - 28, 150, 20).build());
        addRenderableWidget(Button.builder(Component.literal("Next"), b -> page = Math.min(Math.max(0, (mods.size() - 1) / pageSize()), page + 1))
                .bounds(width / 2 + 85, height - 28, 70, 20).build());
    }
    @Override
    public void onClose() { minecraft.setScreen(parent); }
    @Override
    public void renderBackground(GuiGraphics graphics, int mouseX, int mouseY, float delta) {
        graphics.fill(0, 0, width, height, 0xFF121216);
    }
    @Override
    public void render(GuiGraphics graphics, int mouseX, int mouseY, float delta) {
        super.render(graphics, mouseX, mouseY, delta);
        graphics.drawCenteredString(font, "Installed mods", width / 2, 12, 0xFFFFFFFF);
        int start = page * pageSize();
        for (int i = start; i < Math.min(start + pageSize(), mods.size()); i++) {
            graphics.drawString(font, mods.get(i), 16, 32 + (i - start) * 12, 0xFFF2F4F8, false);
        }
    }
}
