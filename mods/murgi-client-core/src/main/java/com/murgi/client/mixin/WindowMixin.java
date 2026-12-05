package com.murgi.client.mixin;

import com.mojang.blaze3d.platform.Window;
import com.murgi.client.MurgiClientCore;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyVariable;

@Mixin(Window.class)
public abstract class WindowMixin {
    @ModifyVariable(method = "setTitle", at = @At("HEAD"), argsOnly = true)
    private String murgi$forceTitle(String ignored) {
        return MurgiClientCore.WINDOW_TITLE;
    }
}
