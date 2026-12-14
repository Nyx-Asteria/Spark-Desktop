# SPARK application updater — RC1 design contract

Current implementation discovers releases, validates candidate metadata, and implements a private streaming download/staging primitive with independent size and SHA-256 readback verification. Preparation is exposed over native IPC and cannot execute an update yet.

## Proposed distribution names

- Windows x64 portable: SPARK-windows-x64.exe
- Windows x64 installer: SPARK-windows-x64-setup.exe
- Debian amd64: SPARK-linux-amd64.deb

Names are provisional until packaging is finalized. GitHub Actions preview artifacts are not public release assets and must not be treated as update sources.

## Verification boundaries

1. Native discovery uses the official repository only, strict SemVer, bounded responses, stable/RC channel rules.
2. Candidate assets require an exact platform filename, exact official release URL, a bounded nonzero byte count, and GitHub's SHA-256 asset digest. Duplicate names are rejected.
3. Download primitive streams to a unique temporary directory using a non-executable payload.part filename, bounds size, validates SHA-256, syncs and reads back bytes, reports byte progress, and cleans on drop. Staging now uses Tauri app-local data/ApplicationUpdates with unique per-operation directories and held directory checks. Native operation exclusion remains required before execution.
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

The verification primitive uses ed25519-dalek strict verification. The owner-provisioned production public key is stored in desktop/update-public-key.txt and embedded at compile time. Test-only deterministic keys are never trusted. The owner confirmed creation of the SPARK_UPDATE_PRIVATE_KEY repository Actions secret; its contents are not accessible to this chat. The signature binds the artifact digest and size, which must independently match downloaded bytes. The native preparation pipeline now re-fetches release metadata, checks the displayed version and platform filename, verifies the bounded same-release .sig sidecar digest and publisher signature before downloading payload bytes, and retains an owned stage with re-verification. Preparation is exposed over IPC; execution remains unwired.

## Owner decisions remaining

Choose signing key custody and release signing workflow, installed vs portable detection and Debian update mechanism. Stable channel excludes prereleases; RC channel can upgrade to newer candidates or stable. No automatic downgrade. Current notification uses Later / Copy release link pending verified installation.

## Release signing tooling

`python desktop/scripts/sign-update.py 1.0.1 path/to/SPARK-windows-x64.exe` signs one explicit artifact using OpenSSL and the environment secret SPARK_UPDATE_PRIVATE_KEY. It checks that the private key matches the embedded public key, verifies its generated signature, refuses existing sidecars and writes only the public .sig file. Run exclusively on trusted release jobs with the secret scoped to the signing step. Do not sign pull requests or preview artifacts. Workflow integration and actual secret-backed signing validation are pending; no release has been created.

## Preparation state

Native prepare_app_update accepts only version, platform artifact name and a progress channel. It performs a fresh official release lookup and signature verification, stages under app-local data, and retains one authorized payload in process-owned state. app_update_status reports idle/preparing/ready; discard_app_update drops a ready payload. Concurrent preparation is rejected and a failed or dropped preparation resets to idle. Byte progress is throttled to 100 ms with first/last updates. No filesystem path or execution command is returned. Crash leftovers are not automatically deleted. Frontend and safe replacement are pending.

## Preparation UI

The themed update dialog exposes Download for native candidate assets with structurally valid same-release signature metadata. If multiple platform distributions are present, the user explicitly chooses the distribution; automatic installed/portable detection remains pending. Shows signature verification, byte progress, final verification and a verified-stage notice. Later/escape are unavailable during preparation; Discard explicitly drops a ready stage. Failures are shown in the dialog, and unsigned or unsupported releases retain the manual release-link path. Installation remains disabled. Native shutdown exclusion and live signed-release acceptance remain pending.

## Native shutdown reservation

InstallSession now reserves shutdown using a nonblocking attempt on the same mutex held throughout lock/delete/edit recovery, also rejecting running install transactions. A reserved session rejects later USB mutations and install reviews/starts. Normal window CloseRequested uses this guard (including OS close); active transactions prevent closing. Reservation release is available for failed future updater handoff. Force termination and process crashes cannot be prevented. Actual replacement and explicit user-facing close-blocked status are pending.

