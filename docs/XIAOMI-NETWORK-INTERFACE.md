# Xiaomi Share network selection

With this update, Xiaomi Share automatically prefers usable Wi-Fi. No
XiaomiInterface setting is needed. Both the QR receiver and Lyra worker:

1. Prefer NekoDrop's usable station TAP named `nekodrop`.
2. Otherwise prefer a usable native Windows Wi-Fi interface.
3. If no Wi-Fi is usable, use the normal ranked LAN, including Ethernet.
   Reselect Wi-Fi when it returns.

Native Wi-Fi is identified by Windows IF_TYPE_IEEE80211, not localized names
or descriptions. Existing private IPv4, VPN and host-only exclusions apply.
DHCP address and prefix changes are followed. Active transfers retain the
existing deferral of network changes. Windows routes, metrics and other
sharing protocols are unchanged.

This requires the follow-Wi-Fi update. Official v3.6.8 only supports manual pins.

## Optional advanced override

Exit NekoDrop before editing the existing
`%LOCALAPPDATA%\nekodrop\settings.json` object. Preserve other fields.

| XiaomiInterface | Behavior |
|---|---|
| Absent or `""` | Automatically prefer Wi-Fi, then normal LAN fallback |
| `"@wifi"` | Follow Wi-Fi across takeover/hand-back; wait if Wi-Fi is unavailable |
| An exact name such as `"WLAN"`, `"Wi-Fi"`, `"nekodrop"` or `"Ethernet"` | Strictly bind that interface; wait if unavailable |

Names and @wifi are case-insensitive and surrounding whitespace is ignored.
With multiple native Wi-Fi adapters the first usable ranked one is selected;
use an exact name if another one is required. An exact pin does not follow a
different name after driver takeover or hand-back.

If a previous version was manually pinned, remove XiaomiInterface or set it
to an empty string once, after upgrading to a build with this update. Do not
use @wifi in v3.6.8: that version treats it as a literal interface name.

## 中文

包含本次优化的版本无需手动配置：小米互传自动优先使用 NekoDrop 接管后的
`nekodrop` 接口，其次选择 Windows 原生无线接口；没有可用 Wi-Fi 时才使用
有线等局域网。Wi-Fi 恢复、接管或交还后会重新选择，不依赖接口名是否为
`WLAN` 或 `Wi-Fi`，也不写死 IP。正在传输时保留原有延迟切换逻辑。

高级用户仍可设置 XiaomiInterface：`@wifi` 只跟随 Wi-Fi，断开时等待而不退回
有线；填写真实接口名则保持严格绑定。有多张无线网卡时可用接口名指定其中
一张。系统默认路由、跃点和其他互传协议保持原有行为。

之前手动填写过该项的用户，安装含本次优化的版本后，退出程序并删除该项或
设为 `""`，即可进入新的自动模式。官方 v3.6.8 尚不具备本次自动 Wi-Fi 优先
逻辑，也不认识 `@wifi`，不要提前在该版本上清除原有绑定或填写 @wifi。
