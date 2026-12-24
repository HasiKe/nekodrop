<p align="center">
  <img src="app/assets/nekodrop.png" width="128" alt="nekodrop">
</p>

<h1 align="center">nekodrop</h1>

<p align="center">
  <b>Native AirDrop on Windows using your built-in Wi-Fi card while staying online —<br>plus OPPO Share, Xiaomi Share, Google Quick Share, Huawei Share, LocalSend, and rule-based cross-ecosystem relay.</b><br>
  No USB dongle, no disabling Secure Boot, no Linux VM, and no Mac required.
</p>

<p align="center">
  <b>English</b> · <a href="docs/readme/README.zh-CN.md">简体中文</a> · <a href="docs/readme/README.zh-Hant.md">繁體中文</a> · <a href="docs/readme/README.ja.md">日本語</a> · <a href="docs/readme/README.ko.md">한국어</a> · <a href="docs/readme/README.fr.md">Français</a> · <a href="docs/readme/README.es.md">Español</a> · <a href="docs/readme/README.ru.md">Русский</a> · <a href="docs/readme/README.uk.md">Українська</a>
</p>

<p align="center">
  <a href="https://nekodrop.studiozhe.com/en/">Website</a> · <a href="../../releases/latest">Download</a> · <a href="docs/ARCHITECTURE.md">Architecture</a> · <a href="https://console.ironbee.ai/share/code-wiki/e2061877-794c-4ab0-85ae-35f0ce38e36e">Code Wiki</a> · <a href="docs/COMPATIBILITY.md">Card compatibility</a> · <a href="#adapt-your-wi-fi-card">Adapt your Wi-Fi card</a> · <a href="docs/SPONSOR.md">Hardware Subsidy</a> · <a href="docs/wiki/MCP-en.md">AI Assistant · MCP</a> · <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <img alt="platform" src="docs/badges/platform.svg">
  <img alt="speed" src="docs/badges/speed.svg">
  <img alt="card" src="docs/badges/card.svg">
  <br>
  <img alt="protocols" src="docs/badges/protocols.svg">
  <img alt="license" src="https://img.shields.io/badge/license-GPL--2.0-0d9488?style=flat&labelColor=18181b&logo=gnu&logoColor=white">
  <br>
  <a href="#community"><img alt="QQ Group 1137780084" src="https://img.shields.io/badge/QQ%20Group-1137780084-6366f1?style=flat&labelColor=18181b&logo=qq&logoColor=white"></a>
  <a href="https://olud.ai/project/zheznanohana-nekodrop.html" target="_blank" rel="noopener noreferrer"><img alt="olud.ai" src="https://olud.ai/badge.php?tool=zheznanohana-nekodrop" height="20"></a>
  <a href="#sponsor"><img alt="Sponsor" src="https://img.shields.io/badge/Sponsor-Buy%20Me%20a%20Coffee%20%7C%20Afdian-6366f1?style=flat&labelColor=18181b&logo=githubsponsors&logoColor=white"></a>
  <a href="https://ironbee.ai/?utm_source=github&amp;utm_medium=badge&amp;utm_campaign=opensource&amp;utm_content=zheznanohana/nekodrop" target="_blank" rel="noopener noreferrer"><img alt="Sponsored by IronBee" src="https://console.ironbee.ai/badges/sponsored-by-ironbee.svg" height="20"></a>
</p>

<p align="center">
  <a href="https://trendshift.io/repositories/374013?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-374013" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://trendshift.io/api/badge/trendshift/repositories/374013/weekly?language=C%23&amp;theme=dark"/>
      <img src="https://trendshift.io/api/badge/trendshift/repositories/374013/weekly?language=C%23" alt="zheznanohana%2Fnekodrop | Trendshift Weekly" width="250" height="55"/>
    </picture>
  </a>
  <a href="https://trendshift.io/repositories/374013?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-374013" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://trendshift.io/api/badge/trendshift/repositories/374013/daily?language=C%23&amp;theme=dark"/>
      <img src="https://trendshift.io/api/badge/trendshift/repositories/374013/daily?language=C%23" alt="zheznanohana%2Fnekodrop | Trendshift" width="250" height="55"/>
    </picture>
  </a>
  <a href="https://upstar.dev/r/zheznanohana/nekodrop" target="_blank" rel="noopener noreferrer">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://upstar.dev/badge/zheznanohana/nekodrop/day/windows-dark.svg"/>
      <img alt="Upstar: #1 Riser Of The Day in Windows, November 30, 2026" src="https://upstar.dev/badge/zheznanohana/nekodrop/day/windows.svg" width="250" height="55"/>
    </picture>
  </a>
</p>

> [!CAUTION]
> **Malware / Trojan Warning**: The **ONLY** official download sources for NekoDrop are this repository's [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases) and the official website **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/en/)** — there are **NO other official websites or third-party mirrors**. **`neko-drop.com` is a malicious fake site distributing malware/trojans** (its 67 MB `NekoDrop.v0.1.1.zip` is a tampered payload that tricks users into bypassing SmartScreen and granting Administrator privileges) — **DO NOT download or run anything from it!**
>
> **Beware of Malicious Commands in Issues**: Attackers have been repeatedly posting poisoned commands/scripts in the Issues section disguised as troubleshooting fixes. Although we run an automated GitHub Action to delete them, please stay alert — **never copy or run untrusted commands or download links posted by random accounts in Issues**!

<p align="center">
  <img src="docs/demo.gif" width="760" alt="Real hardware demo: iPhone and Windows 11 exchanging native AirDrop over the built-in Intel AX201 while Wi-Fi stays online">
  <br>
  <sub>Real hardware: stock iPhone (no app installed) ↔ Windows 11 with a built-in Intel AX201, Wi-Fi online throughout.</sub>
</p>

## v3.6.5 Stable · What changed since 3.6.0

Install with Windows-managed Wi-Fi, group devices across protocols, and track a bug from a native feedback window. AirDrop includes 137 engine and radio improvements.

<details>
<summary><strong>Full upgrade notes</strong> · Relay copies, setup, adapters, sharing, diagnostics and the 137-item list</summary>

**Upgrading from v3.6.0** brings together v3.6.1, v3.6.2, v3.6.3-alpha, v3.6.3, v3.6.4 and this release.