## Portable replacement foundation

Added an unexposed filesystem transaction primitive for same-directory portable executable publication: verified exclusive candidate copy, exact old/new identities, no-clobber backup and publication, conservative recovery classification, and restoration of an absent original. It uses hard links, which require filesystem support (e.g. NTFS; FAT/exFAT unsupported), and intentionally preserves ambiguous artifacts. This is not the final Windows replacement mechanism: durable journal, helper process, process ownership, health acknowledgement, unsupported-filesystem policy and rollback of a launched but unhealthy new executable still need implementation and physical validation. No execution command exists.

## Portable recovery receipt and rollback

Added bounded immutable schema-1 receipts recording target version and old/new byte identities, persisted exclusively with file synchronization (directory synchronization on Unix). Receipt parsing rejects unsupported schema, invalid identities, unknown fields, oversize files and symlinks/reparse points. The recovery classifier distinguishes backup-created and publication-before-candidate-cleanup states. A rollback primitive preserves the failed new image under an exclusive sibling name and restores the verified old image only after the new process exits. These are unexposed primitives: receipts do not authenticate a payload, establish transaction ownership or prove startup health. Windows directory durability, helper orchestration, FAT/exFAT handling and physical power-loss validation remain open.

## Helper supervision and startup acknowledgement foundation

Added pure bounded startup decisions and an exact Child handle supervisor. A running child with a valid acknowledgement before deadline is accepted; an observed exited child is eligible for rollback; a timed-out live child or unavailable process observation requires review, never automatic replacement while running. Acknowledgement identity binds schema, launch token, version, executable digest and PID. No launch or acknowledgement transport is wired yet; unpredictable token generation, private handoff, native/UI readiness, helper entry point and transaction ownership remain required. No automatic termination is implemented.

## Independent portable handoff validation

The helper-side validation module now defines a bounded, exclusive handoff record containing only launch token, target version, exact old/new identities and publisher signature. It derives payload.part and handoff.json from the caller-owned directory, rejects arbitrary fields, wrong tokens, reparse points and invalid signatures, and rechecks the actual payload against the embedded production key. The native writer requires the same signature and payload checks. This is not yet an authenticated interprocess transport: token generation/transfer, original process handle and destination ownership, helper entry point, positive production-key fixture and startup orchestration remain outstanding. No replacement or launch is exposed.

## Coordinated portable transaction

ValidatedHandoff now feeds a single PortableTransaction that checks the original executable identity, reserves fixed sibling names without overwriting existing artifacts, persists the receipt before copying the candidate, and binds publication and rollback to the same verified handoff and held destination directory. Publication and rollback methods are internal and require the future helper to independently establish exact process exit and exclusive destination ownership. The current path is restricted to an absolute SPARK.exe location; renamed portable executables are not yet supported by this coordinator. No helper entry point or execution IPC is enabled. A positive production-signed transaction test remains unavailable until signing workflow validation.

## Windows process-exit synchronization

Added a Windows owned process-handle wrapper with PID consistency checking and bounded WaitForSingleObject. It does not reopen processes by PID or terminate them. The helper must receive a duplicated handle with SYNCHRONIZE and process-query rights from the authenticated parent handoff; that transport and helper entrypoint are not implemented yet. Timeout or wait failure must prevent publication. Windows-only test waits on a real short-lived child process; portable test covers timeout bounds. No execution path enabled.

## Windows handle transfer and process-derived destination

Added a restricted DuplicateHandle operation that transfers the current process handle directly into an already spawned child (SYNCHRONIZE and limited process query only, non-inheritable). The destination executable path can now be derived from QueryFullProcessImageNameW on that exact handle, rather than a caller-supplied path. The portable coordinator exposes a bounded wait-and-publish method; raw publication is private. The transport for the remote handle value, helper spawn/entrypoint, authenticated readiness handshake, and interprocess exclusion still need implementation. Windows validation pending. No updater execution enabled.

