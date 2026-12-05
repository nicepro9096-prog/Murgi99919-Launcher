package com.murgi.client.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.TitleScreen;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyVariable;

@Mixin(GuiGraphics.class)
public abstract class DrawContextMixin {
    // Do not rewrite chat, server text, player names, or arbitrary in-world UI.
    @ModifyVariable(method = "drawString(Lnet/minecraft/client/gui/Font;Ljava/lang/String;IIIZ)V", at = @At("HEAD"), argsOnly = true, ordinal = 0)
    private String murgi$replaceMenuBrand(String text) {
        if (!(Minecraft.getInstance().screen instanceof TitleScreen)) return text;
        return text.replace("ONECLIENT", "MURGI CLIENT").replace("OneClient", "Murgi Client").replace("PolyPlus", "MurgiPlus");
    }
}
