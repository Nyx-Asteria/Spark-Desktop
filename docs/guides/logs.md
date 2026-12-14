# Logs Library

[All guides](../README.md)

A log is a text record of what happened during a test or drive. **Short** logs are for a quick first look; **Long** logs are for the details.

## Open or export logs

1. Connect the USB containing the export. Open **USB Library → Logs** and select the right drive.
2. Pick a category and a session. If a package exported both versions, switch between **Short** and **Long**. **Raw view** removes the coloring.
3. Use **Copy**, **Export file**, or **Export session ZIP** where available. You can also open recognized logs from **USB Library → Contents**. Choose a destination **off the source USB** when exporting.

![A synthetic CarPlay Ultra session showing colored Status, Warning, and Error lines](../assets/readme/logs.webp)

Categories only appear when SPARK finds matching files. If you don’t see yours, check **Unknown** or confirm the files made it onto the USB. Inspect logs before sharing them: remove VINs, serial numbers, phone and network identifiers, credentials, and personal paths.

## Write compatible logs

### 1. Name the folder and the session files

Put the short and long files for one session in the **same folder**, with the **same session number**. Use plain UTF-8 text. `.txt` and `.log` are fine; the standard session names can also be extensionless.

```text
USB root/
└── NCPU_logs/
    ├── NCPU_Session_1_Short.txt
    └── NCPU_Session_1_Long.txt
```

| Folder name SPARK recognizes | Where it appears |
| --- | --- |
| `NCPU_logs` or `CPUL_logs` | CarPlay Ultra |
| `NWP_logs` or `WCP_logs` | Wireless Projection |
| `STBT_logs` | Standalone Turn By Turn |
| `Comfort_logs` | Comfort |

Pick a descriptive `YourPackage_logs` folder for another package, but expect **Unknown**. The current app has built-in categories; a manifest can’t add a custom one. HMG-API’s own exports have separate built-in categories for Core, Daemon, Android Logcat, HMG-API Logcat, Diagnostics and Car Report.

### 2. Put the level first, then the message

```text
[Status] 09:41:02 Session started
[Warning] 09:41:08 Package artwork unavailable; using fallback
[Error] 09:41:11 [E_USB_READ] Could not read the export
```

| First token on the line | Use it for |
| --- | --- |
| `[Status]` | Normal events and outcomes. |
| `[Warning]` | A nonfatal problem or fallback. |
| `[Error]` | A failure worth investigating. |

Put timestamps and error codes **after** the level. A line starting with `09:41:11 [Error]` or `[INFO]` is displayed as plain text. Use one event per line and let SPARK add the color; don’t embed terminal color codes.

### 3. Keep files small and try a fixture

SPARK can view or export up to **16 MiB per log file**. Split larger logs across numbered sessions instead of letting a single file grow indefinitely. Try the [synthetic USB fixture](../../desktop/tests/fixtures/usb-logs) on a spare drive and open the CarPlay Ultra session to verify grouping and colors without copying real vehicle data.

Implementation: [category, session, and severity rules](../../desktop/ui/usb-library.js) and [file limits](../../desktop/src-tauri/src/media.rs).
