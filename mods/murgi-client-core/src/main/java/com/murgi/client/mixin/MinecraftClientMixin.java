package com.murgi.client.mixin;

import com.murgi.client.MurgiClientCore;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import com.murgi.client.gui.MurgiMenu;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.ModifyVariable;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(Minecraft.class)
public abstract class MinecraftClientMixin {
    @ModifyVariable(method = "setScreen", at = @At("HEAD"), argsOnly = true)
    private Screen murgi$replaceTitle(Screen screen) {
        // Minecraft itself turns a null screen into a title screen when no
        // world is loaded, so catch that path before PolyPlus can initialize it.
        Minecraft client = (Minecraft) (Object) this;
        return screen instanceof TitleScreen || (screen == null && client.level == null)
                ? new MurgiMenu() : screen;
    }

    @Inject(method = "createTitle", at = @At("RETURN"), cancellable = true)
    private void murgi$windowTitle(CallbackInfoReturnable<String> callback) {
        callback.setReturnValue(MurgiClientCore.WINDOW_TITLE);
    }
}
