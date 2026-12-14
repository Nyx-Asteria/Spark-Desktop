# Debian distribution — RC1

SPARK targets native Debian amd64 packages, built against Debian 12 as the proposed baseline. Debian 12 and newer compatible desktop environments (including the owner's current Forky systems) require physical acceptance. No support claim is made for other architectures or distributions.

## Packaging and installation

The manual-only Debian packaging validation workflow builds an isolated package, checks the contents, launcher, architecture and SHA-256, and simulates APT dependency resolution. It neither installs nor publishes the package. The build uses the explicit debian distribution marker. The Cargo lockfile is currently generated for validation; pinning release dependencies remains a release acceptance gate.

The intended installation command after a release is:

```sh
sudo apt install ./SPARK-linux-amd64.deb
```

The package installs the binary at /usr/bin/spark and registers the SPARK desktop launcher and icon. Settings, sources, collections and recovery data remain in the existing Tauri per-user directories. Package removal must not erase these directories. A normal SPARK process must never run as root.

## USB media

Use an ordinary desktop automount under /media or /run/media, or a single mount under /mnt, with user write permission. SPARK does not mount, format, change ownership or elevate privileges. Only unambiguous USB exFAT volumes with valid capacity and UUID are eligible. Other mount locations are intentionally excluded for RC1. Existing held-directory, integrity and transaction protections remain enabled; actual exFAT kernel and permission behavior requires physical acceptance.

## Updates

The Debian distribution downloads and verifies the official signed application .deb, then offers Save package. Canceling or a failed export retains the staged download. Existing files are preserved. The user installs the exported package using APT or their package manager; SPARK does not launch sudo or replace a package-managed executable. This is separate from vehicle-package signature presence warnings.

## Acceptance gates

- Verify Debian release-mode packaging and simulated dependencies using the dedicated workflow (not yet dispatched).
- Test the marked package on Emerald, including launcher, WebKit rendering, dialogs and normal unprivileged USB transfers, recovery, locks and deletion.
- Check real signed update export and APT upgrade, settings and recovery preservation, package removal and reinstall.
- Confirm supported desktop portal/backend availability and actual runtime dependencies on Debian 12 and the owner's newer Debian environment.
- Validate Windows and Debian release artifacts from the same release source; no tagging or publication without owner approval.

Native export regression run 49169979403 and frontend platform-dialog regression run 49170042933 passed. Physical acceptance and package build remain outstanding.
