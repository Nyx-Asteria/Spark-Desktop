# Package trust — RC1

The owner prefers warnings and informed choices over banning otherwise valid packages. SPARK must never confuse integrity with authenticity. The application updater's separate Ed25519 signing key does not authenticate vehicle packages.

## Evidence and policy

- Archive structure, exact identity, version, size, member hashes, and release asset SHA-256 are integrity checks. Existing mismatch, unsafe path, collision and transaction blockers remain non-overridable.
- A matching GitHub release digest does not establish package publisher signature authenticity.
- Unknown or unverified publisher authenticity is a warning, not a claim of invalid signature. Require explicit informed transfer confirmation; do not silently waive the head unit's own validation.
- Do not claim cryptographic publisher verification until the applicable HMG-API package formats, signature algorithms, canonical bytes and trusted public keys are verified. Do not add an invented SPARK manifest trust schema ahead of 1.1.
- Resume operations must present equivalent trust warnings and revalidate the exact previously reviewed bytes.

## Implementation status

Existing package staging and transaction verification enforce exact archive bytes. Initial Phase 4 change adds explicit publisher signature verification status (currently false) to fresh and resumed native reviews, separates release digest terminology from publisher authenticity, and renders a dedicated trust explanation in USB confirmation.

Next: explicit native trust acknowledgement bound to reviewed transaction, frontend regression coverage, and examination of HMG-API signature formats and trust roots. Current generic confirmation is not yet a separate trust acknowledgement. No package signature verifier is claimed. No changes to vehicle signature enforcement or manifest schema.