## Private helper handshake transport

Added bounded length-prefixed JSON request/ready frames and Windows parent-side negotiation over a spawned child's piped stdin/stdout. The parent transfers its restricted process handle to the exact child and sends the token and PID, then requires a matching readiness response from the still-running child within 30 seconds. Failure must keep the parent alive and terminate/reap the helper; that cleanup and the actual spawn/receiver entrypoint are not wired yet. No execution IPC enabled. Tests cover framing, truncation, bounds and mismatched PID.

## Helper launch and receiver implementation

Added internal Windows launch/receive functions. Launch copies the running SPARK executable into the owned stage with exact byte verification and starts that copy with piped stdio and a fixed helper-mode argument. Negotiation failures terminate/reap only the spawned child, keeping the parent alive. Receiver derives the stage from its own executable location, validates the signed handoff, adopts the transferred process handle, compares its image with the original, and prepares the transaction before acknowledging readiness. The production CLI entrypoint is deliberately not wired: raw handle transport must be treated as trusted only after private parent-channel validation, and destination interprocess exclusion, explicit publication authorization, stage lifetime, cleanup, restart and health acknowledgement remain required. No live update is enabled.

## Explicit publication authorization

The private helper protocol now keeps the parent input pipe open after readiness. Launch returns a PreparedHelper, which must receive explicit authorization from the native parent before sending a separate Commit frame bound to both PIDs and the token. Receiver does not return a prepared transaction for publication unless the Commit frame validates; EOF or invalid authorization prevents publication. Production entry point remains disabled. Abandoned prepared-stage cleanup, interprocess destination ownership, bounded receiver wait and commit acknowledgement, parent shutdown wiring and restart are still required.

## Destination reservation and commit acknowledgement

Portable preparation exclusively creates a persistent destination reservation marker before staging sibling files, holds the file and checks its token before mutation. Existing reservations block another helper; automatic reclamation is not enabled. The parent retains both pipes and requires a matching second acknowledgement after commit within 30 seconds, otherwise attempts to terminate/reap the helper. This is cooperative exclusion between updater helpers, not an application-wide single-instance lock or protection from arbitrary same-user filesystem changes. Failed preparation can leave a marker requiring review. Production activation remains disabled pending lifecycle and cleanup integration.

## Integrated helper replacement/restart path

The internal authorized helper lifecycle now receives the validated transaction, waits for original process exit, publishes, starts the verified replacement with private health pipes, and supervises its exact child handle for up to 60 seconds. A launch failure or observed child exit before acknowledgement restores the old image and attempts to restart it. A live timeout retains the backup and requires review. The health acknowledgement constructor derives version, executable hash and PID locally. Neither helper nor health mode is dispatched from main yet; native/UI readiness, parent activation and stage lifetime, accepted-transaction cleanup, single-instance coordination and signed end-to-end tests remain blockers. No automatic update is enabled.

## Application startup acknowledgement

The native application now recognizes the exact Windows health-mode argument, consumes a bounded token frame from stdin, and owns it in managed state. The frontend invokes a parameterless acknowledgement only after settings load succeeds, render/catalog drawing runs and two animation frames are scheduled. The native command derives executable identity and version locally and emits a one-shot framed acknowledgement; ordinary launches are no-ops. This confirms initial UI/settings readiness, not full network or USB availability. Parent updater activation and helper main dispatch remain disabled; direct health-mode invocation without a supplying pipe can block on stdin and must be hardened before release. Native and frontend validation pending.

## Native parent activation and retained stage

Added internal Windows activate_portable consuming only an already reviewed matching portable stage, reverifying it, generating a 256-bit token through BCryptGenRandom, reserving native USB shutdown, retaining the stage beyond TempDir drop, writing the signed handoff and launching/authorizing the helper. Failure releases the shutdown reservation and preserves the stage for review. Health-mode token input is bounded to five seconds. The parent activation function is deliberately not registered with IPC and does not exit the application: installed-vs-portable identification, single-instance exclusion, authenticated helper dispatch, cleanup and end-to-end execution are still blockers. No live execution or release enabled.

