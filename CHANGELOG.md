# Changelog

## 1.0.0 — release preparation

First stable SPARK Desktop release line. Publication and physical stable-build validation are pending.

### Package management

- Public GitHub repositories, publisher manifests, community catalogs and local metadata overrides.
- Icon and list views, package details with Markdown changelogs and numbered screenshots, release selection and collections.
- Unified repository refresh, Refresh Pending and Refresh All; sequential manifest onboarding with retry, skip and rate-limit pause.

### USB and diagnostics

- Reviewed package transfers to mounted exFAT USB media, exact archive integrity checks, version coexistence, individual locks and explicit updates.
- Durable installation recovery, fresh transaction identity after completed installations, and conservative legacy stage cleanup.
- USB contents browser and grouped diagnostic logs, session export and severity coloring.
- Missing vehicle-package signature material prompts a warning; HMG-API remains responsible for signature validity and author trust.

### Desktop

- Kia, Hyundai Light, Hyundai Dark and Genesis themes.
- Windows x64 portable and Debian amd64 distributions, signed application updates, native Linux Paste button and repository scroll preservation.
- Windows installer, authenticated GitHub access and expanded manifest schema are outside 1.0 scope.

### Validation

RC1 underwent Windows and Debian physical testing. Subsequent fixes passed automated native or frontend checks. Stable live update, final USB reinstall reproduction, clipboard and live manifest fixture testing remain to be verified on the 1.0 build.
