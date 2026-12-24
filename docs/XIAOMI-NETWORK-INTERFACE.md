# Pin Xiaomi Share to a network interface

On a PC connected to two different LANs, automatic LAN selection can choose an
Ethernet subnet while the Xiaomi phone is on the Wi-Fi subnet. Xiaomi Lyra
discovery is subnet-scoped, so it cannot discover the phone through that choice.

The optional `XiaomiInterface` setting pins both Xiaomi Share workers (the legacy
QR receiver and Lyra discovery/transfer) to a Windows interface name. It does not
change Windows routing priorities or other sharing protocols.

1. Exit NekoDrop before editing `%LOCALAPPDATA%\nekodrop\settings.json`.
2. Add `"XiaomiInterface": "nekodrop"` to the existing JSON object when NekoDrop
   manages the Wi-Fi card. When Windows manages Wi-Fi, use its actual interface
   name (for example `Wi-Fi`), as shown by `Get-NetAdapter`.
3. Start NekoDrop with both Ethernet and Wi-Fi enabled. The Xiaomi workers must
   use the pinned interface's current IPv4 address and prefix.

The example is one setting to add, not a replacement for the entire settings
file. Preserve the other settings. This option requires a build containing the
interface-pin change; unmodified v3.6.6 does not implement it.

The interface name is matched case-insensitively and surrounding whitespace is
ignored. The address and subnet prefix are resolved again when networking
changes, so DHCP renewals do not require editing the setting. When the selected
interface is disconnected or has no usable private IPv4 address, Xiaomi Share
waits for it instead of switching to another subnet. It resumes when the
interface becomes usable again. An ongoing transfer keeps the existing network
change deferral behavior.

An empty or absent `XiaomiInterface` preserves automatic selection. To undo the
pin, exit NekoDrop and set the value to `""` or remove the key. Other protocols
and Windows default routes keep their existing behavior.

## 中文

双网卡分别连接不同子网时，小米互传可能自动选择有线网卡，导致搜索不到
Wi-Fi 子网内的手机。可退出 NekoDrop，在现有
`%LOCALAPPDATA%\nekodrop\settings.json` 中添加：

```json
"XiaomiInterface": "nekodrop"
```

这是一项需要合并到原 JSON 对象里的配置，不要覆盖整个配置文件。由 NekoDrop
接管 Wi-Fi 时，接口名通常为 `nekodrop`；由 Windows 管理时，填写
`Get-NetAdapter` 显示的真实接口名。

配置对小米二维码接收和 Lyra 双向互传同时生效，固定的是接口而非 IP。
Wi-Fi 断开时等待其恢复，不会退回有线子网。留空或删除该项即可恢复自动选择。
此配置需要包含该修复的构建，原版 v3.6.6 不支持。系统默认路由和其他互传协议
保持原有行为。
