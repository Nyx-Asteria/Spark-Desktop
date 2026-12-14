# Windows distribution

SPARK 1.0 uses a standalone Windows x64 executable, `SPARK-windows-x64.exe`. Run as an ordinary user with Microsoft Edge WebView2 available. No installer is required. Settings, sources, collections and recovery data are kept in Tauri's per-user application directories; portable describes deployment, not zero writes to AppData.

## Install and update

Download the signed portable executable from Releases when available and compare its SHA-256 with the supplied checksums. Use SPARK's application update controls to check, download, verify and apply a newer signed portable build. Review the update before approving replacement. Do not move or delete updater recovery files during an update. An unmarked development executable cannot replace itself automatically.

## Build from source

`desktop/scripts/package-windows.ps1` builds the portable image in an isolated target directory using the committed Cargo lockfile, verifies x64 PE/GUI structure and writes SHA256SUMS.txt. Use Windows with Rust and Visual Studio C++ build tools. The optional NSIS scaffold is not a supported 1.0 distribution.

## Validation status

The signed RC1 portable build was tested on Windows. The live RC1-to-1.0 signed GUI upgrade, rollback and data preservation are still to be verified on physical hardware. Release signatures are created only in the trusted signing workflow. Vehicle package trust is handled separately by HMG-API.
