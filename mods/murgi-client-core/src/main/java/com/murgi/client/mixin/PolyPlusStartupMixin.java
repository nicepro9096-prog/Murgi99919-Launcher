package com.murgi.client.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Pseudo;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/** Let the vanilla splash hook run instead of PolyPlus's separate startup overlay.
 * Optional because PolyPlus versions may not contain this particular class. */
@Pseudo
@Mixin(targets = "org.polyfrost.polyplus.client.lobby.StartupOverlay", remap = false)
public abstract class PolyPlusStartupMixin {
    @Inject(method = "enabled", at = @At("HEAD"), cancellable = true, require = 0, remap = false)
    private static void murgi$useOwnStartup(CallbackInfoReturnable<Boolean> callback) {
        callback.setReturnValue(false);
    }
}
