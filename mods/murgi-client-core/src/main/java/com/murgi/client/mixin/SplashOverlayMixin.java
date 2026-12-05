package com.murgi.client.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.LoadingOverlay;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(LoadingOverlay.class)
public abstract class SplashOverlayMixin {
    @Shadow private float currentProgress;
    @Shadow private long fadeOutStart;

    // Leave vanilla's reload completion, error handling and fade-out intact.
    @Inject(method = "render", at = @At("TAIL"))
    private void murgi$paintSplash(GuiGraphics graphics, int mouseX, int mouseY, float delta, CallbackInfo callback) {
        Minecraft client = Minecraft.getInstance();
        if (fadeOutStart >= 0 || client.font == null) return;
        int width = graphics.guiWidth();
        int height = graphics.guiHeight();
        int cx = width / 2;
        int cy = height / 2;
        graphics.fill(0, 0, width, height, 0xFF121216);
        // Simple red comb mark, rendered without relying on resources during early loading.
        graphics.fill(cx - 8, cy - 32, cx + 8, cy - 19, 0xFFE61919);
        graphics.fill(cx - 5, cy - 36, cx - 2, cy - 30, 0xFFE61919);
        graphics.fill(cx + 2, cy - 36, cx + 5, cy - 30, 0xFFE61919);
        graphics.drawCenteredString(client.font, "MURGI CLIENT", cx, cy - 9, 0xFFF2F4F8);
        int left = Math.max(12, cx - 100);
        int right = Math.min(width - 12, cx + 100);
        if (right > left) {
            int progress = (int) ((right - left) * Math.max(0.0f, Math.min(1.0f, currentProgress)));
            graphics.fill(left, cy + 14, right, cy + 18, 0xFF33333B);
            graphics.fill(left, cy + 14, left + progress, cy + 18, 0xFFE61919);
        }
    }
}
