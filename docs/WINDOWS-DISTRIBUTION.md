# Windows distribution — RC1

## Portable-first release scope

SPARK 1.0 targets a standalone Windows x64 executable (`SPARK-windows-x64.exe`) with the existing signed self-updater. No installer is required for the primary distribution. A Windows executable can still depend on WebView2 and saves user settings, sources, collections and recovery state in the existing Tauri application directories; portable here describes deployment, not zero writes to AppData.

The owner questioned the value of an installer. To avoid building a second updater mechanism before it is needed, defer installer delivery and automatic installed-version updates. Preserve the optional NSIS scaffold for future evaluation, with per-user installation, Nyx-Asteria publisher and existing icon; it is not validated or advertised as a supported 1.0 distribution.

## Packaging

`desktop/scripts/package-windows.ps1` defaults to portable only. Requires Windows, a fresh output directory, resolved Cargo lockfile and Rust toolchain. It sets the explicit portable marker, builds in an isolated target directory, copies the canonical executable and writes SHA256SUMS.txt. The optional -IncludeInstaller switch additionally requires Tauri CLI v2, builds a separate installed image and packages NSIS; this path is deferred.

The manual-only Windows packaging validation workflow uses the portable default, verifies checksums and does not upload, sign or publish anything. No release build has been dispatched. Existing unmarked development builds remain ineligible for automatic replacement.

## Acceptance requirements

- Confirm release-mode portable artifact and metadata, WebView2 availability and ordinary non-admin execution.
- Verify actual signed GUI update, rollback and app-data preservation using the final RC candidate; verify on Windows 11 VM before using the owner's main server workstation.
- Production signatures only in trusted release workflow; do not expose signing secrets in ordinary validation.
- Debian packaging remains phase 5.

Installer delivery, shortcuts/uninstall integration, and installed-version updater are deferred, not represented as completed functionality.

## Portable artifact validation

Packaging now explicitly targets x86_64-pc-windows-msvc and checks the resulting image for DOS/PE signatures, x64 machine type, PE32+ and GUI subsystem before copying it. Native validation triggers on build.rs, base Tauri configuration and canonical icon changes, and checks that a marked portable test build actually reports Portable. No release packaging workflow dispatched. The PE validation is a structural check, not a signature or proof of runtime behavior.
