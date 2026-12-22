# disksight-app

The DiskSight desktop app: Tauri 2 (Rust, this crate) and Svelte 5
(`ui/`). It replaced the egui app (DiskSight Classic) in 0.11.0.

Build (needs Node.js; on Linux also WebKitGTK 4.1):

    cd crates/app/ui && npm install && npm run build
    cargo build --release -p disksight-app

Installable bundles (the Tauri CLI is a dev dependency of `ui/`):

    cd crates/app && ui/node_modules/.bin/tauri build --bundles deb,rpm
    # Windows: --bundles nsis,msi; AppImage: --bundles appimage

They land in `target/release/bundle/`. On Linux the package is
`disksight-app` (`tauri.linux.conf.json`). CI builds them on every push
that touches `crates/` (`.github/workflows/app.yml`) and keeps them as
workflow artifacts; the release workflow ships the NSIS installer, the
portable .exe and the AppImage.

While working on the interface, `npm run dev` in `ui/` and
`cargo run -p disksight-app --no-default-features` load the Vite dev
server with live reload instead of the built files.

- Colours: the themes are in `ui/src/lib/themes.css`, one block per
  theme.
- Text: `t('English')` / `tf('… {} …', x)` use the same translation files
  as the other apps (`crates/core/src/i18n/`).
