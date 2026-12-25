# Pin Xiaomi Share to a network interface

On a PC connected to two different LANs, automatic LAN selection can choose an
Ethernet subnet while the Xiaomi phone is on the Wi-Fi subnet. Xiaomi Lyra
discovery is subnet-scoped, so it cannot discover the phone through that choice.

The optional `XiaomiInterface` setting pins both Xiaomi Share workers (the legacy
QR receiver and Lyra discovery/transfer) to a Windows interface name. It does not
change Windows routing priorities or other sharing protocols.

1. Exit NekoDrop before editing `%LOCALAPPDATA%\nekodrop\settings.json`.
2. Add `"XiaomiInterface": "@wifi"` to follow Wi-Fi across NekoDrop takeover and
   hand-back to Windows. This selects the usable `nekodrop` station TAP first,
   then a usable native Windows wireless interface. Native Wi-Fi is identified
   by its Windows interface type, not its localized name or description.
   With multiple wireless adapters, use an explicit interface name instead if
   the first usable Wi-Fi interface is not the desired one.
3. Start NekoDrop with both Ethernet and Wi-Fi enabled. The Xiaomi workers must
   use the pinned interface's current IPv4 address and prefix.

The example is one setting to add, not a replacement for the entire settings
file. Preserve the other settings. This option requires a build containing the
interface-pin change; unmodified v3.6.6 does not implement it. The `@wifi` mode
requires the follow-Wi-Fi update and is not supported by v3.6.8.

The interface name is matched case-insensitively and surrounding whitespace is
ignored. The address and subnet prefix are resolved again when networking
changes, so DHCP renewals do not require editing the setting. When the selected
interface is disconnected or has no usable private IPv4 address, Xiaomi Share
waits for it instead of switching to another subnet. It resumes when the
interface becomes usable again. An ongoing transfer keeps the existing network
change deferral behavior.

An explicit name such as `WLAN`, `Wi-Fi` or `nekodrop` still pins that exact
interface. It deliberately does not follow a different name after driver
takeover or hand-back; use `@wifi` when switching between those modes. When no
usable wireless interface exists, `@wifi` waits instead of selecting Ethernet
or an overlay VPN. The address and prefix follow DHCP changes.

An empty or absent `XiaomiInterface` preserves automatic selection. To undo the
pin, exit NekoDrop and set the value to `""` or remove the key. Other protocols
and Windows default routes keep their existing behavior.

## 中文

双网卡分别连接不同子网时，小米互传可能自动选择有线网卡，导致搜索不到
Wi-Fi 子网内的手机。可退出 NekoDrop，在现有
`%LOCALAPPDATA%\nekodrop\settings.json` 中添加：

```json
"XiaomiInterface": "@wifi"
```

这是一项需要合并到原 JSON 对象里的配置，不要覆盖整个配置文件。由 NekoDrop
接管 Wi-Fi 和交还 Windows 后，`@wifi` 自动跟随当前可用的无线接口，优先使用
NekoDrop 的 station TAP，再选择 Windows 原生无线接口，不会退回有线或 VPN。
识别原生 Wi-Fi 使用 Windows 接口类型，不依赖名称是否为 `WLAN` 或 `Wi-Fi`。
有多张无线网卡且需要指定其中一张时，仍可填写真实接口名，保持严格绑定。

配置对小米二维码接收和 Lyra 双向互传同时生效，固定的是接口而非 IP。
Wi-Fi 断开时等待其恢复，不会退回有线子网。留空或删除该项即可恢复自动选择。
`@wifi` 需要包含后续跟随模式修复的构建，v3.6.8 尚不支持，不要提前在该版本启用。
系统默认路由和其他互传协议
保持原有行为。
