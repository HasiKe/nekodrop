# Uninstall and restore Windows Wi-Fi

[简体中文](Uninstall-and-Restore-Wi-Fi) · English

There are three levels of giving the card back to Windows, from lightest to heaviest:

| What you want | How | Is nekodrop still there? |
|---|---|---|
| Use Windows' Wi-Fi for a while | Tray or Settings → **Networking mode** → **AirDrop off** (or **AirDrop only when sharing**) | Yes; switch back any time |
| Something's wrong; force the card back to Windows | Start menu → **nekodrop - restore Windows Wi-Fi** | Yes, but its service is turned off |
| Remove nekodrop completely | Windows Settings → Apps → nekodrop → Uninstall | No |

## AirDrop off (lightest)

Tray or Settings → **Networking mode** → **AirDrop off**. The card goes back to the vendor driver (an MT7925 already online through nekodrop keeps its Wi-Fi connection), Windows reconnects to Wi-Fi itself, and devices nearby can't see you. Switch back whenever you want AirDrop again.

## One-click restore: nekodrop - restore Windows Wi-Fi

Use it when: you've lost internet, the Wi-Fi icon won't come back, nekodrop is stuck or crashed, the radio won't start, or you simply want to return to "as if nekodrop weren't installed" right now.

**How to run it**: Start menu → **nekodrop - restore Windows Wi-Fi** (asks for administrator rights). Or double-click `restore.cmd` in `C:\Program Files\nekodrop`.

**What it does** (whatever state nekodrop left the card in):

1. Stops nekodrop and disables automatic startup of its service (so it won't immediately retake the card);
2. Rebinds the adapter to its original vendor driver (Intel / MediaTek / Realtek PCIe / CNVi cards, as well as WinUSB-driven Realtek USB dongles);
3. Removes nekodrop's proxy driver packages from the driver store;
4. Restores any saved Wi-Fi profiles Windows lost from nekodrop's backup;
5. Turns off the nekodrop virtual adapter and ensures Windows' WLAN service is running.

**Good to know**:

- It's a standalone script: **it works even if nekodrop's install folder is broken**, and works in Windows Safe Mode ([#72](https://github.com/zheznanohana/nekodrop/issues/72)).
- Starting with `v3.3+`, `NekoDropService` binds radio child processes to a Windows Job object — even if the service crashes unexpectedly, Windows terminates the radio cleanly so the card isn't left wedged ([#526](https://github.com/zheznanohana/nekodrop/pull/526)).
- It **doesn't uninstall nekodrop**. To use nekodrop again, rerun the installer (or set **NekoDropService / nekodrop AirDrop** back to **Automatic** and start it in Windows Services).
- Log: `C:\ProgramData\nekodrop\restore.log`.

**Still no Wi-Fi after restoring?** Restart the PC first. If it's still missing, the vendor's original driver package may no longer be on the PC; reinstall the Wi-Fi driver from your PC maker's website or Windows Update (for Intel cards, intel.com too). Then open an issue with `restore.log` and a [diagnostic report](Diagnostics-and-Feedback-en).

## Uninstalling

Use **Windows Settings → Apps → nekodrop → Uninstall**, or run `uninstall.ps1` in the install folder.

Uninstalling **first hands the card back to the vendor driver**, then removes the background service, driver package, local certificate trust, firewall rules, nekodrop virtual adapter, settings, and program files.

- **Files you received are not deleted**; they stay where they were saved (`Downloads\nekodrop` by default).
- A failing step doesn't stop the others; failures are logged to `%ProgramData%\nekodrop-uninstall.log`.
- After uninstalling, Windows' own Wi-Fi works normally.

## Common questions

**Do I have to retype my Wi-Fi password after restoring or uninstalling?** Usually not. Earlier issues where Windows rejected restored passwords are fixed ([#157](https://github.com/zheznanohana/nekodrop/issues/157)), and enterprise / campus (802.1X) credentials are preserved too ([#334](https://github.com/zheznanohana/nekodrop/issues/334)).

**Can restoring damage the card?** No. nekodrop only changes which driver the card uses; restoring switches it back.

**Do I need to uninstall `v3.2.x` before upgrading to `v3.3+`?** No. Run the new installer directly to keep your settings, accounts, history, and plugins — setup cleans up leftover WPF files automatically.