**Local copies after relay:** With “Also keep a local copy on this PC when relaying” off, NekoDrop now removes the local copies once the entire batch is confirmed delivered. Enable the option to keep them. Partial, unconfirmed, failed and cancelled deliveries retain the files, as do converted photos. Thanks @charleszhang309 (#651).

#### Feedback and diagnostics

- In **About & Updates**, select **Report a bug** above Diagnostics. The native NekoDrop window accepts a 10–200 character description, up to four optional screenshots and an optional contact email. Review the required redacted logs or retry capture. Select **Submit report** to upload.
- Save the private receipt link to [track progress](https://nekodrop.studiozhe.com/feedback/) and read replies. GitHub-allowlisted maintainers can filter, reply and export Excel workbooks, or use the read-only local CLI/MCP. Reports remain available for 90 days and screenshots for 30.
- Diagnostics summarize the last hour of service and protocol events, transfer stages, timing, bytes, system and driver information. They flag gaps and truncation, separate Intel counters from errors, and show USB Bluetooth controller startup status and problem codes (#629, #662).
- MCP and the offline adapter lab identify local hardware, look up PCI/USB IDs and generate verification and handoff checklists. AirDrop diagnostics distinguish local events from peer confirmation. The website, README and Wiki list support tiers and hardware results.

#### Setup, desktop and linked devices

- Install on PCs without a supported AirDrop adapter. Setup leaves networking with Windows and skips AirDrop drivers. New installations include LocalSend, Quick Share, Huawei Share, Xiaomi Share and MTA v1/v2 to enable in Settings. Upgrades keep module choices.
- Right-click a nearby device to group its endpoints on a single card and choose one route per send. Plugins can report presence and identity scope. Results distinguish offline routes, pending confirmation and partial delivery (#652, #660).
- Thai UI and word wrapping, full-height scrolling on short windows, fixes for opening files from history and importing non-ASCII vCards, tray recovery after Explorer restarts, and driver trust and service path updates during upgrades (#626, #666, #687).
- Apple ID Plus can bind the AirDrop key and sign-in credentials to this PC’s TPM and Windows user. Sign in again after switching computers or resetting the TPM. Incomplete identities show recovery steps. Thanks @luna-kaze (#645).

#### AirDrop and Wi-Fi

- 137 engine and radio improvements. Bluetooth wake-up and mDNS run together; when discovery is empty, NekoDrop asks a recent inbound peer for its service. Reconnects check the recipient, and missing final receipts show as unconfirmed (#694).
- Overlap file reads, compression and sending. Batch reception reserves disk space, limits read-ahead on slow drives and allows cancellation while waiting for an accepted upload. Scans and transmission bursts adapt to leave airtime for interactive traffic.
- Keep the PC visible on idle iPhones. Address rotation waits for at least three shared channel slots and 14 seconds without a reply. Thanks @semicolonmystery (#639, #537).
- **Intel:** Fix BE200/BE201 restart loops and Wi-Fi drops in Concurrent mode, keeping the AWDL address stable. BE201 c107 adds aggregated receive, improved wake-up and faster response to interactive traffic across channels. Fix AX210 WPA3 management frame protection. Add on-demand AC 9560 support (8086:A370). Thanks @sedirk (#617, #656, #661, #695, #667, #659, #653).
- **Qualcomm:** Experimental on-demand AirDrop for WCN7850 / FastConnect 7800 (17CB:1107, SUBSYS_E0F7105B). Selection, takeover and hand-back follow the chosen adapter instance (#670).
- **MediaTek:** Auto-start MT792x / MT7902 on regional 5 GHz social channels while respecting pinned channels. Improve MT7925 scans, Wi-Fi reconnect timing and driver hand-back. MT7921 (14C3:7961) sends to an iPhone 13 measured 30–41 MB/s, up from 16–18 MB/s. Thanks @semicolonmystery (#643, #691, #668, #620).
- **Realtek and Wi-Fi:** Fix an RTL8852BE startup crash during single-page memory fallback. Improve GCMP/CCMP negotiation on personal networks, handling of malformed RSN elements and driver startup checks after hand-back (#696).

#### LAN, Android sharing and files

- LocalSend receives folders with over 10,000 files in full. LAN transfers prefer the selected adapter when VPN routes overlap (#657, #616).
- Xiaomi Share adds Everyone mode, smoother same-account reconnection and consecutive transfers. MTA retries Bluetooth service discovery after wake-up. MTA v1 identifies failures in Bluetooth, Wi-Fi Direct and negotiation. CatShare can exchange text and links directly alongside file-based sharing with Xiaomi and OPPO. Thanks @HumanMus1c (#692, #633, #642).
- Live Photo images and videos stay together with matching names. HEIC/HEIF conversion retains the original path in history and copies only the JPEG. URL-only .txt attachments remain files, and .webloc files yield the correct URL. Thanks @charleszhang309 (#648, #649, #650).

[All commits from v3.6.0 to v3.6.5](https://github.com/zheznanohana/nekodrop/compare/v3.6.0...v3.6.5)

<details>
<summary><strong>Show all 137 items</strong> · 104 engine improvements · 18 shared radio changes · 15 scheduling and adaptation algorithms</summary>


#### Discovery and wake-up (1–16)

1. Start BLE wake-up and mDNS discovery together.
2. Keep the device list live if Bluetooth starts slowly or fails.
3. Coalesce repeated wake requests.
4. Stop repeating wake requests once a named peer responds.
5. Space out further wake attempts when no one responds.
6. Pause BLE advertising during sustained transfers, not while waiting for consent.
7. Check Bluetooth less often in standby and paused modes.
8. Recover Bluetooth independently of discovery.
9. Pace mDNS queries using replies and transfer load.
10. Rotate unicast-response, multicast-response and ephemeral-port queries.
11. Expire each DNS record on its own schedule.
12. Deduplicate replies and ignore late goodbyes for old addresses.
13. Query only missing records and cap query packet size.
14. Cache TXT capability hints without treating them as identity.
15. Refresh affected discovery records when the adapter changes address.
16. Discard stale results from earlier searches or addresses.

#### Recipient selection, sending and receipts (17–36)

17. Track queueing, preflight, connection, consent, upload and receipt separately.
18. Reduce probes during consent and pause new ones during transfers.
19. Prioritize the selected recipient.
20. Limit concurrent background TLS probes.
21. Distinguish visible, reachable and identity-verified peers.
22. Give TCP, TLS and HTTP separate time limits.
23. Adapt deadlines to recent response times and jitter.
24. Separate connection failures, refusals, timeouts and other response errors.
25. Reuse the connection for consent and upload unless the peer requests closure.
26. Handle a bounded number of interim responses before the final status.
27. Reuse consent for identical requests on the same connection only.
28. Try alternate addresses only for the same certificate.
29. Retry only eligible failures, never automatically resend accepted files.
30. Clear retry delays after address changes or a new wake-up.
31. Recheck the selected certificate on every connection to avoid namesakes.
32. Report an unconfirmed result if the final receipt is missing.
33. Report a single final outcome per send.
34. Allow cancellation during queueing, preflight, connection, replies and retries.
35. Reuse capabilities and recent measurements on the same verified route.
36. Serialize sends per recipient without blocking unrelated devices.

#### File reads and the send pipeline (37–55)

37. Overlap archive preparation and network writes with two buffers.
38. Read ahead while the previous block is in transit.
39. Request sequential reads on Windows and recheck file size after opening.
40. Check file metadata in batches and index duplicate names.
41. Pre-open at most one extra file.
42. Run file preflight outside the command loop.
43. Send the first ready block without waiting for a full batch.
44. Reduce read size after slow writes and restore it after sustained recovery.
45. Vary ZIP write sizes while keeping DVZip blocks intact.
46. Size TCP send buffers by file size and memory pressure within user limits.
47. Recycle buffers only after each write completes.
48. Read uncompressed blocks directly into outgoing frames.
49. Write HTTP chunk lengths into reserved space.
50. Send headers and small request bodies together.
51. Bound queued data so slow network writes pause file reads.
52. Watch for an early peer response during upload.
53. Track file progress, encoded bytes and final confirmation separately.
54. Adapt receipt deadlines to the route and allow extra time for large files.
55. Close the pipeline on cancellation and stop reading at block boundaries.

#### Compression and archives (56–70)

56. Choose read and write settings by file size and archive format.
57. Measure bytes before and after trial compression.
58. Compare compression time with local network write time.
59. Use 64 KiB blocks for small payloads and 128 KiB for bulk DVZip.
60. Keep up to two buffers in flight in archive order.
61. Skip further trials after four consecutive blocks fail to shrink.
62. Retry compression when the content changes or the skip interval ends.
63. Reuse the compressor while keeping blocks independently decodable.
64. Avoid rapid switching: check the ratio after 11 trials, compare costs after 21 blocks and reset at 501.
65. Copy just two bytes to identify the format.
66. Read ZIP hints from explicit receiver fields, not discovery flags.
67. Choose ZIP or CPIO using receiver capabilities and file sizes.
68. Switch the batch to ZIP if any file is at least 8 GiB.
69. Reuse the file list, preview and transfer ID within a task.
70. Check archive completeness independently of the HTTP end marker.

#### Receiving and storage (71–87)

71. Overlap network reads with ordered decoding and disk writes.
72. Pause read-ahead when storage falls behind.
73. Size write buffers per file and cap them for unknown lengths.
74. Reserve space and a receive slot before confirming acceptance.
75. Account for concurrent reservations in the same directory and recheck at upload.
76. Limit connections and active uploads separately.
77. Adjust minimum throughput requirements for concurrent transfers.
78. Exclude disk waits from network stall detection.
79. Start the short wait for the HTTP end marker only once decoding catches up.
80. Acknowledge saved files before UI updates and keep them if the reply fails.
81. Process incoming metadata in batches and check total size for overflow.
82. Reuse collision indexes and create files exclusively to avoid overwrites.
83. Index Live Photo pairs and skip ambiguous matches.
84. Validate AppleDouble metadata bounds and match archive paths precisely.
85. Prepare and clean up incoming previews in the background.
86. On an interrupted receive, clean up only this transfer’s partial files.
87. Allow cancellation after acceptance but before upload starts.

#### Responsiveness, resources and recovery (88–104)

88. Deliver UI events in ordered batches.
89. Keep Bluetooth startup and event output off the main loop.
90. Bound the event queue and drop only intermediate progress under load.
91. Adjust progress update frequency to transfer size.
92. Write logs asynchronously and sample low-priority messages under load.
93. Keep slow operations outside settings locks.
94. Listen for Windows address changes with polling as a fallback.
95. Rebind on address changes without dropping the receiver after one missed poll.
96. Cancel probes on shutdown and reclaim stalled management tasks.
97. Cap pending commands and queued sends separately.
98. Release excess buffer capacity when idle.
99. Use one identity and contacts snapshot per request.
100. Refresh identity for each new request without carrying consent forward.
101. Share an application buffer budget across sends and receives.
102. Refresh discovery state and probe timing after resume.
103. Keep active sends running when the search view closes.
104. Poll less while paused and wake on new commands.

#### Shared radio and Wi-Fi coexistence (105–122)

105. Limit outstanding frames to the time left in the transmit window.
106. Stop queueing earlier under pressure so pending frames can drain.
107. Compare 16 timing offsets and leave ambiguous results alone.
108. Estimate peer sleep from power-saving signals and recent traffic.
109. Keep transmit windows and acknowledgements separate per peer.
110. Step down quickly after failures and step up as the link stabilizes.
111. Require more successes after a rate drop before stepping back up.
112. Keep the first retry quick and space later retries by failure count.
113. Reduce aggregation during stalls and recovery.
114. Use a monotonic clock for block acknowledgement session expiry.
115. Suppress retries of acknowledged payloads across sequence wraparound.
116. Wait less for missing frames as the reorder window fills.
117. Balance direct transfers with regular Wi-Fi while preserving acknowledgement warm-up.
118. Shorten regular Wi-Fi waits during interactive traffic.
119. Defer scans during recent traffic, with a maximum delay.
120. Avoid redundant shared-memory wake-ups without missing waiting readers.
121. Flush small packets promptly and batch bulk traffic.
122. Record bytes, slow writes, upload duration and receipt time locally.

#### Scheduling and adaptation algorithms (123–137)

123. Choose read sizes, buffers and timeouts per verified route.
124. Reserve a timing margin before applying hardware transmit limits.
125. Balance read-ahead against write time and buffer availability.
126. Assess link quality from latency, jitter, throughput and stalls.
127. Distinguish address changes, refusals, disconnects and lost receipts during recovery.
128. Size batches using time remaining, stalls and rate recovery state.
129. Weigh byte savings against compression and write time per byte.
130. Estimate peer activity from recent announcements, failures and refusals.
131. Balance per-peer and global queues and prioritize long-waiting peers.
132. Budget background probes by consent state, transfer load and memory pressure.
133. Smooth latency and jitter to estimate connection and receipt deadlines separately.
134. Rank addresses by freshness and failure history only after matching certificates.
135. Budget buffers using throughput, latency, file size and user limits.
136. Ignore tiny throughput samples and avoid downgrading on one slow transfer.
137. Scale back after two poor results, recover after three good ones and expire idle history after 120 seconds.

</details>

[![如何反馈 Bug · NekoDrop v3.6.5](docs/screenshots/feedback-guide-zh.png)](docs/screenshots/feedback-window-zh.png)

</details>

## Linked devices

Right-click a nearby device and choose **Linked devices** to combine multiple ways of reaching the same device on one card. Each send uses one explicitly selected endpoint per card. See [usage](docs/USAGE.md#linked-devices) · [中文说明](docs/USAGE.zh-CN.md#关联设备) · [manual checks](docs/LINKED-DEVICES.md).

## One App, Six Sharing Protocols

| Ecosystem / Protocol | Peer Devices | Zero-App on Peer? | Notes |
|---|---|---|---|
| **Apple AirDrop** (native AWDL) | iPhone · iPad · Mac | ✅ Native | Appears directly in Apple's AirDrop sheet; up to **74.6 MB/s**; supports **Contacts Only** (Apple ID sign-in or Mac cert import) and iOS / iPadOS 26.x |
| **OPPO Share** (experimental) | OPPO · OnePlus · realme | ✅ Native | BLE radar discovery & fast bidirectional LAN transfers on the same Wi-Fi, plus a privacy-redacted BLE diagnostic scanner (opt-in) |
| **Xiaomi Share** (HyperOS / MIUI, experimental) | Xiaomi · Redmi (HyperOS / MIUI) | ✅ Built in | Sign in to your Xiaomi account once by QR, or choose **Everyone (no sign-in)** in the Xiaomi Share mode setting; afterwards PC ↔ phone transfers run natively over LAN via Lyra / mDNS with no per-transfer QR, ADB, or Xiaomi PC Manager. Verified both ways on Xiaomi 12S Ultra & 17 Pro Max; QR receive remains as a fallback for older devices |
| **Google Quick Share** (experimental) | Pixel · Samsung · other Android phones with built-in Quick Share | ✅ Native | Bidirectional on the same LAN; verify the code on both devices before accepting. Set the phone's visibility to Everyone; no Wi-Fi Direct or contacts mode yet (opt-in; report your phone in [#128](../../issues/128)) |
| **Huawei Share** (experimental) | Huawei · HarmonyOS phones and tablets | ✅ Native | Bidirectional on the same LAN; set the phone to Everyone for the first transfer. Built on [anDrop](https://github.com/TakeruF/androp)'s Huawei Share implementation (GPL-3.0); not yet tested with a Huawei device on Windows (opt-in) |
| **LocalSend** (v2, experimental) | Android · iOS · macOS · Windows · Linux | LocalSend app on peer | Universal LAN fallback with mutual TLS client certificates, sharing the same radar and send UI as AirDrop (opt-in) |
| **Rule-Based Cross-Ecosystem Relay** (with flow diagram) | Any pair of AirDrop ⇄ OPPO Share ⇄ LocalSend | — | Turn your Windows PC into a local zero-config bridge: define one-way or two-way per-device rules; only matching sources are auto-accepted and relayed (Quick Share and Huawei Share are not part of relay rules yet) |

> [!WARNING]
> **Apple C-series modems:** Many users have reported that NekoDrop can be unreliable with some devices equipped with Apple C-series modems. The cause is unknown, and it is unclear whether the modem itself is involved.

## Brand-New Rust + GPUI Native Frontend (v3.4.0 Stable)

Starting with `v3.3.0`, nekodrop **drops the legacy C# WPF client and .NET runtime** in favor of a ground-up desktop frontend written in **Rust + GPUI**:

- **Pure GPU-accelerated native UI — zero .NET, zero WebView2:** No embedded browser shell or .NET runtime overhead. The desktop client, core protocol stack, and Windows system service are now end-to-end Rust, starting faster and staying lightweight in memory.
- **75% smaller installer (~78 MB → 19 MB):** Core protocol engines and the background service are unified into a single `nekodrop-engine.exe` binary. Wi-Fi firmware is no longer bundled for every vendor — setup fetches only the exact firmware your card needs on first install and verifies its SHA-256.
- **Native Windows Fluent polish & unified sidebar UX:** First-class **Mica / Mica Alt / Acrylic** backdrops (respecting system transparency and High Contrast), instant System / Dark / Light switching, live card corner-radius adjustment, and custom theme packs. Home and Settings live in one expandable panel that slides cleanly away from the taskbar with non-linear animations, alongside Radar / List / Grid and a "Finder-like" AirDrop view.
- **Rich Windows notifications:** Incoming photos render inline previews, videos extract thumbnails, and Bilibili (`b23.tv`) / YouTube links fetch titles and cover art — accept, decline, open, or copy straight from the notification.

> **v3.5.4** is the current stable release. Install over your existing version to keep settings, accounts, history and plugins. The previous WPF client is still available at [v3.2.0](https://github.com/zheznanohana/nekodrop/releases/tag/v3.2.0).

## AI assistant · MCP ([v3.5.0 Stable](https://github.com/zheznanohana/nekodrop/releases/tag/v3.5.0))

New installations enable read-only MCP by default. Open the lightning bolt and copy the setup prompt into your client. Ask why a phone cannot see your PC, review the offline Wiki and transfer stages, or compare temporary radio options. Try a two-PC round trip or a phone-assisted test. Connect GitHub tools to prepare an issue or a fix PR.

Tune buffers in KiB, save and restore `.nekotune` profiles, or install [adapter experiments](docs/wiki/Experiments.md) from the store or a local file.

[![nekodrop AI Assistant · MCP Architecture: 22 local atomic tools turning static troubleshooting docs into a closed-loop observe, experiment, and rollback workflow](docs/wiki/mcp-architecture.svg)](docs/wiki/MCP-en.md)

[Client setup, permissions and testing →](docs/wiki/MCP-en.md)

## Highlights

- **Up to 74.6 MB/s direct transfers:** The v3 native Rust AirDrop engine moved an 846 MB file at **74.6 MB/s** (~30% faster than the old engine). Verified community speeds include **53 MB/s** both ways on Intel AX201 (0 drops), **~48 MB/s** on MediaTek MT7922, and **25.8 MB/s** cross-channel Concurrent RX / **~32 MB/s** A-MPDU TX on Intel BE200 Wi-Fi 7 ([benchmarks](#speed)).
- **Stay online + pure user-mode, zero kernel drivers:** Intel and MediaTek (MT7902 / MT7925 / MT7922 / MT7920) support **Concurrent mode** (Wi-Fi + AirDrop on a single card while keeping your original MAC address for DHCP/MAC filters). Built on a UMDF register proxy and 5 user-mode C/C++ radio backends — **no disabling Secure Boot, no Test Signing mode**, and one-click rollback to stock Windows Wi-Fi.
- **Feels built into Windows:** Windows 11 first-level Explorer right-click (**Send with nekodrop**), screen-edge drag-and-drop floating window (files, URLs, or browser images to one or multiple devices), `Ctrl+V` clipboard paste for files / screenshots / text, default send devices, Windows Share sheet integration, and optional automatic sorting of received files by type.
- **Modular plugin store + AppContainer sandbox:** Every protocol beyond AirDrop is an opt-in module. Supports the [official plugin store](https://github.com/zheznanohana/nekodrop-store) (ECDSA P-256 signed index) and `ui-bar` / `ui-menu` frontend extensions; third-party modules run isolated inside a Windows **AppContainer sandbox**. Built-in **10-language UI** with instant switching.
- **Power features & hands-off maintenance:** Optional Intel **Wi-Fi 6 (HE)** station mode and **Data-plane acceleration** (156–200 Mbps multi-connection Wi-Fi download), dual Stable / Preview auto-updater (with GitHub mirror fallback and SHA-256 checks), automatic service watchdog, and all experimental features strictly opt-in.

## Current architecture

`v3.3+` consolidates the entire stack into **Rust + GPUI client → unified Rust engine & service → C / C++ user-mode radios**:

| Layer | Component | Role |
|---|---|---|
| **Desktop frontend** | `nekodrop.exe` (Rust + GPUI) | GPU-rendered UI, Fluent materials, Radar / List / Grid / Finder views, tray & rich toasts |
| **Unified engine & service** | `nekodrop-engine.exe` (Rust) | Single native binary launching AirDrop, OPPO / Xiaomi Share, Quick Share, LocalSend & `NekoDropService` on demand |
| **Isolated processes** | `nekodrop-huaweishare.exe` · `nekodrop-plugin-host.exe` | Separate Huawei Share binary (GPL-3.0); third-party plugins isolated in a Windows AppContainer sandbox |
| **User-mode radio layer** | 5 C / C++ backends + UMDF proxy / WinUSB | Intel / MediaTek / Realtek (including Wi-Fi 7 & USB adapters); per-card firmware fetched on first install |

<sub>Note: The legacy C# WPF client in `app/` is kept only for `v3.2.x` and earlier releases and no longer ships in new installers.</sub>

[![nekodrop current architecture: a Rust and GPUI client, a unified Rust protocol engine, a Rust system service, and five C / C++ user-mode radio backends](docs/architecture.svg)](docs/ARCHITECTURE.md)

[Architecture overview](docs/ARCHITECTURE.md) · [How it works](docs/HOW-IT-WORKS.md)

## Speed

**v3 native Rust AirDrop engine** (`v3.0.0+`): the same 846 MB file to the same iPhone went from 57.3 MB/s on the old engine to **74.6 MB/s** (~30% faster; another run: 68.8 MB/s).

| Card / Scenario | Measured Speed | Notes |
|---|---|---|
| **Intel AX201** (HE80 + MTU 1500) | TX **53.00 MB/s** · RX **53.28 MB/s** | 846 MB in ~16 s, 99.85% Block Ack, 0 drops |
| **Intel AX211** (post A-MPDU fix) | TX **20–58 MB/s** | Community tests (up from 0.3–4 MB/s, [#133](../../pull/133)) |
| **MediaTek MT7922 / RZ616** | **~48 MB/s** | INFRA_AP HE80 + 256-token TX_FREE + A-MSDU ([#387](../../pull/387)) |
| **Realtek RTL8852BE** (on demand) | **32–40 MB/s** both ways | Single-PC verified ([#350](../../pull/350)) |
| **Intel BE200** (Wi-Fi 7) | TX **~32 MB/s** · Cross-ch Concurrent RX **25.8 MB/s** | Wi-Fi stays online throughout ([#439](../../pull/439), [#528](../../pull/528)) |
| **Realtek RTL8922AE** (Wi-Fi 7, on demand) | **22–33 MB/s** | With Block Ack ([#256](../../pull/256)) |
| **Intel BE211** (Wi-Fi 7, Panther Lake) | TX peak **24.6 MB/s** · RX **23.8 MB/s** | 18+ MB/s sustained TX ([#477](../../pull/477)) |
| **Realtek RTL8852CE** / **MT7902** | **~24.5 MB/s** / **~15 MB/s** | RTL8852CE on demand; MT7902 bidirectional A-MPDU RX |
| **Intel Concurrent Wi-Fi download** | **156–200 Mbps** | With Data-plane acceleration (64-slot RX BA + dual async TAP) |

How we measure: [docs/TESTING.md](docs/TESTING.md).

## Supported Wi-Fi Cards

Uses your laptop or desktop's built-in PCIe / CNVi Wi-Fi card — no external USB adapter needed. Cards are ranked into five support tiers based on real-hardware verification and measured throughput:

| Tier | Criteria |
|---|---|
| <img src="docs/badges/tier-diamond.png" alt="Diamond" height="24"> | Concurrent Wi-Fi + stable two-way AirDrop with measured throughput **≥ 20 MB/s in both directions** (with benchmark records) |
| <img src="docs/badges/tier-platinum.png" alt="Platinum" height="24"> | Concurrent Wi-Fi + stable two-way AirDrop and clean Wi-Fi hand-back to Windows |
| <img src="docs/badges/tier-gold.png" alt="Gold" height="24"> | Stable two-way AirDrop in On-demand mode and clean Wi-Fi hand-back to Windows |
| <img src="docs/badges/tier-silver.png" alt="Silver" height="24"> | Two-way AirDrop verified on real hardware, but with notable known caveats or single-machine initial testing only |
| <img src="docs/badges/tier-bronze.png" alt="Bronze" height="24"> | Built-in driver compiles, or firmware / DMA bring-up verified, but end-to-end AirDrop with Apple devices is not yet tested |
| <img src="docs/badges/tier-unsupported.png" alt="Unsupported" height="24"> | No upstream firmware or open user-mode driver path |

<!-- cards:begin -->
| Vendor | Backend | Cards | Modes | Tier |
|---|---|---|---|---|
| **Intel** | `iwxradio` | AX201 · Qu/QuZ<br><sub>8086:02F0 8086:06F0 8086:34F0 8086:3DF0 8086:4DF0 8086:43F0 8086:A0F0</sub> | Concurrent / On demand | <img src="docs/badges/tier-diamond.png" alt="Diamond" height="24"><br><sub>Common CNVi, not SoF/HR2.</sub> |
| **Intel** | `iwxradio` | AX200<br><sub>8086:2723</sub> | Concurrent / On demand | <img src="docs/badges/tier-diamond.png" alt="Diamond" height="24"><br><sub>Both concurrent race averages exceed 20 MB/s. TX / RX: 37.82 / 38.99 MB/s [#1](https://github.com/zheznanohana/nekodrop/issues/1) [#4](https://github.com/zheznanohana/nekodrop/issues/4)</sub> |
| **Intel** | `iwxradio` | AX210<br><sub>8086:2725</sub> | Concurrent / On demand | <img src="docs/badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>The leaderboard groups AX210, AX211 and AX411. [#14](https://github.com/zheznanohana/nekodrop/issues/14) [#18](https://github.com/zheznanohana/nekodrop/issues/18)</sub> |
| **Intel** | `iwxradio` | AX211 · So<br><sub>8086:7AF0 8086:7A70 8086:51F0 8086:51F1 8086:54F0 8086:7F70</sub> | Concurrent / On demand | <img src="docs/badges/tier-diamond.png" alt="Diamond" height="24"><br><sub>Standard GF radio. Check subsystem and RF. [#9](https://github.com/zheznanohana/nekodrop/issues/9) [#133](https://github.com/zheznanohana/nekodrop/issues/133)</sub> |
| **Intel** | `iwxradio` | AX411 / Killer AX1690 · So<br><sub>8086:7AF0 8086:7A70 8086:51F0 8086:51F1 8086:54F0 8086:7F70</sub> | Concurrent / On demand | <img src="docs/badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>GF4 radio. Family scores are not model scores. [#7](https://github.com/zheznanohana/nekodrop/issues/7)</sub> |
| **Intel** | `iwxradio` | AX203 / AX211 · Arrow Lake<br><sub>8086:7740</sub> | Concurrent / On demand | <img src="docs/badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>HR / GF; see BE201 for FM boards. [#30](https://github.com/zheznanohana/nekodrop/issues/30)</sub> |
| **Intel** | `iwxradio` | AC 9560 / 9462 · Qu/QuZ<br><sub>8086:02F0 8086:06F0 8086:34F0 8086:3DF0 8086:4DF0 8086:43F0 8086:A0F0</sub> | Concurrent / On demand | <img src="docs/badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>Supported CNVi platforms only, excluding A370 and 9DF0.</sub> |
| **Intel** | `iwxradio` | AX201 · SoF/HR2<br><sub>8086:7AF0 8086:7A70 · 00748086</sub> | Concurrent / On demand | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>00748086 only. Width limits on 44 / 149; no race RX. TX / RX: 54.86 / — MB/s</sub> |
| **Intel** | `iwxradio` | AX211 · Ma<br><sub>8086:7E40</sub> | Concurrent / On demand | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>Retest cross-channel speeds. #551 and #552 pending. [#246](https://github.com/zheznanohana/nekodrop/issues/246) [#549](https://github.com/zheznanohana/nekodrop/issues/549) [#551](https://github.com/zheznanohana/nekodrop/issues/551) [#552](https://github.com/zheznanohana/nekodrop/issues/552)</sub> |
| **Intel** | `iwxradio` | AX211 · Bz / GF<br><sub>8086:A840 · 00908086 00948086 00988086 009C8086</sub> | Concurrent / On demand | <img src="docs/badges/tier-bronze.png" alt="Bronze" height="24"><br><sub>Built in. Needs two-way evidence for this variant. [#383](https://github.com/zheznanohana/nekodrop/issues/383)</sub> |
| **Intel** | `iwxradio` | AX211 · Panther Lake GF<br><sub>8086:E440 · 00948086</sub> | Concurrent / On demand | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>GF subsystem; two-way test on one PC. [#428](https://github.com/zheznanohana/nekodrop/issues/428)</sub> |
| **Intel** | `iwxradio` | BE200<br><sub>8086:272B</sub> | Concurrent / On demand 🧪 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>Experimental concurrent mode; retest cross-channel startup and recovery. [#438](https://github.com/zheznanohana/nekodrop/issues/438) [#439](https://github.com/zheznanohana/nekodrop/issues/439) [#528](https://github.com/zheznanohana/nekodrop/issues/528) [#617](https://github.com/zheznanohana/nekodrop/issues/617)</sub> |
| **Intel** | `iwxradio` | BE201 · FM<br><sub>8086:A840 8086:7740</sub> | Concurrent / On demand 🧪 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>Exclude AX211 on A840. On 7740: 00E0 / 00E4 / 00E8 / 00EC (8086) only. [#540](https://github.com/zheznanohana/nekodrop/issues/540) [#656](https://github.com/zheznanohana/nekodrop/issues/656)</sub> |
| **Intel** | `iwxradio` | BE211 · Panther Lake WH<br><sub>8086:E440</sub> | Concurrent / On demand 🧪 | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>Excludes 00948086. Retest long concurrent sessions. TX / RX: 14.85 / 6.02 MB/s [#477](https://github.com/zheznanohana/nekodrop/issues/477) [#558](https://github.com/zheznanohana/nekodrop/issues/558) [#572](https://github.com/zheznanohana/nekodrop/issues/572)</sub> |
| **MediaTek** | `mtkradio` | MT7922 / AMD RZ616<br><sub>14C3:7922 14C3:0616 0B48:7922</sub> | Concurrent / On demand (5 GHz) | <img src="docs/badges/tier-diamond.png" alt="Diamond" height="24"><br><sub>Some systems report hand-back issues. Keep the OEM driver available. [#387](https://github.com/zheznanohana/nekodrop/issues/387) [#529](https://github.com/zheznanohana/nekodrop/issues/529) [#620](https://github.com/zheznanohana/nekodrop/issues/620)</sub> |
| **MediaTek** | `mtradio` | MT7925 / AMD RZ717<br><sub>14C3:7925 14C3:0717</sub> | Concurrent / On demand (5 GHz) | <img src="docs/badges/tier-diamond.png" alt="Diamond" height="24"><br><sub>MT7925 race values; tier based on prior tests, #547 pending. TX / RX: 40.25 / 14.85 MB/s [#547](https://github.com/zheznanohana/nekodrop/issues/547)</sub> |
| **MediaTek** | `mtradio` | MT7902<br><sub>14C3:7902</sub> | Concurrent / On demand (5 GHz) | <img src="docs/badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>Concurrent mode requires 5 GHz. [#34](https://github.com/zheznanohana/nekodrop/issues/34) [#47](https://github.com/zheznanohana/nekodrop/issues/47)</sub> |
| **MediaTek** | `mtkradio` | MT7920<br><sub>14C3:7920</sub> | Concurrent / On demand (5 GHz) | <img src="docs/badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>Two Acer Nitro two-way tests; 5 GHz concurrency and driver hand-back verified. [#490](https://github.com/zheznanohana/nekodrop/issues/490) [#505](https://github.com/zheznanohana/nekodrop/issues/505)</sub> |
| **MediaTek** | `mtkradio` | MT7921 / AMD RZ608<br><sub>14C3:7961 14C3:0608</sub> | On demand | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>7961: 41 TX / 49 RX MB/s in #643. Concurrent #644 not merged. [#623](https://github.com/zheznanohana/nekodrop/issues/623) [#643](https://github.com/zheznanohana/nekodrop/issues/643) [#644](https://github.com/zheznanohana/nekodrop/issues/644)</sub> |
| **MediaTek** | `mtradio` | MT7927 / AMD RZ738<br><sub>14C3:7927 14C3:6639 14C3:0738</sub> | On demand | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>Experimental, one two-way setup.</sub> |
| **Realtek** | `devourer` | RTL8852CE<br><sub>10EC:C852</sub> | On demand | <img src="docs/badges/tier-gold.png" alt="Gold" height="24"><br><sub>Two-way on-demand tests.</sub> |
| **Realtek** | `rtw89radio` | RTL8922AE<br><sub>10EC:8922</sub> | On demand | <img src="docs/badges/tier-gold.png" alt="Gold" height="24"><br><sub>22–33 MB/s. Does not include 892B. [#256](https://github.com/zheznanohana/nekodrop/issues/256)</sub> |
| **Realtek** | `rtw89radio` | RTL8922AE-VS<br><sub>10EC:892B</sub> | On demand | <img src="docs/badges/tier-bronze.png" alt="Bronze" height="24"><br><sub>Separate ID. Needs two-way and restore tests. [#533](https://github.com/zheznanohana/nekodrop/issues/533) [#534](https://github.com/zheznanohana/nekodrop/issues/534)</sub> |
| **Realtek** | `devourer` | RTL8852BE<br><sub>10EC:B852</sub> | On demand | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>B852: 32–40 MB/s both ways on one device; confirm B85B separately.</sub> |
| **Realtek** | `devourer` | RTL8852BE · B85B<br><sub>10EC:B85B</sub> | On demand | <img src="docs/badges/tier-bronze.png" alt="Bronze" height="24"><br><sub>Built-in ID. Retest this variant separately.</sub> |
| **Realtek** | `devourer` | RTL8822CE<br><sub>10EC:C822</sub> | On demand | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>One two-way setup. More samples needed.</sub> |
| **Realtek** | `devourer` | RTL8821CE<br><sub>10EC:C821</sub> | On demand | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>Two-way Mac transfer confirmed on 3.5.0 Stable. [#565](https://github.com/zheznanohana/nekodrop/issues/565)</sub> |
| **Realtek** | `devourer` | RTL8832CU / RTL8852CU · USB<br><sub>2357:0150</sub> | On demand · USB | <img src="docs/badges/tier-gold.png" alt="Gold" height="24"><br><sub>TP-Link, 200 MB both ways. [#531](https://github.com/zheznanohana/nekodrop/issues/531)</sub> |
| **Realtek** | `devourer` | RTL8821CU · USB<br><sub>0BDA:C820 · MI_02</sub> | On demand · USB | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>MI_02 only. Disable onboard MI_00 Bluetooth and use an external BLE adapter with peripheral support. [#525](https://github.com/zheznanohana/nekodrop/issues/525) [#599](https://github.com/zheznanohana/nekodrop/issues/599)</sub> |
| **Realtek** | `devourer` | RTL8811CU · USB<br><sub>0BDA:C811</sub> | On demand · USB | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>Wi-Fi only. Photos tested both ways; retest large files. [#614](https://github.com/zheznanohana/nekodrop/issues/614)</sub> |
| **Intel** | `iwmradio` | AC 9560 · Jefferson Peak<br><sub>8086:A370</sub> | On demand | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>Experimental on-demand, community two-way results, A370 only. [#653](https://github.com/zheznanohana/nekodrop/issues/653) [#659](https://github.com/zheznanohana/nekodrop/issues/659)</sub> |
| **Qualcomm** | `qcaradio` | WCN7850 · FastConnect 7800<br><sub>17CB:1107 · E0F7105B</sub> | On demand | <img src="docs/badges/tier-silver.png" alt="Silver" height="24"><br><sub>Automatic takeover restricted to verified E0F7105B (BDF: bus=pci,vendor=17cb,device=1107,subsystem-vendor=105b,subsystem-device=e0f7,qmi-chip-id=2,qmi-board-id=255); one-PC two-way (23.1 MiB/s RX / 30.8 MiB/s TX) and qcwlan restore. [#670](https://github.com/zheznanohana/nekodrop/issues/670)</sub> |

**[Adapter status & evidence ↗](https://nekodrop.studiozhe.com/cards/?lang=en)** · All supported cards / In progress / Not supported · 2026-12-22

TX / RX are top per-direction concurrent AirDrop race averages, not peaks. A dash means no result. Grouped models are not split. [Race](https://nekodrop.studiozhe.com/race/) · [Card Lab](docs/CARD-LAB.md)
<!-- cards:end -->

> **USB adapters (experimental):** the Realtek RTL8832CU (USB, `2357:0150`) is driven by `nekodrop-radio-rtl.exe --usb 2357:0150` after a WinUSB binding. On-demand only: binding and takeover need administrator rights, the card is offline while AirDrop has it, and it is handed back to the Realtek / TP-Link driver afterwards. Two-way AirDrop is tested with an iPhone (PC→iPhone ~2.5 MB/s, iPhone→PC ~11 MB/s), so the tier is a provisional Silver; it becomes Gold once TX is stable and Wi-Fi hand-back works. The **Realtek RTL8821CU** (USB, `0BDA:C820`, `MI_02` WLAN function) is driven by the same `nekodrop-radio-rtl.exe --usb 0bda:c820` (devourer's Jaguar2 HAL, 40 MHz HT MCS7/40 on 5 GHz / 20 MHz on 2.4 GHz, one spatial stream), on-demand only and experimental; it needs `DEVOURER_JAGUAR2_8821C`, enabled together with the RTL8821CU bring-up fixes by `scripts/patch-radio-8821cu.py`. A second experimental USB card, the **Realtek RTL8821CU (USB, `0BDA:C820`)**, is covered by the warning below.

> **RTL8821CU warning:** **disable the card's built-in `MI_00` Bluetooth and use an external BLE adapter with the LE peripheral role.** With the Realtek Bluetooth driver enabled the radio stalls at `polling FW boot`, and the card's built-in Bluetooth does not support the LE peripheral role, so the adapter can install while discovery stays empty. On-demand only (5 GHz 40 MHz HT MCS7/40, 2.4 GHz 20 MHz); measured about 1.5–2.9 MB/s; still experimental.

> **Promotion & demotion:** Any card advances tiers (Bronze → Silver → Gold → Platinum → Diamond) once verified with real-hardware diagnostic reports and throughput measurements meeting that tier's criteria; cards with serious unmaintained regressions may be demoted.
> Unlisted cards are not supported for AWDL. Full PCI IDs, firmware, and porting guide: **[Card compatibility](docs/COMPATIBILITY.md)** · **[Card status & porting a new card](docs/CARDS.md)**.

## Adapt your Wi-Fi card

If your adapter is missing from the compatibility list, use the repository's [**`add-wifi-card` skill**](.agents/skills/add-wifi-card/SKILL.md), or hand the job to the open-source [**`wifi-card-adapter` agent**](.claude/agents/wifi-card-adapter.md).

- The **skill** is the method: identify the chip and board revision, decide whether an existing backend can drive it or what must be ported, then build and test both directions of AirDrop and Windows Wi-Fi recovery. It works in stages: bring-up (On-Demand) → throughput (Block Ack / A-MPDU, and [how to tell an air-limited link from a supply-limited one](.agents/skills/add-wifi-card/references/throughput.md)) → Concurrent mode → sleep, scan, stop and hand-back reliability. It includes [a workflow for testing remotely with the card's owner](.agents/skills/add-wifi-card/references/field-testing.md).
- The **agent** runs that skill end to end: it reads the hardware ID or issue, assesses before editing, runs the offline checks, and ends with a summary of the change and a test script for the card's owner. It never installs drivers or starts a radio on your PC unless you ask and confirm that it is the test machine.

1. Clone the source and open the `nekodrop` repository root in your coding assistant. The skill comes with the checkout and needs no separate installation.

   ```powershell
   git clone https://github.com/zheznanohana/nekodrop.git
   cd nekodrop
   ```

2. Copy the first full hardware ID from **Device Manager → Network adapters → card properties → Details → Hardware Ids** and note your Windows version. You can also collect this information with the [diagnostic report](docs/SUPPORT.md#reporting-a-problem-the-diagnostic-report).
3. In Claude Code, say "use wifi-card-adapter to adapt my card" to hand it to the agent, or run `/add-wifi-card` to go step by step; in Codex, run `$add-wifi-card`. For other assistants, point them to [`.agents/skills/add-wifi-card/SKILL.md`](.agents/skills/add-wifi-card/SKILL.md). You can also follow the guide manually.
4. Rather not do it yourself? Open a [**New Wi-Fi card** issue](../../issues/new?template=new_card.yml) with the hardware ID and a diagnostic report, and say whether you can test builds.

> Use `add-wifi-card` to assess and adapt my Wi-Fi card. Its hardware ID is `<full hardware ID>` and my Windows version and build are `<version and build>`. First check whether an existing backend applies, with two-way AirDrop in On-Demand mode as the initial goal.

Support depends on testing the target card on Windows. A different chip, bus or firmware interface may need a separate port. If you plan to purchase an adapter to port and test it for the community, see the **[Hardware Subsidy Program & Transparency Log](docs/SPONSOR.md)** to apply for a hardware subsidy.

## Install & Restore

> [!WARNING]
> **Disclaimer:** Installing or using nekodrop replaces or takes over your Wi-Fi card driver and system networking components, which carries a risk of Wi-Fi issues, driver conflicts, or other system problems. **It is strongly recommended to create a Windows System Restore Point before installing or upgrading** (Start menu → "Create a restore point" → enable protection for your system drive → "Create") and back up important data. This software is provided "as is", without warranty of any kind; you use it at your own risk.

1. Requirements: **Windows 10 2004+ / Windows 11 x64**, a supported Wi-Fi card, Bluetooth enabled.
2. Download `nekodrop-<version>-setup.exe` from **[Releases](../../releases/latest)** or the official website **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/en/)** and run it. *(`v3.3+` installers are only ~**19 MB** and fetch only your card's Wi-Fi firmware with SHA-256 verification on first install. Installers are signed via SignPath — currently using a test certificate, see [Code signing policy](docs/CODE-SIGNING.md); if Windows SmartScreen prompts, click **More info → Run anyway**. See the [privacy notice](docs/PRIVACY.md) for full network transparency.)*
3. Click the purple cat in the tray and turn on **Allow receiving**. On your iPhone, set AirDrop to **Everyone for 10 Minutes** (or sign in with Apple ID for **Contacts Only**).
4. To enable **OPPO Share**, **Xiaomi Share**, **Quick Share**, **Huawei Share**, **LocalSend**, or **Relay rules**, open **Settings → Sharing & relay**. (From preview 2.7.4 a new install has only AirDrop: turn the module on in **Settings → Plugins** first; updates keep everything you had.)

**Something broke?** Start menu → **nekodrop - restore Windows Wi-Fi** returns your Wi-Fi card to Windows immediately. More: [Troubleshooting](docs/SUPPORT.md).

## Screenshots

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/gpui-home-en.png" width="295" alt="New Rust + GPUI main panel: radar, drag-and-drop, and recent transfers"><br><sub>New GPUI home: Fluent backdrop, radar & drag-and-drop</sub></td>
    <td align="center"><img src="docs/screenshots/gpui-settings-en.jpg" width="460" alt="New Rust + GPUI unified expandable settings window"><br><sub>Unified sidebar expanded: Mica backdrop, accent colors & live corner radius</sub></td>
  </tr>
</table>

More screenshots and every feature: [Using nekodrop](docs/USAGE.md).

## Documentation

| Document | Contents |
|---|---|
| [Using nekodrop](docs/USAGE.md) | Features, install details, modes, Wi-Fi security, Contacts Only, OPPO Share / LocalSend / Relay, updates, uninstall |
| [Troubleshooting](docs/SUPPORT.md) | Common issues, one-click restore, generating a redacted diagnostic report |
| [Card compatibility](docs/COMPATIBILITY.md) · [Card status](docs/CARDS.md) | Full PCI IDs, firmware, per-card notes, and how to port a new card |
| [Supported file types](docs/FILE-TYPES.md) | File/folder send rules and limitations |
| [Architecture overview](docs/ARCHITECTURE.md) · [How it works](docs/HOW-IT-WORKS.md) | Rust architecture, internals, project status, building from source |
| [Credits](docs/CREDITS.md) | Contributors, upstream code sources, licenses |
| [Hardware Subsidy Program & Transparency Log](docs/SPONSOR.md) | Wi-Fi card subsidy rules, application workflow, and public income/payout log |
| [Module guide](docs/MODULE-GUIDE.md) · [Module reference](docs/PLUGINS.md) | Writing a module, permissions and settings, getting into the plugin store |
| [Privacy](docs/PRIVACY.md) | Where nekodrop connects and what it sends |
| [Changelog](CHANGELOG.md) | Full Stable & Preview release history |

## Community

Join the nekodrop QQ group to chat and share hardware test logs: **1137780084**

Community link: [LINUX DO](https://linux.do/).

## Contributors

[@ZyphrZero](https://github.com/ZyphrZero) tested AirDrop in both directions, channel widths, and Wi-Fi modes on the [AX201 SoF/HR2 variant](docs/AX201-SOF.md).

Thanks to [@BaiBaiAi](https://github.com/BaiBaiAi), [@XXD051030](https://github.com/XXD051030), [@GGBond-cer](https://github.com/GGBond-cer), [@DaiJiequn](https://github.com/DaiJiequn), [@sh17632](https://github.com/sh17632), [@YiHoooong](https://github.com/YiHoooong), [@Yanlyn](https://github.com/Yanlyn), [@lincoo2019](https://github.com/lincoo2019), [@CarzyBilly](https://github.com/CarzyBilly), [@Aobing-code](https://github.com/Aobing-code), [@Futaoj](https://github.com/Futaoj), [@Benson5650](https://github.com/Benson5650), [@FaithAluten](https://github.com/FaithAluten), [@CaoLiang114](https://github.com/CaoLiang114), [@LiGonghao3](https://github.com/LiGonghao3), [@Zhanyuanium](https://github.com/Zhanyuanium), [@fysdm](https://github.com/fysdm), [@xiaohei2333](https://github.com/xiaohei2333), [@dddd-zdf](https://github.com/dddd-zdf), [@xiaoyueRX](https://github.com/xiaoyueRX), [@GUOLTAI](https://github.com/GUOLTAI), [@leod86](https://github.com/leod86), [@jebhi](https://github.com/jebhi), [@Ptnan7](https://github.com/Ptnan7), [@pedestrian139](https://github.com/pedestrian139), [@imReker](https://github.com/imReker), [@mitang-tal](https://github.com/mitang-tal), [@Kaleidoscope-C](https://github.com/Kaleidoscope-C), [@Valtarean](https://github.com/Valtarean), [@projecthorizon993](https://github.com/projecthorizon993), [@luna-kaze](https://github.com/luna-kaze), [@charleszhang309](https://github.com/charleszhang309), [@RayrenSX](https://github.com/RayrenSX), [@konik-yt](https://github.com/konik-yt), [@mihomoQ](https://github.com/mihomoQ), [@eitelkeit0708](https://github.com/eitelkeit0708), [@cute-aaa](https://github.com/cute-aaa), [@TakeruF](https://github.com/TakeruF), [@Anira-Dev](https://github.com/Anira-Dev), [@zero1025](https://github.com/zero1025), [@Windyskr](https://github.com/Windyskr), [@Shigz007](https://github.com/Shigz007), [@puppywang](https://github.com/puppywang), [@yiming564](https://github.com/yiming564), [@nyako-cake](https://github.com/nyako-cake), [@J1mmyLau](https://github.com/J1mmyLau), and everyone who sent logs and hardware feedback. See [Credits](docs/CREDITS.md#contributors).

UI translations (Traditional Chinese, Japanese, Korean, French, Spanish, Russian, Ukrainian) live on [Crowdin](https://crowdin.com/project/nekodrop). New strings are first filled in by AI and left unapproved; native speakers are welcome to review and improve them right in the browser.

Bug reports with a [diagnostic report](docs/SUPPORT.md#reporting-a-problem-the-diagnostic-report) are welcome in [Issues](../../issues).

## Sponsor

Donations are dedicated primarily to subsidizing Wi-Fi card purchases for community contributors adapting and testing new adapters on real hardware. Rules and all income/payout records are published in the **[Hardware Subsidy Program & Transparency Log](docs/SPONSOR.md)**.

<a href="https://buymeacoffee.com/nanohana"><img alt="Buy Me a Coffee" src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-nanohana-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black"></a>
<a href="https://afdian.com/a/nanohana"><img alt="Afdian" src="https://img.shields.io/badge/Afdian-nanohana-946ce6?style=for-the-badge"></a>

## License

**GPL-2.0** ([LICENSE](LICENSE)), with a [GPUI linking exception](docs/GPUI.md#gplv2-linking-exception) for the desktop client. [Third-party licenses](docs/CREDITS.md#license) remain unchanged.

### Disclaimer

- **Independent Project & Trademarks**: nekodrop is an independent open-source project and is not affiliated with, sponsored by, or endorsed by Apple, Microsoft, Google, Huawei, Xiaomi, OPPO, vivo, Honor, Intel, MediaTek, Realtek, or any other device or chipset vendor. AirDrop, iPhone, iPad, and Mac are trademarks of Apple Inc.; Windows is a trademark of Microsoft Corporation; Intel is a trademark of Intel Corporation; Quick Share, Huawei Share, Xiaomi Share, LocalSend, and all other names belong to their respective owners and are used strictly for descriptive compatibility purposes.
- **Interoperability & Compliance**: This project is built solely from publicly available open-source drivers, public protocol documentation, and interoperability research, and contains no confidential or NDA-restricted vendor source code or internal documentation. Users are responsible for complying with all applicable local radio-frequency, cybersecurity, and legal regulations.
- **Optional Accounts, Plugins & Distribution**: Optional sign-in features (such as Contacts Only) are strictly opt-in and communicate directly from your local machine to the respective official services; this project does not collect, store, or relay user credentials or transferred files. Third-party plugins, themes, and any binaries distributed outside this repository's official [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases) or official website [nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/en/) are solely the responsibility of their respective publishers and are unaffiliated with this project.
- **No Warranty**: nekodrop temporarily takes over your Wi-Fi adapter via a user-mode proxy while running. It is experimental software provided "AS IS" under GPL-2.0 without warranty of any kind, express or implied. You assume all risks of network disruption, system instability, data loss, or compatibility issues arising from its use.

## GitHub Contributors

<a href="https://github.com/zheznanohana/nekodrop/graphs/contributors">
  <img alt="nekodrop · GitHub Contributors" src="https://contrib.rocks/image?repo=zheznanohana/nekodrop&amp;columns=21&amp;max=500" width="100%" />
</a>

## Star History

<a href="https://star-history.com/#zheznanohana/nekodrop&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
  </picture>
</a>
