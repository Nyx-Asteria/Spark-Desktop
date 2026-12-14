# SPARK 1.0.0-rc.1 — physical acceptance

Status: not executed. Use only artifacts from the same manually dispatched signed candidate workflow. Record the source commit, run ID, SHA-256, platform, OS version and outcome for each group. A failed or untested item must not be recorded as passed. No public release until owner approval.

## A. Candidate setup

- [ ] Windows: extract candidate to a writable local NTFS directory, verify SHA-256 with Get-FileHash, launch as ordinary user on Emerald's Windows VM. Confirm WebView2, version in chrome and Settings, no startup errors, single-instance behavior.
- [ ] Debian: verify SHA256SUMS.txt, inspect package metadata, install with sudo apt install ./SPARK-linux-amd64.deb, launch from desktop menu as ordinary user on Emerald. Confirm version, WebKit, file dialogs, clipboard and local user data.
- [ ] Preserve backups of application data and a sacrificial exFAT USB. Never use irreplaceable media for interrupted-transaction tests.
- [ ] Record real candidate screenshots on both platforms; existing README images are development screenshots.

## B. Package Hub and sources (both platforms)

- [ ] Import individual public GitHub repository, direct manifest, community catalog; duplicate imports preserve existing settings.
- [ ] Link existing imports without adding missing/deleted repositories; no-match result in footer.
- [ ] Refresh all, disable/enable source, local manifest edit, remove source; collections and USB files are not silently deleted.
- [ ] Icons, previews and list, sorting, artwork fallback, release picker, long version titles, Markdown changelog, back navigation and focus.
- [ ] Add to collection disabled for missing/unavailable release; enabled without USB when otherwise eligible.
- [ ] Collections: create, pin separate versions, select batch, preserve missing members, edit/remove collection metadata only.

## C. USB and recovery (both platforms)

- [ ] No USB: Install disabled, no phantom drive. Mounted USB exFAT: label, capacity, free space, automatic scan and refresh. Internal/non-exFAT drives excluded.
- [ ] Debian: ordinary user permissions, one mount under /media, /run/media or /mnt; no elevation or automount. Read-only/unwritable media refuses writes without damaging existing data.
- [ ] Ordinary install of newer Brake Indicator from Hub alongside older locked build (original Pass 6 blocker). Repeat collection and batch path. Existing versions remain; older build protection follows policy.
- [ ] Explicit update of exact unlocked target; locked target asks/keeps/skips according to setting. Never overwrite unknown filename collision or same-version different hash.
- [ ] Test-key signed and release-key signed archives transfer without signature-material warning. Unsigned/missing material prompts once; cancel leaves drive unchanged; continue transfers only after integrity checks. HMG-API decides actual signature validity.
- [ ] Lock/delete exact package, cancel deletion, preserve unrelated files. Verify changes persist after disconnect/reconnect.
- [ ] Inspect legacy SPARK-EDIT/TXN data on a backed-up fixture: migrate or reclaim verified completed records only; preserve incomplete/unowned/ambiguous data and report recovery.
- [ ] Pause/resume and controlled interrupted transfer with disposable media; reject different drive or changed content; no loss of unrelated files.
- [ ] Check .SPARK managed storage and HMGAPI/updates paths; internal files hidden from normal contents view unless requested.
- [ ] Record transfer times and UI responsiveness; no unsupported throughput claim.

## D. Logs and visual acceptance (both platforms)

- [ ] Open categorized NCPU/NWP/STBT/Comfort and HMG-API logs, unknown category, short/long session pairing, raw view, level colors.
- [ ] Open recognized log directly from Contents, preserve tree expansion and scroll on back; export file/session ZIP away from source USB, copy sanitized text.
- [ ] Kia, Hyundai Light, Hyundai Dark, Genesis: restart persistence, contrast, dialog buttons, empty states, sidebar transitions, collection and repository row highlight, approved pencil/trash/lock animations, progress/footer text. Confirm no clipping at supported window dimensions.

## E. Application updater

- [ ] Real signed candidate sidecars match exact version, filename, bytes and embedded production public key.
- [ ] Use controlled newer signed test release or isolated fixture; RC1 cannot update to itself. Never publish a public release solely to trigger an update test.
- [ ] Windows: verified update, restart, old/new process lifecycle, healthy acknowledgement, rollback on failed startup, interrupted recovery and app-data preservation. Test only in VM with backup. Verify update cannot interrupt an active USB mutation.
- [ ] Debian: verified download, cancel/retry save, collision preservation, save and APT upgrade, retained user data; remove/reinstall preserves user data. No privileged execution by SPARK.
- [ ] Missing/bad signature, wrong digest/version, offline check and unsupported distribution do not execute replacement.
- [ ] If no controlled newer signed release is available, record live updater acceptance as blocked; isolated native regression is not equivalent to real GUI acceptance.

## F. Release decision

- [ ] Windows and Debian candidate builds and native/frontend regression passed from the exact same source.
- [ ] Record outstanding failures, environment limitations, and owner disposition. Fix targeted defects in RC2 if needed; do not expand 1.1 scope.
- [ ] Owner approves release. Stable 1.0.0 must be built and signed for its own version; never rename RC1 artifacts to stable because the signature and binary version bind the original version.