## Distribution policy and accepted transaction cleanup

Added compile-time SPARK_DISTRIBUTION policy (portable, installed, debian; unknown by default) with platform validation. Native portable activation and helper transaction preparation reject non-portable builds. The packaging phase must compile separate installed/portable images and explicitly set this marker; no current build is silently classified as portable. Official portable filename SPARK-windows-x64.exe is now accepted alongside SPARK.exe. On healthy restart, the helper persists an acceptance receipt, checks exact identities and removes the verified previous executable and reservation, retaining the signed stage for later recovery inspection. Cleanup failure remains a review state; interrupted/rollback reservations and stage garbage collection are not automatically reclaimed. Helper dispatch and IPC activation still disabled. Native CI pending.

## Windows application instance lease

Normal Windows GUI startup acquires a session-local named mutex on the main thread and retains it until process shutdown. A second normal instance fails closed. Portable publication also acquires the same mutex after verified original process exit; if another instance won the race, publication is withheld. Mutex acquisition is nonblocking and abandoned ownership is recoverable by Windows. The lease is scoped to a Windows session, not all users/sessions; restart/rollback gap and user-visible duplicate-instance feedback remain to be addressed. Production helper dispatch and execution IPC are still disabled. Native validation pending.

## Restart gate and private helper dispatch

Added a separate session-local update gate held by the helper across replacement, restart and rollback. Ordinary GUI launches briefly acquire the gate before the instance lease; health-mode restarts can bypass the gate only with a token matching the local reservation and piped standard streams. Rollback reacquires the GUI instance lease before mutation and launches the restored image through health mode. The private helper dispatch is now wired before Tauri startup, restricted to explicit portable distribution and pipe streams; raw transferred handles are checked before adoption. This is not a same-user security boundary. Public execution IPC remains disabled. Interrupted reservation recovery, reliable rollback acknowledgement, helper diagnostics, packaging and signed end-to-end validation remain pending.

## Portable Update action integration

Registered distribution, automatic-install eligibility and explicit install IPC. The native command accepts only the previously verified exact portable version and explicit confirmation, performs blocking helper negotiation off the GUI thread, exits only after acknowledgement and reserves USB shutdown separately from ordinary close. The frontend offers Download then Update and restart only when native eligibility allows the portable asset. Installed, Debian and unknown builds use manual release links. Existing recovery sibling files block automatic installation. This is implemented but not end-to-end validated; packaging must mark portable builds, interrupted recovery remains manual, and release signing plus Windows real-process regression are mandatory before release.

## Aborted prepublication transaction cleanup

When the helper receives EOF, rejected authorization, a readiness/commit pipe error, or observes the original process exit timeout, it now attempts cancellation of an unpublished transaction. Cleanup requires the signed stage, matching receipt and reservation, exact old executable, no backup/failed sibling, and an absent or exact new candidate. Only the verified candidate and reservation are removed; unexpected files remain untouched. The stage remains retained. Abrupt helper termination, failures before transaction preparation completes, and postpublication interrupted states still require explicit recovery. Native CI pending; previous native 59/60 and frontend 94 passed. No release build.

## Confirmed rollback cleanup

Restored previous SPARK now receives the private restart token and is supervised for up to 60 seconds with exact PID, original executable hash and helper build version. After its actual UI acknowledgement, a rolled-back receipt is persisted and verified backup/failed siblings and reservation are removed. Signed staged payload and receipts remain for inspection. Missing/tampered siblings or failed restart retain evidence and block another automatic update. Tests exercise exact cleanup and rejection of unexpected candidate and modified failed image. Abrupt interruption during cleanup remains review-required; real Windows signed lifecycle testing pending.

## Persistent helper outcome diagnostics

