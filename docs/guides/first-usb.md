# Your first USB

[All guides](../README.md)

**You’ll need:** SPARK on Windows or Debian (Debian runtime acceptance pending), a mounted exFAT USB drive with room for the package, and a package intended for your exact vehicle, firmware, and HMG-API version. Back up the drive before using it. SPARK doesn’t format it.

## 1. Find something to try

Open **Repositories → Add** and paste a project’s GitHub URL or a manifest link. Your Hub starts empty, so this is the first step even if SPARK is already installed. If you don't have a source, [start with the community catalog](repositories.md#import-the-community-catalog).

Open **Package Hub**, select the package name or artwork, and read the description and release notes. Use the version picker to choose a specific release. You can browse without a USB drive.

![A package detail page showing a release picker](../assets/readme/package-detail.webp)

## 2. Put the package on USB

1. Connect the drive. Under **USB Library**, check the drive label and drive letter or mount location. If needed, choose **Refresh drives** and select it.
2. Go back to the package and choose **Install**. In SPARK, that means preparing the package **on the USB**, not installing it on the car.
3. Review the package, version, destination, and any warnings. If a package lacks signature material, SPARK asks whether to continue; HMG-API checks the actual signature on the head unit. A signature warning does not override archive integrity failures. Wait for the transfer result. You can check the stored build under **USB Library → Packages**.
4. Safely eject the drive. Follow the package and HMG-API instructions at the head unit.

## 3. Keep a build you know works

Click the lock next to the exact version in **USB Library → Packages**. SPARK won’t delete or replace that locked archive. You can keep another version on the drive; keeping both files doesn’t tell the head unit which one to install. Follow the package instructions when selecting a build on the car.

Use **Package Hub → Collections** if you regularly transfer the same group. Save a collection, pick the versions you want, then review the batch before transferring it.

## If you get stuck

- **Hub is empty:** Add or enable a source in **Repositories**.
- **The package has no usable release:** Check the publisher’s Releases page for an uploaded package ZIP. If you maintain that listing, [check the asset mapping](../SPARK-MANIFEST.md#rules-inside-distribution).
- **The drive doesn’t appear:** Confirm your operating system sees the mounted USB exFAT drive. On Debian, use a single mount under `/media`, `/run/media`, or `/mnt` with ordinary user write permission. Try **Refresh drives** before changing or reformatting anything. SPARK does not mount drives or elevate privileges.
- **Need to report a problem?** [Export the relevant log](logs.md) and remove private details before posting it.
