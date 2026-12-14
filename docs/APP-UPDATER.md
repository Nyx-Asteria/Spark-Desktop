# SPARK application updater — RC1 design contract

Current implementation discovers releases, validates candidate metadata, and implements a private streaming download/staging primitive with independent size and SHA-256 readback verification. It is not exposed over IPC and cannot execute an update yet.

## Proposed distribution names

- Windows x64 portable: SPARK-windows-x64.exe
- Windows x64 installer: SPARK-windows-x64-setup.exe
- Debian amd64: SPARK-linux-amd64.deb

Names are provisional until packaging is finalized. GitHub Actions preview artifacts are not public release assets and must not be treated as update sources.

## Verification boundaries

1. Native discovery uses the official repository only, strict SemVer, bounded responses, stable/RC channel rules.
2. Candidate assets require an exact platform filename, exact official release URL, a bounded nonzero byte count, and GitHub's SHA-256 asset digest. Duplicate names are rejected.
3. Download primitive streams to a unique temporary directory using a non-executable payload.part filename, bounds size, validates SHA-256, syncs and reads back bytes, reports byte progress, and cleans on drop. Final app-owned local staging location and native operation exclusion must be established before exposing the command.
4. Automatic replacement additionally requires a publisher signature verified against a trusted public key embedded in SPARK. GitHub asset digest alone is not authenticity. Signing key provisioning and format require owner agreement; no private key committed.
5. Revalidate the selected release and staged bytes before execution. No arbitrary URL or path supplied by frontend.
6. Native mutation exclusion must prevent closing/replacing SPARK during an active USB transaction. UI idle checks alone are insufficient.
7. Portable replacement, installed Windows update and Debian package update have separate execution paths. Preserve app identifier, config and recovery data; failed updates must leave a runnable previous version.
8. No update execution until these conditions have been implemented and tested.

## Proposed signature wire format

Ed25519 detached signature over the exact UTF-8 text below, with LF line endings and a final LF. Version is canonical SemVer without a v prefix. Size is decimal bytes and SHA-256 is lowercase hexadecimal. Signature is standard padded base64, optionally followed by one LF. Proposed sidecar name is the artifact filename plus .sig.

```text
SPARK application update v1
repository=Nyx-Asteria/Spark-Desktop
version=1.0.1
asset=SPARK-windows-x64.exe
size=123
sha256=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
```

The verification primitive uses ed25519-dalek strict verification. The owner-provisioned production public key is stored in desktop/update-public-key.txt and embedded at compile time. Test-only deterministic keys are never trusted. The owner confirmed creation of the SPARK_UPDATE_PRIVATE_KEY repository Actions secret; its contents are not accessible to this chat. The signature binds the artifact digest and size, which must independently match downloaded bytes. The native preparation pipeline now re-fetches release metadata, checks the displayed version and platform filename, verifies the bounded same-release .sig sidecar digest and publisher signature before downloading payload bytes, and retains an owned stage with re-verification. It is not exposed over IPC. Execution remains unwired.

## Owner decisions remaining

Choose signing key custody and release signing workflow, installed vs portable detection and Debian update mechanism. Stable channel excludes prereleases; RC channel can upgrade to newer candidates or stable. No automatic downgrade. Current notification uses Later / Copy release link pending verified installation.

## Release signing tooling

`python desktop/scripts/sign-update.py 1.0.1 path/to/SPARK-windows-x64.exe` signs one explicit artifact using OpenSSL and the environment secret SPARK_UPDATE_PRIVATE_KEY. It checks that the private key matches the embedded public key, verifies its generated signature, refuses existing sidecars and writes only the public .sig file. Run exclusively on trusted release jobs with the secret scoped to the signing step. Do not sign pull requests or preview artifacts. Workflow integration and actual secret-backed signing validation are pending; no release has been created.
