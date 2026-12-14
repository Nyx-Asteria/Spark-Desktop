<p align="center">
  <img src="docs/assets/readme/spark-banner.svg" width="100%" alt="SPARK Desktop · Software Package Administration &amp; Repository Kit">
</p>

<p align="center">
  <a href="https://github.com/Nyx-Asteria/Spark-Desktop/actions/workflows/windows.yml"><img src="https://img.shields.io/badge/Windows-x64-7B65BE?style=flat-square" alt="Windows x64 test builds"></a>
  <a href="docs/DEBIAN-DISTRIBUTION.md"><img src="https://img.shields.io/badge/Debian-amd64-7B65BE?style=flat-square" alt="Debian amd64"></a>
  <a href="https://github.com/Nyx-Asteria/Spark-Desktop/releases"><img src="https://img.shields.io/badge/Release-1.0-465C94?style=flat-square" alt="SPARK 1.0 release line"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-FIZZY%201.0-8254B5?style=flat-square" alt="FIZZY License 1.0"></a>
</p>

<p align="center">
  SPARK Desktop brings packages, USB media, and diagnostic logs together for automotive package managers such as <a href="https://github.com/Open-HMG/HMG-API">HMG-API</a> and Nemesis.
  Pick the release you want, keep the build you trust, and find the logs from your next test.
</p>

<p align="center">
  <a href="docs/README.md">User guide</a> · <a href="#quick-start">Quick start</a> · <a href="#inside-spark">Inside SPARK</a> ·
  <a href="#community-catalog">Community catalog</a> · <a href="#for-package-authors">For package authors</a>
</p>

<p align="center">
  <img src="docs/assets/readme/hub.webp" width="100%" alt="SPARK Desktop Package Hub with release choices and package artwork">
  <br><sub>Package Hub on Windows, shown in the Genesis theme from a development build.</sub>
</p>

## Quick start

> SPARK 1.0 supports Windows x64 portable and native Debian amd64 distributions. Check Releases for available signed builds.

