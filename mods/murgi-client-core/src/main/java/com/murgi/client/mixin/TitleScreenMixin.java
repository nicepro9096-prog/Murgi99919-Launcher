package com.murgi.client.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.TitleScreen;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(TitleScreen.class)
public abstract class TitleScreenMixin {
    @Inject(method = "render", at = @At("TAIL"))
    private void murgi$brand(GuiGraphics graphics, int mouseX, int mouseY, float delta, CallbackInfo callback) {
        Minecraft client = Minecraft.getInstance();
        graphics.fill(6, 6, 130, 24, 0xE0121216);
        graphics.fill(6, 6, 9, 24, 0xFFE61919);
        graphics.drawString(client.font, "MURGI CLIENT v1.0.1", 13, 11, 0xFFF2F4F8, false);
    }
}
