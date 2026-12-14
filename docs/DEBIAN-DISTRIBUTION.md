# Debian distribution

SPARK 1.0 provides a native amd64 Debian package built against Debian 12. Other architectures and distributions are not validated. The RC1 package was tested on the owner's newer Debian desktop.

## Install

Download the signed `SPARK-linux-amd64.deb` from Releases when available and compare its SHA-256 with the supplied checksums.

```sh
sudo apt install ./SPARK-linux-amd64.deb
```

Launch SPARK from the desktop menu as an ordinary user. The package installs /usr/bin/spark and the desktop launcher and icon. Settings, sources, collections and recovery data remain in the per-user application directories.

## USB media

Use an ordinary desktop automount under /media or /run/media, or a single mount under /mnt, with user write permission. SPARK does not mount, format, change ownership or elevate privileges. Only unambiguous USB exFAT volumes with valid capacity and UUID are eligible.

## Updates

SPARK downloads and verifies the signed application .deb, then offers Save package. Canceling or a failed export retains the staged download; existing files are preserved. Install the exported package using APT as above. SPARK does not launch sudo or replace a package-managed executable. Vehicle-package signature warnings are separate.

## Build and validation

`desktop/scripts/package-debian.sh` builds an isolated package with the committed Cargo lockfile and explicit distribution marker. Packaging checks include architecture, launcher, dependencies and checksums. Physical RC1 acceptance covered launch, ordinary-user USB operations and the desktop interface. The final stable package and real RC1-to-stable signed update export and APT upgrade remain to be verified.