Authorized helper records a bounded schema-1 outcome.json in its validated retained stage after publication failure or completion of restart supervision. Contains target version, terminal phase and success flag, not token, filesystem paths or raw OS errors. Exclusive create prevents overwriting an earlier outcome. Acceptance/rollback receipts remain the authoritative transaction evidence; diagnostics are best effort and cannot change update result. Errors before authorized transaction acquisition and abrupt process death may lack an outcome. UI recovery reporting and signed process-level validation remain outstanding.

## User-visible interrupted-update status

Added read-only native recovery status for the four fixed executable sibling names. Portable update eligibility shares the same check, including inaccessible or unexpected file types. Settings reports recovery before the network release check, and the update dialog distinguishes recovery from distribution restrictions. Unknown files are never deleted or opened; status lists fixed names only, not paths. A regression covers unrelated files, candidate and unexpected directory. This is conservative detection, not automatic interrupted-transaction repair. Native/frontend validation pending.

## Interrupted cleanup preflight and frontend regression

Fixed the outdated manual-check assertion from frontend run 95 and added a behavioral VM regression proving that offline release checks retain the native recovery warning. Transaction preflight now verifies original, sibling absence and signed payload before creating the destination reservation, reducing stranded markers on early errors. Reservation reparse points are rejected. Restored-image sibling cleanup is idempotent for already-removed exact siblings, while rejecting unexpected bytes. This prepares retry after an interrupted cleanup; discovering the signed stage and authorizing recovery from the running GUI are not yet wired. Native/frontend CI pending.

## Explicit interrupted transaction repair

Portable Settings now offers a confirmed recovery action. Native recovery acquires the update gate, locates exactly one matching signed retained stage using the local reservation token (bounded scan of 1024 entries), verifies the receipt and running image, and clears only an intact unpublished candidate or matching accepted/rolled-back cleanup siblings. It never replaces a running executable, never treats mere launch as acceptance, and refuses ambiguous, unsigned or conflicting records. Missing executable and nonterminal postpublication states still require manual review. Native/frontend CI pending.

## Shared real-process startup supervision

Update and rollback now use one production framed-pipe supervisor, binding token/version/hash/PID to the exact child and bounded liveness observation. Added cross-platform real child exit regression using cmd.exe/sh, verifies rollback decision when no acknowledgement arrives. Existing frame/identity tests remain. Helper also refuses signed same-version or older payload independently of the parent. Full signed portable GUI launch/health success and rollback acceptance still require packaging-marked Windows execution; this is a component integration test, not full lifecycle certification. Native CI pending.

## Successful real-child pipe regression

Native CI 67 passed. Added standalone Rust fixture compiled during the native test, exercising actual framed stdin/stdout, matching child PID/token/version/hash acceptance and rejection of a wrong hash followed by child exit. This is isolated from production signing and never modifies a running application. Full signed portable replacement and actual GUI initialization still need validation with packaged Windows builds.

## Signed isolated Windows replacement regression

Native CI 68 passed. Added a Windows-only integrated replacement test using two real Rust fixture executables, canonical Ed25519 test signatures, actual candidate/backup publication, framed health acknowledgement, accepted cleanup and failed-start rollback/restored acknowledgement cleanup. Test key and fixture flag exist only under cfg(test,windows); production verification is explicitly asserted to reject fixture signatures. The fixture supplies its expected hash from a test file and does not exercise Tauri UI initialization or production helper dispatch. No production secret, release artifact or publish workflow used. Native CI pending.

## Helper authorization final hardening

Native signed isolated lifecycle run 69 passed. Private helper checks the OS-recorded parent PID, duplicates the supplied process handle to restricted local rights rather than adopting/closing arbitrary numeric handles, requires a normal direct child of the fixed SPARK local-data update directory, and bounds the preauthorization exchange with a 75-second helper watchdog. Stable builds independently reject prerelease targets. Watchdog timeout may leave recovery evidence; it never terminates the GUI. These are cooperative same-user safeguards, not a sandbox against a malicious local account. Native CI pending. Production-marked GUI and release-secret signing remain packaging/physical acceptance gates.