1. **Get SPARK.** Published builds are listed under [Releases](https://github.com/Nyx-Asteria/Spark-Desktop/releases). If you’re participating in testing, use the [Windows Actions build](https://github.com/Nyx-Asteria/Spark-Desktop/actions/workflows/windows.yml) you were asked to test. Compare the downloaded artifact’s SHA-256 with the supplied checksum. Windows uses a standalone executable; Debian uses a native amd64 package.
2. **Add a source.** In **Repositories**, paste a public GitHub repository URL or a direct manifest URL. You can start with the [community catalog](#community-catalog) or use your own sources.
3. **Pick your packages.** Open **Package Hub**, choose the release you want, and connect a backed-up USB drive. Review the destination and selected versions before transferring.
4. **Check the USB.** Open **USB Library** to review what’s on the drive. Lock a working version if you want SPARK to protect it from deletion or replacement, then safely eject the drive.

SPARK prepares packages on removable media. It does not install mods onto the head unit itself or flash firmware. Follow the instructions for your package manager, its version, and the package you’re using.

### Platform setup

| Platform | Release artifact | Setup |
| --- | --- | --- |
| Windows x64 | `SPARK-windows-x64.exe` | Run the executable as an ordinary user with WebView2 available. No installer required. |
| Debian amd64 | `SPARK-linux-amd64.deb` | Run `sudo apt install ./SPARK-linux-amd64.deb` to install the application and dependencies, then launch SPARK normally. |

Use the matching artifact from Releases when available. Windows and Debian RC1 builds have been exercised on physical hardware; the final stable build requires targeted verification. See [Windows distribution](docs/WINDOWS-DISTRIBUTION.md) and [Debian distribution](docs/DEBIAN-DISTRIBUTION.md) for details.

On Windows portable builds, signed application updates can be downloaded and installed through SPARK. On Debian, SPARK verifies and saves the update package for installation through the native package manager. The actual RC1-to-stable upgrade remains to be verified.

Use mounted USB exFAT media. SPARK does not format drives, change mount permissions, or install packages directly onto the vehicle. Missing package signature material triggers a warning; HMG-API determines whether a vehicle package signature is valid. Archive integrity checks still apply.

## Inside SPARK

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/readme/package-detail.webp"><img src="docs/assets/readme/package-detail.webp" alt="Package details with artwork and release selection"></a>
      <br><strong>Package details</strong><br>
      Browse artwork, changelogs, and GitHub releases. Choose a specific build instead of defaulting to the newest.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/readme/collections.webp"><img src="docs/assets/readme/collections.webp" alt="Collections in the Package Hub"></a>
      <br><strong>Collections</strong><br>
      Group packages you use together, choose versions independently, and prepare the collection in one batch.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/readme/usb.webp"><img src="docs/assets/readme/usb.webp" alt="USB Library with locked builds and available updates"></a>
      <br><strong>USB Library</strong><br>
      Keep multiple builds of a package, lock the ones you want to preserve, and review updates before changing the drive.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/readme/usb-contents.webp"><img src="docs/assets/readme/usb-contents.webp" alt="Expandable folders and files in the USB Contents tree"></a>
      <br><strong>USB Contents</strong><br>
      Expand folders in place, inspect what’s on the drive, and open recognized logs directly from the file tree.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/readme/logs.webp"><img src="docs/assets/readme/logs.webp" alt="SPARK viewer showing a synthetic session with color-coded statuses"></a>
      <br><strong>Logs Library</strong><br>
      Group diagnostics by package and session. Switch between short and long logs, copy text, or export a session ZIP.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/readme/settings.webp"><img src="docs/assets/readme/settings.webp" alt="SPARK Desktop settings for appearance and the USB Library"></a>
      <br><strong>Settings</strong><br>
      Choose a theme, set your default Package Hub view, and decide how SPARK handles USB updates.
    </td>
  </tr>
</table>

**Make it yours.** Switch between Kia, Hyundai Light, Hyundai Dark, and Genesis themes, and browse Package Hub using its available icon and list views; screenshots appear in package details.

<details>
  <summary>What do USB locks protect?</summary>
  <p>Locks apply to individual archives and are enforced by SPARK. They don’t prevent manual deletion in File Explorer. Adding another version is different from updating a specific existing archive: an explicit update may retire an unlocked build after review. Keep a backup and check the intended build and vehicle compatibility before using it. A transfer checksum is not proof of publisher authenticity.</p>
</details>

## Community catalog

Paste this URL into **Repositories → Add**:

```text
https://raw.githubusercontent.com/Nyx-Asteria/Spark-Desktop/Custom-Manifests/Spark-Repositories.json
```

**Add** imports repositories and can add missing entries. After review, new manifest sources are enabled and refreshed sequentially. A rate limit pauses the import; other failures offer retry or skip. **Refresh Pending** retries enabled sources awaiting discovery or with release errors; **Refresh All** refreshes all enabled sources. **Link existing imports** matches repositories already in SPARK to the community manifest for metadata updates. It doesn’t import missing repositories or restore ones you removed. You can [browse the manifest on GitHub](https://github.com/Nyx-Asteria/Spark-Desktop/blob/Custom-Manifests/Spark-Repositories.json) first.

## Guides

[Using your first USB](docs/guides/first-usb.md) · [Using repository manifests](docs/guides/repositories.md) · [Opening and writing logs](docs/guides/logs.md)

## For package authors

[SPARK manifest documentation](docs/SPARK-MANIFEST.md) covers package metadata, artwork, and release assets. You can maintain a publisher manifest in your own repository rather than relying on the community catalog.

<details>
  <summary>Build from source on Windows</summary>

Install Rust stable, Visual Studio C++ Build Tools, and WebView2. From the repository root:

```powershell
cargo run --manifest-path desktop/src-tauri/Cargo.toml
cargo test --manifest-path desktop/src-tauri/Cargo.toml
cargo build --release --manifest-path desktop/src-tauri/Cargo.toml
```

The development build produces `desktop/src-tauri/target/release/SPARK.exe`. It is not marked as a release distribution and cannot automatically replace itself. See the Windows distribution guide for packaging.

</details>

## Help & credits

[Open an issue](https://github.com/Nyx-Asteria/Spark-Desktop/issues) with the SPARK build, operating system and version, steps to reproduce, and what you expected. For a USB or package issue, include the package and release, relevant error text, and a sanitized log if available. Remove personal paths, identifiers, and credentials before posting.

SPARK Desktop is maintained by **Nyx-Asteria** under the [FIZZY License 1.0](LICENSE). It is an independent desktop companion for automotive package managers, including [Open-HMG’s HMG-API](https://github.com/Open-HMG/HMG-API), with Nemesis and additional framework support planned for 1.1.
