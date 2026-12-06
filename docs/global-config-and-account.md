# Public configuration and account preview

`murgi_global_config.json` is public presentation data, not an authentication or
entitlement system. The launcher fetches the `main` branch copy asynchronously,
caches the last valid response, and falls back to its bundled copy when offline.
It limits the JSON to 256 KiB and validates field lengths and changelog count.

The separate `Murgi-Admin-Panel.exe` is built as the
`Murgi-Admin-Panel-windows-x86_64` Actions artifact. It edits a local copy of the
configuration and exports JSON. Load from GitHub before publishing; load replaces
local edits. Apply the version and announcement fields and save changelog edits
before exporting or publishing. The explicit publish button writes to `main` using
GitHub's file SHA; a concurrent change causes a conflict rather than an overwrite.
Reload and reapply edits after a conflict. Publish requires GitHub CLI (`gh`) to be
installed and authenticated separately with permission to write the repository;
branch protection may reject direct writes. The panel does not contain a token.
Actions do not sign the executable. Normal GitHub/raw-content caching can delay
when clients see a change.

The Account studio provides a responsive two-card view, front/angled/head views,
quick switching between saved accounts, offline account creation, and Steve/Alex
preview presets. The Account PNG and model selection is persisted locally for the launcher preview,
not injected into Minecraft. Opening the public wardrobe does not yet provide an
offline-capable cosmetic inventory or in-game rendering: the existing wardrobe
uses the upstream Microsoft/PolyPlus entitlement service. Enabling the public gate
is not authorization and should not be presented as an offline release.

The changelog manager supports search, preview, and local reordering before
publication. The global version field is informational: a trusted Murgi signing
key and release feed have not been configured, so the client does not install
or execute updates from the public JSON. Do not publish an unsigned executable
URL as an automatic update without a signature-verification and rollback design.
