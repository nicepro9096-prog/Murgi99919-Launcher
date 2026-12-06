# Murgi global config and account preview

`murgi_global_config.json` in the repository root is public. Launchers fetch
only the hard-coded `main` URL over HTTPS in the background when the main app
opens. They use a size-limited, validated last-known-good cache when offline,
and the bundled defaults if no valid cache exists. A changed config is picked
up on the next launcher startup. Invalid or oversized responses do not replace
the cache. This config controls display text and a UI gate, not software
updates, privileges, or authentication. The displayed version does not update
or change the installed binary.

In the hidden admin panel, edit the local draft, then select **Export Global
Config (Copy JSON)**. Replace the root file on GitHub and commit it to `main`
to publish the changes. **Load published into draft** explicitly replaces the
local draft with the currently loaded global config. Local drafts and the
local testing switch are not automatically sent anywhere. No GitHub token is
required or stored by the launcher. The shortcut is a discoverability feature,
not an access control: anyone with the program can inspect or change local
files, so don't use it for secrets or privileged operations.

The Account tab can preview an account skin, look up a Minecraft username, or
load a 64x64 / 64x32 PNG and save it locally per account for a launcher-only
preview. It does **not** change a Microsoft profile or inject skins into an
offline Minecraft session. Username lookup requires Mojang to be reachable.

The Cosmetics Testing Lab includes three simple placeholder cape textures for
launcher-only previews. They are not real in-game equipable items; halos and
wings have not been implemented. The local testing toggle and published flag
show the existing experimental Wardrobe, which still requires a Microsoft
account and the upstream cosmetic service/entitlements. The global switch does
not grant those entitlements, unlock purchases, or make new assets available to
offline accounts. Actual in-game cosmetic rendering, skin injection, and
cross-version testing are future work.
