# Windows distribution — RC1

Phase 3 starts with two separately compiled Windows x64 distributions. The portable executable is not the installed application's executable reused under a different name.

| Distribution | Build marker | Release asset |
| --- | --- | --- |
| Portable | portable | SPARK-windows-x64.exe |
| Installer | installed | SPARK-windows-x64-setup.exe |

Both share the existing Tauri identifier, settings, sources, collections and application-local data. Neither distribution moves or deletes these data on upgrade. Native distribution checks must remain independent of filenames. Unmarked development builds remain manual-only.

## Installer configuration

Use Tauri's NSIS target, per-user installation by default, existing canonical SPARK icon and Nyx-Asteria publisher metadata. This is a proposed packaging baseline, not a verified installer. A separate configuration overlay activates bundling only for installer builds; default cargo builds retain bundle.active=false. No administrator elevation should be required for the normal per-user application install. Verify actual shortcut, uninstall, update and WebView2 behavior on Windows.

## Remaining implementation

- Build portable and installed images in separate target directories or equivalent isolated build invocations, using explicit markers.
- Add an explicit validation/package workflow with no automatic public release or production-secret use on ordinary CI.
- Integrate verified installed update handoff, operation gating, restart and failure handling without portable file replacement in Program Files or the installer-managed destination.
- Confirm version metadata, shortcuts, uninstall, preservation of settings and existing data, WebView2 prerequisites and portable/installed coexistence.
- Apply production signatures in a trusted release workflow only; physical acceptance uses exact RC1 assets after all implementation phases.

This commit adds configuration and build-marker enforcement only. No NSIS installer has been generated or executed. Tauri overlay compatibility must be checked in the packaging validation job.

## Packaging automation

Added `desktop/scripts/package-windows.ps1` and manual-only `Windows packaging validation` workflow. The script requires a fresh output directory, separate Cargo target roots, explicit portable/installed markers, locked portable dependencies, canonical filenames and SHA256SUMS.txt. It uses Tauri CLI v2 for NSIS; the workflow generates a lockfile and verifies output checksums. No automatic push trigger, artifact upload, production signing or release. Actual invocation/CLI compatibility and installer behavior are pending. Local testing can use Emerald's Windows VM when requested; Debian host testing belongs to phase 5.
