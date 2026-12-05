package com.murgi.client.mixin;

import com.murgi.client.MurgiClientCore;
import net.minecraft.client.Minecraft;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(Minecraft.class)
public abstract class MinecraftClientMixin {
    @Inject(method = "createTitle", at = @At("RETURN"), cancellable = true)
    private void murgi$windowTitle(CallbackInfoReturnable<String> callback) {
        callback.setReturnValue(MurgiClientCore.WINDOW_TITLE);
    }
}
