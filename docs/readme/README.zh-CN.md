<p align="center">
  <img src="../../app/assets/nekodrop.png" width="128" alt="nekodrop">
</p>

<h1 align="center">nekodrop</h1>

<p align="center">
  <b>用笔记本自带无线网卡在 Windows 上原生收发 AirDrop，Wi-Fi 照常上网；<br>同时打通OPPO 互传、小米互传、Google Quick Share、华为分享、LocalSend 与跨生态规则中继。</b><br>
  不需要 USB 网卡，不需要关闭安全启动，不需要 Linux 虚拟机，也不需要 Mac。
</p>

<p align="center">
  <a href="../../README.md">English</a> · <b>简体中文</b> · <a href="README.zh-Hant.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a>
</p>

<p align="center">
  <a href="https://nekodrop.studiozhe.com/">官网</a> · <a href="../../../../releases/latest">下载</a> · <a href="../ARCHITECTURE.zh-CN.md">全景架构</a> · <a href="https://console.ironbee.ai/share/code-wiki/e2061877-794c-4ab0-85ae-35f0ce38e36e">Code Wiki</a> · <a href="../COMPATIBILITY.zh-CN.md">网卡兼容性</a> · <a href="#自助适配网卡">自助适配网卡</a> · <a href="../SPONSOR.zh-CN.md">硬件补贴计划</a> · <a href="../wiki/MCP.md">AI 助手 · MCP</a> · <a href="../../CHANGELOG.md">更新日志</a>
</p>

<p align="center">
  <img alt="platform" src="../badges/platform.svg">
  <img alt="speed" src="../badges/speed.zh-CN.svg">
  <img alt="card" src="../badges/card.svg">
  <br>
  <img alt="protocols" src="../badges/protocols.zh-CN.svg">
  <img alt="license" src="https://img.shields.io/badge/license-GPL--2.0-0d9488?style=flat&labelColor=18181b&logo=gnu&logoColor=white">
  <br>
  <a href="#交流群"><img alt="QQ群 1137780084" src="https://img.shields.io/badge/QQ%E7%BE%A4-1137780084-6366f1?style=flat&labelColor=18181b&logo=qq&logoColor=white"></a>
  <a href="https://olud.ai/project/zheznanohana-nekodrop.html" target="_blank" rel="noopener noreferrer"><img alt="olud.ai" src="https://olud.ai/badge.php?tool=zheznanohana-nekodrop" height="20"></a>
  <a href="#赞助"><img alt="赞助" src="https://img.shields.io/badge/%E8%B5%9E%E5%8A%A9-%E7%88%B1%E5%8F%91%E7%94%B5%20%7C%20Buy%20Me%20a%20Coffee-6366f1?style=flat&labelColor=18181b&logo=githubsponsors&logoColor=white"></a>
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
> **高危病毒/木马警告**：本项目**仅通过**本仓库的 [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases) 与官方主页 **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/)** 提供官方下载，**没有任何其他官网或第三方镜像**。搜索引擎中出现的 **`neko-drop.com` 是冒牌病毒/木马网站**（其分发的 67 MB `NekoDrop.v0.1.1.zip` 为恶意投毒包，并诱导绕过 SmartScreen 与授予管理员权限），**绝对不要下载或运行其中的任何文件**！
>
> **警惕 Issue 区投毒命令**：近期有人持续在 Issues 评论区伪装排障回复发送恶意投毒命令/脚本。虽然我们已部署 GitHub Action 自动查杀删除，但仍请各位保持警惕——**切勿复制运行 Issue 中陌生账号发出的不明命令或下载链接**！

<p align="center">
  <img src="../demo.gif" width="760" alt="实机拍摄：iPhone 与 Windows 11 用自带 Intel AX201 网卡双向收发原生 AirDrop，同时保持 Wi-Fi 在线">
  <br>
  <sub>实机拍摄：未装任何 App 的 iPhone ↔ Windows 11，自带 Intel AX201，全程 Wi-Fi 在线。</sub>
</p>

## v3.6.5 稳定版 · 从 3.6.0 升级

新版本支持在没有适配网卡的电脑上安装，能把同一设备的多个入口合并到一张卡片，也能在客户端提交反馈并跟踪进度。AirDrop 引擎和无线层合计更新 137 项。

<details>
<summary><strong>展开完整更新</strong> · 转发副本、安装、网卡、跨端互传、诊断与 137 项优化清单</summary>

**从 v3.6.0 升级**：包含 v3.6.1、v3.6.2、v3.6.3-alpha、v3.6.3、v3.6.4 和本版的更新。

**转发后的本地副本**：关闭「转发后保留本地副本」时，整批文件确认转发成功后会删除电脑上的副本。需要留存时请开启该选项。部分送达、回执缺失、失败或取消时保留文件，转换过格式的照片也保留。感谢 @charleszhang309（#651）。

#### 反馈与诊断

- 在「关于与更新」的「诊断信息」上方点「Bug 反馈」，打开 NekoDrop 原生二级窗口。填写 10–200 字描述，可添加 4 张截图和联系邮箱。脱敏诊断日志随反馈必传，支持预览和重新采集。点击「确认提交」后上传。
- 保存回执中的私密链接，在[官网查询进度](https://nekodrop.studiozhe.com/feedback/)和维护者回复。维护者通过 GitHub 白名单进入看板，筛选反馈、回复、导出 Excel；本机 CLI 可通过只读 MCP 查询。反馈记录保留 90 天，截图保留 30 天。
- 日志汇总最近一小时的服务和协议事件、传输阶段、耗时、字节数、系统与驱动状态，标明缺失和截断。Intel 无线模块的周期统计与实际报错分开，USB 蓝牙控制器单列启动状态和问题码（#629、#662）。
- MCP 和离线网卡适配工具可识别本机设备、按 PCI / USB ID 查兼容性、生成验证步骤和交接清单。AirDrop 诊断区分本机收发记录与对端确认。官网、README 和 Wiki 的网卡目录同步适配等级与实测记录。

#### 安装、桌面与关联设备

- 没有适配 AirDrop 的网卡也能安装。Windows 继续管理网络，安装程序跳过 AirDrop 驱动。新装预置 LocalSend、Quick Share、华为分享、小米互传和互传联盟 v1/v2，按需开启；升级沿用原模块选择。
- 在附近设备上右键选择「关联设备」，将同一设备的多个传输入口放在一张卡片里，每次发送选一个入口。插件可上报在线状态与身份范围，发送结果区分离线、待确认和部分送达（#652、#660）。
- 新增泰语界面与泰语断行，修复小窗口首页底部截断、历史记录打开文件和非 ASCII 联系人导入。资源管理器重启后恢复托盘图标，升级时保留驱动信任并刷新服务路径（#626、#666、#687）。
- Apple ID Plus 可选 TPM 保护，将 AirDrop 私钥与登录凭据绑定到本机 TPM 和 Windows 用户。更换电脑或重置 TPM 后可重新登录，凭据不完整时显示恢复步骤。感谢 @luna-kaze（#645）。

#### AirDrop 与无线网络

- 合入 137 项引擎与无线优化。蓝牙唤醒和 mDNS 并行，设备列表为空时向近期联系过本机的设备补查服务。重连核对接收方，缺少最终回执时显示「结果未确认」（#694）。
- 大文件分块读取、压缩和发送可并行进行。批量接收时预留磁盘空间，慢盘限制预读；接受后等待对方上传时也能取消。传输期间调整扫描时机和发包量，给网页等交互流量留出时间。
- iPhone 空闲时电脑能保持在分享列表中。对端至少有 3 个时隙位于当前信道、持续至少 14 秒无回应时才考虑更换 AWDL 地址。感谢 @semicolonmystery（#639、#537）。
- **Intel**：BE200 / BE201 修复并发模式反复重启和掉线，会话中保持 AWDL 地址。BE201 更新至 c107，启用聚合接收，改善设备唤醒和跨信道传输时的交互响应。AX210 修复 WPA3 管理帧保护。新增 AC 9560（8086:A370）按需模式。感谢 @sedirk（#617、#656、#661、#695、#667、#659、#653）。
- **高通**：WCN7850 / FastConnect 7800（17CB:1107，SUBSYS_E0F7105B）新增实验性按需 AirDrop。多网卡按设备实例选择、接管和交还（#670）。
- **联发科**：MT792x / MT7902 自动启动优先使用当地 5 GHz 社交信道，并保留手动固定信道。优化 MT7925 扫描、联网重试和驱动交还。MT7921（14C3:7961）向 iPhone 13 发送的实测速度从 16–18 MB/s 提升至 30–41 MB/s。感谢 @semicolonmystery（#643、#691、#668、#620）。
- **Realtek 与通用 Wi-Fi**：修复 RTL8852BE 单页内存回退时的启动崩溃。改善个人网络中 GCMP 与 CCMP 的协商、异常 RSN 信息处理和网卡交还后的驱动启动检查（#696）。

#### 局域网、安卓互传与文件处理

- LocalSend 可完整接收超过 10,000 个文件的文件夹。局域网与 VPN 路由重叠时，优先使用选定网卡（#657、#616）。
- 小米互传增加「所有人」模式，改善同账号重连和连续传输。互传联盟在手机唤醒后重查蓝牙服务，v1 诊断标明蓝牙、Wi-Fi Direct 或协商阶段。支持 CatShare 直接收发文字和链接，保留小米、OPPO 的文件传输方式。感谢 @HumanMus1c（#692、#633、#642）。
- 实况照片的图片与视频同目录、同名归类。统一识别和转换 HEIC / HEIF，历史记录保留原图路径，复制时只取 JPEG。仅含网址的 .txt 仍按文件转发，.webloc 提取正确网址。感谢 @charleszhang309（#648、#649、#650）。

[查看从 v3.6.0 到 v3.6.5 的全部提交](https://github.com/zheznanohana/nekodrop/compare/v3.6.0...v3.6.5)

<details>
<summary><strong>展开全部 137 项</strong> · 104 项引擎优化 · 18 项共享无线层优化 · 15 项调度与自适应算法</summary>


#### 发现与唤醒 (1–16)

1. 同时启动蓝牙低功耗（BLE）唤醒和 mDNS 搜索。
2. 蓝牙启动慢或失败时，继续更新设备列表。
3. 合并短时间内重复的唤醒请求。
4. 发现目标响应后，停止重复唤醒。
5. 附近一直没有应答时，延长下一次唤醒间隔。
6. 持续传输时暂停蓝牙广播，等待对方同意时仍保持可发现。
7. 按搜索、待机、暂停状态调整蓝牙检查频率。
8. 蓝牙单独尝试恢复，不重启整个搜索流程。
9. 根据应答和传输负载调整 mDNS 查询频率。
10. 轮换单播应答、组播应答和临时端口查询。
11. 每条 DNS 记录按自己的有效期过期。
12. 合并短时间内的重复应答，忽略旧地址迟到的离线通知。
13. 只补查缺少的记录，限制每个查询包的长度。
14. 缓存 TXT 能力提示，不把它当作身份凭据。
15. 网卡换址时只更新受影响的发现记录。
16. 丢弃上一次搜索或换址前返回的过时结果。

#### 选择对端、发送与回执 (17–36)

17. 分别跟踪排队、预检、连接、询问、发送和回执。
18. 等待同意时减少后台探测，传输时暂停新探测。
19. 优先处理用户选中的设备。
20. 限制同时进行的后台 TLS 探测数量。
21. 区分看见设备、能够连接和已核实身份。
22. 分别限制 TCP 连接、TLS 握手和 HTTP 等待时间。
23. 根据近期响应时间和波动调整超时。
24. 区分连接失败、明确拒绝、超时和其他响应错误。
25. 询问和上传优先复用同一连接，对方要求关闭时再重连。
26. 跳过有限次临时响应，等待最终状态。
27. 同一连接上的重复请求可复用刚才的同意结果，不跨连接授权。
28. 当前地址失效时，只尝试证书匹配的备用地址。
29. 按失败类型决定是否重试，不自动重发已被接受的文件。
30. 换址或重新唤醒后，解除旧的重试等待。
31. 每次连接都核对目标证书，防止误发给同名设备。
32. 文件发出但回执缺失时，提示结果未确认。
33. 每次发送只报告一次最终结果。
34. 排队、预检、连接、等待回复和重试期间均可取消。
35. 连续发送时复用同一已验证路径的能力与短期统计。
36. 同一目标依次发送，其他设备不必在它后面排队。

#### 读取与发送流水线 (37–55)

37. 双缓冲让归档和网络写入重叠进行。
38. 发送当前块时在后台预读下一块。
39. 大文件启用 Windows 顺序读取提示，打开后复核大小。
40. 批量检查文件信息并建立重名索引。
41. 最多提前打开下一个文件，避免占用过多句柄。
42. 把文件预检移出主循环，避免阻塞新指令。
43. 首块准备好就发，不必等整批填满。
44. 写入变慢时缩小读取块，连续恢复后再放大。
45. 动态调整 ZIP 提交大小，DVZip 保留完整块边界。
46. 按文件大小和内存压力调整 TCP 发送缓冲，保留用户上限。
47. 写入完成后再回收缓冲区供下一块使用。
48. 跳过压缩时直接把数据读进发送帧。
49. 在预留空间里填写 HTTP 分块长度，减少临时分配。
50. 合并请求头和小请求体，减少零碎写入。
51. 限制待发送数据量，网络变慢时让读取端等待。
52. 发送正文时同时监听对端是否提前结束。
53. 分开记录文件进度、编码后的字节数和最终确认。
54. 根据路径和传输用时调整回执等待，给大文件更多时间。
55. 取消时断开流水线，逐块停止后续读取。

#### 压缩与归档 (56–70)

56. 按文件大小和归档格式选择读写策略。
57. 记录试压前后的字节数，计算实际压缩收益。
58. 比较压缩耗时和本机网络写入耗时，决定是否继续压缩。
59. 小载荷使用 64 KiB 块，常规大文件使用 128 KiB 块。
60. 保持归档顺序，最多允许两个缓冲块在途。
61. 连续四次压缩无收益后快速跳过试压。
62. 内容特征变化或跳过期结束后重新试压。
63. 复用压缩器，每个块仍可独立解压。
64. 用多块统计避免频繁切换：试压至少 11 块后看压缩比，处理至少 21 块后比较耗时，501 块重置。
65. 识别格式时只复制前两个字节，不复制整个首包。
66. 只从明确的接收能力字段读取 ZIP 提示，不借用发现广播标志。
67. 根据对端能力和文件大小选择 ZIP 或 CPIO。
68. 任一文件达到 8 GiB 时整批切换为 ZIP。
69. 同一任务复用文件清单、预览和传输编号。
70. 单独检查归档完整性，缺少 HTTP 结束块也不能放过残缺文件。

#### 接收与写盘 (71–87)

71. 网络接收与解码写盘并行，保持文件顺序。
72. 磁盘跟不上时暂停预读，不无限堆积数据。
73. 按文件大小调整写盘缓冲，未知大小也设上限。
74. 回复接受前预留磁盘空间和接收名额。
75. 同一目录的并发任务共享空间记账，上传时再次检查。
76. 连接数和实际上传数分别限流。
77. 按并发任务数调整最低传输速率要求。
78. 单独计算写盘等待，不把慢盘误判为网络停顿。
79. 解码追上接收进度后，再短暂等待 HTTP 结束标记。
80. 保存成功后先回执再通知界面，回执丢失不删除已收文件。
81. 批量处理接收清单，检查文件总大小是否溢出。
82. 复用重名索引并以独占方式新建文件，避免覆盖。
83. 按组查找实况照片和配套视频，跳过有歧义的组合。
84. 校验 AppleDouble 元数据范围，只处理准确匹配的归档路径。
85. 在后台生成和清理接收预览。
86. 接收中断时只清理本次创建的未完成文件。
87. 点接受后、对方开始上传前仍可取消。

#### 界面响应、资源与恢复 (88–104)

88. 按顺序批量推送界面事件，减少逐条刷新。
89. 主循环不再等待蓝牙初始化和事件输出。
90. 限制事件队列长度，拥堵时只丢弃中间进度。
91. 按传输大小调整进度刷新频率。
92. 异步记录日志，繁忙时减少低优先级消息。
93. 缩短持锁时间，避免耗时操作阻塞设置读取。
94. 监听 Windows 地址变化，保留轮询兜底。
95. 同一网卡换址后重新绑定，避免一次漏报就断开接收。
96. 停止搜索时取消探测，回收超时的管理任务。
97. 分别限制待处理命令和排队发送任务。
98. 空闲时释放多余缓冲空间。
99. 同一请求内使用一致的身份和联系人信息。
100. 下一次请求重新读取身份，不沿用上一次授权。
101. 收发任务共享应用层缓冲预算。
102. 从休眠恢复后刷新发现状态和探测节奏。
103. 关闭搜索页不取消正在发送的文件。
104. 暂停时减少定时检查，有新指令立即唤醒。

#### 共享无线层与 Wi-Fi 共存 (105–122)

105. 按当前时隙剩余时间限制在途帧数。
106. 队列拥堵时提前停止入队，给剩余数据留出发送时间。
107. 比较 16 种时隙偏移，证据不足时不调整。
108. 根据节能标志和最近收包时间判断对端是否休眠。
109. 按设备独立维护发送窗口，避免不同设备的确认互相干扰。
110. 连续失败时快速降速，链路稳定后逐步升速。
111. 刚降速后要求更多成功样本，减少速率反复跳变。
112. 首次重传保持快速，后续重试间隔随失败次数调整。
113. 停顿和恢复阶段缩小聚合批次。
114. 按单调时钟判断块确认会话是否过期。
115. 跳过已获累计确认的数据重传，处理序列号回绕。
116. 重排窗口接近满载时，缩短等待缺失帧的时间。
117. 兼顾直连传输和普通 Wi-Fi，保留块确认预热。
118. 有交互流量时缩短普通 Wi-Fi 等待时间。
119. 近期有传输时推迟后台扫描，并限制最长延后时间。
120. 减少共享内存队列的重复唤醒，保留必要通知。
121. 小包优先提交，普通数据继续批量发送。
122. 在本地分别记录传输字节、慢写、上传和回执耗时。

#### 调度与自适应算法 (123–137)

123. 按已核实的连接路径选择读取大小、缓冲和超时。
124. 从可用时隙扣除保护时间，再按硬件上限分配发包量。
125. 根据写入耗时和缓冲归还速度平衡预读与发送。
126. 结合连接延迟、抖动、吞吐和停顿评估链路。
127. 按失败阶段分别处理换址、拒绝、断连和丢回执。
128. 结合剩余时隙、停顿次数和速率恢复状态决定批次大小。
129. 用压缩前后字节数及单位字节耗时判断压缩是否划算。
130. 根据最近广播、连续失败和拒绝记录估计设备活跃度。
131. 同时考虑设备队列和全局名额，提高久候设备的优先级。
132. 按询问状态、传输负载和内存压力分配后台探测名额。
133. 平滑近期延迟与偏差，分别估算连接和回执时限。
134. 仅在证书一致的候选地址间按新鲜度和失败记录排序。
135. 结合吞吐、延迟、文件大小和用户上限计算缓冲预算。
136. 过滤过小的吞吐样本，避免一次偶发慢速就长期降档。
137. 连续两次退化后减量，连续三次正常后恢复；120 秒无新样本则忘记旧状态。

</details>

[![如何反馈 Bug · NekoDrop v3.6.5](../screenshots/feedback-guide-zh.png)](../screenshots/feedback-window-zh.png)

</details>

## 一个软件，打通六种互传协议

| 生态 / 协议 | 对端设备 | 是否免装 App | 说明 |
|---|---|---|---|
| **Apple AirDrop**（原生 AWDL） | iPhone · iPad · Mac | ✅ 原生免装 | 直接出现在苹果隔空投送列表，实测最高 **74.6 MB/s**；支持「仅限联系人」（Apple ID / 导入 Mac 证书）与 iOS / iPadOS 26.x |
| **OPPO 互传**（实验性） | OPPO · 一加 · 真我 | ✅ 原生免装 | 同局域网 Wi-Fi 下 BLE 雷达自动发现、双向高速收发，内置隐私脱敏 BLE 诊断扫描器（默认关闭，可在设置开启） |
| **小米互传**（澎湃 OS / MIUI，实验性） | 小米 · Redmi（澎湃 OS / MIUI） | ✅ 手机自带 | 首次在 nekodrop 扫码登录小米账号一次，或在互传模式中选择「所有人（免登录）」；之后同局域网内通过原生 Lyra / mDNS 双向收发，无需逐次扫码、ADB 或小米电脑管家；已实机验证 Xiaomi 12S Ultra / 17 Pro Max 双向互传，旧设备保留扫码接收回退 |
| **Google Quick Share**（实验性） | Pixel · 三星 · 其他内置快速分享的 Android | ✅ 原生免装 | 同局域网双向收发，接收前核对两端验证码；手机端接收范围需设为「所有人」，暂不支持 Wi-Fi Direct 与联系人模式（默认关闭，欢迎在 [#128](../../../../issues/128) 反馈机型） |
| **华为分享 Huawei Share**（实验性） | 华为 · 鸿蒙手机和平板 | ✅ 原生免装 | 同局域网双向收发，首次传输需手机选「所有人可见」；基于 [anDrop](https://github.com/TakeruF/androp) 的华为分享实现（GPL-3.0），尚未在 Windows 上用华为设备实机验证（默认关闭） |
| **LocalSend**（v2，实验性） | Android · iOS · macOS · Windows · Linux | 需对端安装 LocalSend | 同局域网全平台兜底，支持双向 TLS 客户端证书，与 AirDrop 共用同一套雷达与发送界面（默认关闭） |
| **跨生态规则中继**（可视化流向图） | AirDrop ⇄ OPPO 互传 ⇄ LocalSend 任意组合 | — | 将 Windows 电脑作为本地零配置桥接中转站：按设备配置单向/双向转发规则，仅规则内来源自动接收并无缝转发（Quick Share 与华为分享暂不参与中继） |

> [!WARNING]
> **Apple C 系列基带设备兼容性**：不少用户反馈，NekoDrop 在部分搭载 Apple C 系列基带的设备上表现不稳定。目前原因尚不明确，也无法确认是否与基带本身有关。

## 全新 Rust + GPUI 原生前端（v3.4.0 稳定版）

从 `v3.3.0` 起，nekodrop **告别了旧版 C# WPF 与 .NET 运行时**，整套桌面前端用 **Rust + GPUI** 从零重写：

- **纯原生 GPU 渲染，零 .NET、零 WebView2**：不再拖着浏览器内核或 .NET 运行时跑，界面、核心协议栈与系统服务全链路 Rust 化，冷启更快、常驻更轻。
- **安装包暴瘦 75%（~78 MB → 19 MB）**：多个协议引擎与后台服务合并为单一 `nekodrop-engine.exe`；安装包不再全量打包各厂商固件，首次安装仅按本机网卡精准下载所需固件并校验 SHA-256。
- **Windows Fluent 质感 & 一体化侧栏交互**：原生支持 **Mica / Mica Alt / Acrylic** 磨砂与云母背景（尊重系统透明与高对比度设置），支持跟随系统 / 深色 / 浅色一键切换、卡片圆角实时调节与自定义主题包；首页与设置合二为一，侧栏展开时自动靠边避让任务栏，带非线性过渡动效，并提供雷达 / 列表 / 网格与「完全模仿访达」视图。
- **富媒体系统通知**：接收图片直接出图、视频自动提取封面，B 站（含 `b23.tv`）与 YouTube 链接自动抓取标题与封面，在通知栏内即可一键接受、拒绝、打开或复制。

> 当前稳定版为 **v3.5.4**。直接覆盖安装即可保留设置、账号、历史记录和插件。旧版 WPF 客户端仍可从 [v3.2.0](https://github.com/zheznanohana/nekodrop/releases/tag/v3.2.0) 下载。

## [竞速榜](https://nekodrop.studiozhe.com/race/)

在插件商店单独安装「竞速」，选择保存位置并生成 1 GB 文件。选择已启用的协议和传输方向，回主页跑一次。成绩先留在本机，可保存 PNG 或选择上传，调优配置单独勾选。

## AI 助手 · MCP（[v3.5.0 稳定版](https://github.com/zheznanohana/nekodrop/releases/tag/v3.5.0)）

新安装默认勾选 **AI 助手 (MCP)**，首次启动以只读模式开启。点击侧栏闪电图标，把配置提示词复制给客户端。可以直接问：“iPhone 搜不到电脑，帮我看看卡在哪一步？”

- **诊断与修复**：查询服务日志分类和收发历史，从协议、网卡和传输事件查起，结合离线 Wiki 和仓库技能排查。读写分开授权。
- **测试与调优**：两台电脑双端对测，或用手机实测；比较网卡参数变化前后的速度，试验结束自动恢复。
- **调优配置**：按 KiB 试调七条传输路径的缓冲区，导出、导入或还原 `.nekotune`。通过商店或本地文件安装 [网卡实验包](../wiki/Experiments.md)，为匹配的网卡添加实验开关。
- **反馈与协作**：先分析卡在哪一步，生成带系统、驱动和协议原始字段的 Markdown 排障报告。可把报告发到 QQ 用户群；使用 GitHub 时，助手会查重并起草补充评论、问题反馈、网卡适配申请或修复 PR。

[![nekodrop AI 助手 · MCP 闭环架构：22 个本地原子工具将静态排障文档转化为感知诊断、对照调优与自动回滚闭环](../wiki/mcp-architecture.zh-CN.svg)](../wiki/MCP.md)

[连接 Codex、客户端配置、工具和测试流程 →](../wiki/MCP.md)

## 核心亮点

- **最高 74.6 MB/s 极速直连**：v3 原生 Rust AirDrop 引擎实测 846 MB 文件跑出 **74.6 MB/s**（较旧引擎快约 30%）；Intel AX201 双向 53 MB/s 且 0 丢包，MediaTek MT7922 飙至 **~48 MB/s**，Intel BE200（Wi-Fi 7）跨信道并发接收 25.8 MB/s、A-MPDU 发送达 **32 MB/s**（[实测数据](#速度)）。
- **单卡同时上网 + 纯用户态零门槛**：Intel 与 MediaTek（MT7902 / MT7925 / MT7922 / MT7920）支持**并发模式**，一张网卡同时连 Wi-Fi 上网与收发 AirDrop（默认沿用原网卡 MAC 地址，DHCP 与 MAC 过滤照常生效）。基于 UMDF 寄存器代理与 5 套用户态 C / C++ 无线电后端，**无需关闭 Secure Boot、无需开启 Windows 测试签名模式**，异常可一键退回 Windows 原厂 Wi-Fi。
- **顺手到像系统自带**：Windows 11 资源管理器一级右键「**用 nekodrop 发送**」、屏幕边缘悬浮拖放窗（拖文件 / 网页链接 / 网页图片发给单台或多台设备）、`Ctrl+V` 直接粘贴文件 / 截图 / 文字发送、默认发送设备、Windows 共享面板，以及按文件类型自动归类收件。
- **模块化插件商店 + AppContainer 沙箱**：AirDrop 之外的协议全部模块化按需启停；支持 [官方插件商店](https://github.com/zheznanohana/nekodrop-store)（ECDSA P-256 目录验签）与 `ui-bar` / `ui-menu` 前端扩展，第三方模块独立运行在 Windows **AppContainer 沙箱**中；界面内置 **9 种语言**即时切换。
- **高阶实验开关与省心运维**：Intel 并发模式可选开启 **Wi-Fi 6 (HE) 上网** 与 **数据面加速**（多线程下行实测 156–200 Mbps）；内置稳定版 / 预览版双通道自动更新（支持 GitHub 镜像与 SHA-256 校验）与服务看门狗，高风险实验特性全部默认关闭。

## 当前架构

`v3.3+` 已完成**「Rust + GPUI 客户端 → 统一 Rust 协议引擎与服务 → C / C++ 用户态无线电」**的全链路收束：

| 层级 | 组件 | 说明 |
|---|---|---|
| **桌面前端** | `nekodrop.exe`（Rust + GPUI） | GPU 加速渲染、Fluent 材质、雷达 / 列表 / 网格 / 访达视图、托盘与富通知 |
| **统一引擎与服务** | `nekodrop-engine.exe`（Rust） | 单一原生二进制按需承载 AirDrop、OPPO / 小米互传、Quick Share、LocalSend 与 `NekoDropService` |
| **独立隔离进程** | `nekodrop-huaweishare.exe` · `nekodrop-plugin-host.exe` | 华为分享因 GPL-3.0 许可独立编译；第三方插件运行在 Windows AppContainer 沙箱内 |
| **用户态无线电层** | 5 套 C / C++ 后端 + UMDF 代理 / WinUSB | 覆盖 Intel / MediaTek / Realtek（含 Wi-Fi 7 与 USB 网卡），固件首次安装按卡拉取 |

<sub>注：`app/` 下的 C# WPF 客户端仅为 `v3.2.x` 及更早版本保留参考，不再随新版安装包发布。</sub>

[![nekodrop 当前架构：Rust + GPUI 客户端、统一 Rust 协议引擎、Rust 系统服务与五个 C / C++ 用户态无线电后端](../architecture.zh-CN.svg)](../ARCHITECTURE.zh-CN.md)

[全景架构](../ARCHITECTURE.zh-CN.md) · [工作原理](../HOW-IT-WORKS.zh-CN.md)

## 速度

**v3 原生 Rust AirDrop 引擎**（`v3.0.0+`）：同一个 846 MB 文件、同一台 iPhone，旧引擎 57.3 MB/s，v3 实测 **74.6 MB/s**（快约 30%，另一次 68.8 MB/s）。

| 网卡 / 场景 | 实测速度 | 备注 |
|---|---|---|
| **Intel AX201**（HE80 + MTU 1500） | 发 **53.00 MB/s** · 收 **53.28 MB/s** | 846 MB 约 16 秒传完，Block Ack 99.85%，0 丢包 |
| **Intel AX211**（A-MPDU 修复后） | 发 **20–58 MB/s** | 社区实测（修复前 0.3–4 MB/s，见 [#133](../../../../pull/133)） |
| **MediaTek MT7922 / RZ616** | **~48 MB/s** | INFRA_AP HE80 + 256-token TX_FREE + A-MSDU（[#387](../../../../pull/387)） |
| **Realtek RTL8852BE**（按需） | 双向 **32–40 MB/s** | 单机实测（[#350](../../../../pull/350)） |
| **Intel BE200**（Wi-Fi 7） | 发 **~32 MB/s** · 跨信道并发收 **25.8 MB/s** | 并发全程 Wi-Fi 不掉线（[#439](../../../../pull/439)、[#528](../../../../pull/528)） |
| **Realtek RTL8922AE**（Wi-Fi 7，按需） | **22–33 MB/s** | Block Ack 提速后（[#256](../../../../pull/256)） |
| **Intel BE211**（Wi-Fi 7，Panther Lake） | 发峰值 **24.6 MB/s** · 收 **23.8 MB/s** | 持续发送 18 MB/s+（[#477](../../../../pull/477)） |
| **Realtek RTL8852CE** / **MT7902** | **~24.5 MB/s** / **~15 MB/s** | RTL8852CE 按需；MT7902 双向 A-MPDU 接收 |
| **Intel 并发模式 Wi-Fi 下行** | **156–200 Mbps** | 开启数据面加速（64 槽位 RX BA 重排 + 双异步 TAP） |

测试方法见 [docs/TESTING.md](../TESTING.md)。

## 支持的无线网卡

无需购买外置 USB 网卡，直接使用笔记本/主板自带 PCIe / CNVi 无线网卡。各型号按实机验证与实测表现分为五档等级：

| 等级 | 判定标准 |
|---|---|
| <img src="../badges/tier-diamond.png" alt="Diamond" height="24"> | 同时连 Wi-Fi（并发）+ 双向 AirDrop 稳定，且实测**收、发均达到 20 MB/s+**（附实测记录） |
| <img src="../badges/tier-platinum.png" alt="Platinum" height="24"> | 同时连 Wi-Fi（并发）+ 双向 AirDrop 稳定可用，且能正常归还 Windows Wi-Fi |
| <img src="../badges/tier-gold.png" alt="Gold" height="24"> | 按需模式下双向 AirDrop 稳定可用，且能正常归还 Windows Wi-Fi |
| <img src="../badges/tier-silver.png" alt="Silver" height="24"> | 真机已跑通双向 AirDrop，但仍有明显已知限制或仅单机初步验证 |
| <img src="../badges/tier-bronze.png" alt="Bronze" height="24"> | 驱动已内置并编译通过，或仅完成固件 / DMA 验证，尚未与苹果设备实测双向互传 |
| <img src="../badges/tier-unsupported.png" alt="Unsupported" height="24"> | 无上游固件或无开源用户态驱动路径 |

<!-- cards:begin -->
| 厂商 | 后端 | 型号 | 联网模式 | 支持等级 |
|---|---|---|---|---|
| **Intel** | `iwxradio` | AX201 · Qu/QuZ<br><sub>8086:02F0 8086:06F0 8086:34F0 8086:3DF0 8086:4DF0 8086:43F0 8086:A0F0</sub> | 同时 / 按需 | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"><br><sub>常见 CNVi 版本，勿与 SoF/HR2 混用。</sub> |
| **Intel** | `iwxradio` | AX200<br><sub>8086:2723</sub> | 同时 / 按需 | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"><br><sub>竞速榜同时模式双向均速均超过 20 MB/s。 TX / RX: 37.82 / 38.99 MB/s [#1](https://github.com/zheznanohana/nekodrop/issues/1) [#4](https://github.com/zheznanohana/nekodrop/issues/4)</sub> |
| **Intel** | `iwxradio` | AX210<br><sub>8086:2725</sub> | 同时 / 按需 | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>竞速榜合并 AX210 / AX211 / AX411，未单独归分。 [#14](https://github.com/zheznanohana/nekodrop/issues/14) [#18](https://github.com/zheznanohana/nekodrop/issues/18)</sub> |
| **Intel** | `iwxradio` | AX211 · So<br><sub>8086:7AF0 8086:7A70 8086:51F0 8086:51F1 8086:54F0 8086:7F70</sub> | 同时 / 按需 | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"><br><sub>普通 GF 射频；需核对子系统和射频。 [#9](https://github.com/zheznanohana/nekodrop/issues/9) [#133](https://github.com/zheznanohana/nekodrop/issues/133)</sub> |
| **Intel** | `iwxradio` | AX411 / Killer AX1690 · So<br><sub>8086:7AF0 8086:7A70 8086:51F0 8086:51F1 8086:54F0 8086:7F70</sub> | 同时 / 按需 | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>GF4 射频，勿按系列合并成绩升级。 [#7](https://github.com/zheznanohana/nekodrop/issues/7)</sub> |
| **Intel** | `iwxradio` | AX203 / AX211 · Arrow Lake<br><sub>8086:7740</sub> | 同时 / 按需 | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>HR / GF；FM 子系统见 BE201。 [#30](https://github.com/zheznanohana/nekodrop/issues/30)</sub> |
| **Intel** | `iwxradio` | AC 9560 / 9462 · Qu/QuZ<br><sub>8086:02F0 8086:06F0 8086:34F0 8086:3DF0 8086:4DF0 8086:43F0 8086:A0F0</sub> | 同时 / 按需 | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>仅对应受支持的 CNVi 平台，不含 A370 和 9DF0。</sub> |
| **Intel** | `iwxradio` | AX201 · SoF/HR2<br><sub>8086:7AF0 8086:7A70 · 00748086</sub> | 同时 / 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>仅 00748086。44 / 149 信道限宽；竞速榜缺接收。 TX / RX: 54.86 / — MB/s</sub> |
| **Intel** | `iwxradio` | AX211 · Ma<br><sub>8086:7E40</sub> | 同时 / 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>异信道速度需复测；#551、#552 尚未合入。 [#246](https://github.com/zheznanohana/nekodrop/issues/246) [#549](https://github.com/zheznanohana/nekodrop/issues/549) [#551](https://github.com/zheznanohana/nekodrop/issues/551) [#552](https://github.com/zheznanohana/nekodrop/issues/552)</sub> |
| **Intel** | `iwxradio` | AX211 · Bz / GF<br><sub>8086:A840 · 00908086 00948086 00988086 009C8086</sub> | 同时 / 按需 | <img src="../badges/tier-bronze.png" alt="Bronze" height="24"><br><sub>已内置，需补充该变体双向实机记录。 [#383](https://github.com/zheznanohana/nekodrop/issues/383)</sub> |
| **Intel** | `iwxradio` | AX211 · Panther Lake GF<br><sub>8086:E440 · 00948086</sub> | 同时 / 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>仅 GF 子系统；已有单机双向实测。 [#428](https://github.com/zheznanohana/nekodrop/issues/428)</sub> |
| **Intel** | `iwxradio` | BE200<br><sub>8086:272B</sub> | 同时 / 按需 🧪 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>并发已启用，需复测跨信道与启动恢复。 [#438](https://github.com/zheznanohana/nekodrop/issues/438) [#439](https://github.com/zheznanohana/nekodrop/issues/439) [#528](https://github.com/zheznanohana/nekodrop/issues/528) [#617](https://github.com/zheznanohana/nekodrop/issues/617)</sub> |
| **Intel** | `iwxradio` | BE201 · FM<br><sub>8086:A840 8086:7740</sub> | 同时 / 按需 🧪 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>A840 排除 AX211；7740 仅 00E0 / 00E4 / 00E8 / 00EC（8086）。 [#540](https://github.com/zheznanohana/nekodrop/issues/540) [#656](https://github.com/zheznanohana/nekodrop/issues/656)</sub> |
| **Intel** | `iwxradio` | BE211 · Panther Lake WH<br><sub>8086:E440</sub> | 同时 / 按需 🧪 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>不含 00948086。并发已合入，长时间稳定性待复测。 TX / RX: 14.85 / 6.02 MB/s [#477](https://github.com/zheznanohana/nekodrop/issues/477) [#558](https://github.com/zheznanohana/nekodrop/issues/558) [#572](https://github.com/zheznanohana/nekodrop/issues/572)</sub> |
| **MediaTek** | `mtkradio` | MT7922 / AMD RZ616<br><sub>14C3:7922 14C3:0616 0B48:7922</sub> | 同时 / 按需 (5 GHz) | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"><br><sub>部分系统报告归还异常，测试前备好原厂驱动。 [#387](https://github.com/zheznanohana/nekodrop/issues/387) [#529](https://github.com/zheznanohana/nekodrop/issues/529) [#620](https://github.com/zheznanohana/nekodrop/issues/620)</sub> |
| **MediaTek** | `mtradio` | MT7925 / AMD RZ717<br><sub>14C3:7925 14C3:0717</sub> | 同时 / 按需 (5 GHz) | <img src="../badges/tier-diamond.png" alt="Diamond" height="24"><br><sub>本次竞速来自 MT7925；钻石沿用历史实测，#547 尚未合入。 TX / RX: 40.25 / 14.85 MB/s [#547](https://github.com/zheznanohana/nekodrop/issues/547)</sub> |
| **MediaTek** | `mtradio` | MT7902<br><sub>14C3:7902</sub> | 同时 / 按需 (5 GHz) | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>并发仅限 5 GHz。 [#34](https://github.com/zheznanohana/nekodrop/issues/34) [#47](https://github.com/zheznanohana/nekodrop/issues/47)</sub> |
| **MediaTek** | `mtkradio` | MT7920<br><sub>14C3:7920</sub> | 同时 / 按需 (5 GHz) | <img src="../badges/tier-platinum.png" alt="Platinum" height="24"><br><sub>两台 Acer Nitro 双向实测，另有 5 GHz 并发与驱动归还记录。 [#490](https://github.com/zheznanohana/nekodrop/issues/490) [#505](https://github.com/zheznanohana/nekodrop/issues/505)</sub> |
| **MediaTek** | `mtkradio` | MT7921 / AMD RZ608<br><sub>14C3:7961 14C3:0608</sub> | 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>7961 实测发 41 / 收 49 MB/s；并发见 #644，尚未合入。 [#623](https://github.com/zheznanohana/nekodrop/issues/623) [#643](https://github.com/zheznanohana/nekodrop/issues/643) [#644](https://github.com/zheznanohana/nekodrop/issues/644)</sub> |
| **MediaTek** | `mtradio` | MT7927 / AMD RZ738<br><sub>14C3:7927 14C3:6639 14C3:0738</sub> | 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>实验性，单机双向。</sub> |
| **Realtek** | `devourer` | RTL8852CE<br><sub>10EC:C852</sub> | 按需 | <img src="../badges/tier-gold.png" alt="Gold" height="24"><br><sub>按需双向实测。</sub> |
| **Realtek** | `rtw89radio` | RTL8922AE<br><sub>10EC:8922</sub> | 按需 | <img src="../badges/tier-gold.png" alt="Gold" height="24"><br><sub>双向 22–33 MB/s；不含 892B。 [#256](https://github.com/zheznanohana/nekodrop/issues/256)</sub> |
| **Realtek** | `rtw89radio` | RTL8922AE-VS<br><sub>10EC:892B</sub> | 按需 | <img src="../badges/tier-bronze.png" alt="Bronze" height="24"><br><sub>独立硬件 ID，待补双向与还卡实测。 [#533](https://github.com/zheznanohana/nekodrop/issues/533) [#534](https://github.com/zheznanohana/nekodrop/issues/534)</sub> |
| **Realtek** | `devourer` | RTL8852BE<br><sub>10EC:B852</sub> | 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>B852 单机双向 32–40 MB/s；B85B 待复核。</sub> |
| **Realtek** | `devourer` | RTL8852BE · B85B<br><sub>10EC:B85B</sub> | 按需 | <img src="../badges/tier-bronze.png" alt="Bronze" height="24"><br><sub>已内置，需独立验证 B85B。</sub> |
| **Realtek** | `devourer` | RTL8822CE<br><sub>10EC:C822</sub> | 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>单机双向，仍需更多样本。</sub> |
| **Realtek** | `devourer` | RTL8821CE<br><sub>10EC:C821</sub> | 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>Mac 双向已验证，3.5.0 正式版复测通过。 [#565](https://github.com/zheznanohana/nekodrop/issues/565)</sub> |
| **Realtek** | `devourer` | RTL8832CU / RTL8852CU · USB<br><sub>2357:0150</sub> | 按需 · USB | <img src="../badges/tier-gold.png" alt="Gold" height="24"><br><sub>TP-Link，200 MB 双向实测。 [#531](https://github.com/zheznanohana/nekodrop/issues/531)</sub> |
| **Realtek** | `devourer` | RTL8821CU · USB<br><sub>0BDA:C820 · MI_02</sub> | 按需 · USB | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>仅 MI_02；须禁用内置 MI_00 蓝牙，并搭配支持 BLE 外设角色的外置蓝牙。 [#525](https://github.com/zheznanohana/nekodrop/issues/525) [#599](https://github.com/zheznanohana/nekodrop/issues/599)</sub> |
| **Realtek** | `devourer` | RTL8811CU · USB<br><sub>0BDA:C811</sub> | 按需 · USB | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>单 Wi-Fi 接口，已有照片双向实测；大文件待测。 [#614](https://github.com/zheznanohana/nekodrop/issues/614)</sub> |
| **Intel** | `iwmradio` | AC 9560 · Jefferson Peak<br><sub>8086:A370</sub> | 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>实验性按需，社区有双向记录，仅 A370。 [#653](https://github.com/zheznanohana/nekodrop/issues/653) [#659](https://github.com/zheznanohana/nekodrop/issues/659)</sub> |
| **Qualcomm** | `qcaradio` | WCN7850 · FastConnect 7800<br><sub>17CB:1107 · E0F7105B</sub> | 按需 | <img src="../badges/tier-silver.png" alt="Silver" height="24"><br><sub>仅自动接管已验证的 E0F7105B（BDF：bus=pci,vendor=17cb,device=1107,subsystem-vendor=105b,subsystem-device=e0f7,qmi-chip-id=2,qmi-board-id=255）；单机双向实测（收 23.1 / 发 30.8 MiB/s）及 qcwlan 归还。 [#670](https://github.com/zheznanohana/nekodrop/issues/670)</sub> |

**[网卡等级与实测依据 ↗](https://nekodrop.studiozhe.com/cards/?lang=zh-CN)** · 已适配 / 适配中 / 暂未适配 · 2026-12-22

TX / RX 为竞速榜 AirDrop 同时模式各方向最高累计均速，非峰值；— 表示暂无记录。合并型号不拆分。 [Race](https://nekodrop.studiozhe.com/race/) · [Card Lab](../CARD-LAB.md)
<!-- cards:end -->

> **USB 网卡（实验性）**：Realtek RTL8832CU（USB，`2357:0150`）经 WinUSB 绑定后由 `nekodrop-radio-rtl.exe --usb 2357:0150` 驱动，仅按需接管：绑定与接管需管理员权限，AirDrop 期间该卡不上网，传完交还 Realtek / TP-Link 原厂驱动；断电重插后若停在驱动光盘模式，取卡时自动切回网卡模式。已与 iPhone 实测双向 AirDrop（PC→iPhone 峰值约 7.6 MB/s、iPhone→PC 约 20 MB/s），按需双向稳定、传完正常交还 Wi-Fi，定 Gold。另有 **Realtek RTL8821CU（USB，`0BDA:C820`）**，见下方注意。

> **RTL8821CU 注意**：使用前**必须禁用内置 `MI_00` 蓝牙**，并搭配**支持 LE 外设角色的外置 BLE 适配器**。启用 Realtek 蓝牙驱动后 radio 会停在 `polling FW boot`，且内置蓝牙不支持 LE 外设角色；否则可能“装得上但扫不到设备”。仅按需接管（5 GHz 40 MHz HT MCS7/40、2.4 GHz 20 MHz），实测约 1.5–2.9 MB/s，仍为实验性。

> **晋级与降级**：任一型号在提交对应标准的真机诊断报告与测速记录后即可晋级（Bronze → Silver → Gold → Platinum → Diamond）；若出现严重回归且长期无人维护，将降回对应等级。
> 未列出的无线网卡暂不支持 AWDL。完整 PCI ID、固件版本与适配新网卡指南见 **[网卡兼容性](../COMPATIBILITY.zh-CN.md)** · **[网卡状态与适配新网卡](../CARDS.zh-CN.md)**。

## 自助适配网卡

如果你的网卡不在兼容列表里，可以用仓库自带的 [**`add-wifi-card` 技能**](../../.agents/skills/add-wifi-card/SKILL.md)，或者直接交给开源的 [**`wifi-card-adapter` agent**](../../.claude/agents/wifi-card-adapter.md)。

- **技能**是适配方法：识别芯片和板卡版本，判断能否复用现有后端或需要移植哪些部分，然后构建、验证双向 AirDrop 和恢复 Windows Wi-Fi。它按阶段走：点亮（按需模式）→ 提速（Block Ack / A-MPDU，[如何判断瓶颈在空口还是上游](../../.agents/skills/add-wifi-card/references/throughput.md)）→ 同时连 Wi-Fi → 睡眠、扫描、停止和交还网卡的稳定性。还附带[和网卡主人远程实测的流程](../../.agents/skills/add-wifi-card/references/field-testing.md)。
- **agent** 按这个技能从头做到尾：读硬件 ID 或 issue，先评估再改代码，跑离线自测，最后给出改动说明和一份给网卡主人的测试步骤。它不会在你的电脑上装驱动或启动 radio，除非你明确要求并确认这台就是测试机。

1. 克隆源码，在编程助手中打开 `nekodrop` 仓库根目录。技能随源码提供，无需单独安装。

   ```powershell
   git clone https://github.com/zheznanohana/nekodrop.git
   cd nekodrop
   ```

2. 在 **设备管理器 → 网络适配器 → 网卡属性 → 详细信息 → 硬件 ID** 复制第一条完整 ID，并准备 Windows 版本。也可以用[诊断报告](../SUPPORT.zh-CN.md#反馈问题诊断报告)获取信息。
3. 在 Claude Code 中说「用 wifi-card-adapter 适配我的网卡」交给 agent，或调用 `/add-wifi-card` 自己一步步来；在 Codex 中调用 `$add-wifi-card`。其他助手可以直接读取 [`.agents/skills/add-wifi-card/SKILL.md`](../../.agents/skills/add-wifi-card/SKILL.md)，也可以手动按文档操作。
4. 不想自己动手？用 [**适配新网卡** issue 模板](../../../../issues/new?template=new_card.yml)提交硬件 ID 和诊断报告，愿意测试版本的话也请勾选。

> 请用 `add-wifi-card` 评估并适配我的网卡。硬件 ID 是 `<完整硬件 ID>`，系统是 `<Windows 版本和内部版本号>`。请先判断能否复用现有后端，并以按需模式验证双向 AirDrop 为目标。

实际可用范围以目标网卡的 Windows 实机结果为准。新的芯片、总线或固件接口可能需要单独移植。如需自购网卡参与社区适配，可查看 **[硬件适配补贴计划与收支记录](../SPONSOR.zh-CN.md)** 申请硬件补贴。

## 安装与回退

> [!WARNING]
> **免责声明**：安装和使用 nekodrop 涉及替换或接管无线网卡驱动及系统网络组件，存在导致 Wi-Fi 异常、驱动冲突或其他系统问题的风险。**强烈建议在安装或升级前先创建 Windows 系统还原点**（开始菜单搜索「创建还原点」→ 为系统盘启用保护 → 点击「创建」），并妥善备份重要数据。本软件按「现状」提供，不作任何明示或暗示担保，使用风险与损失需自行承担。

1. 确认环境：**Windows 10 2004+ / Windows 11 x64**、受支持的无线网卡、打开蓝牙。
2. 从 **[Releases](../../../../releases/latest)** 或官方主页 **[nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/)** 下载 `nekodrop-<版本>-setup.exe` 并运行（`v3.3+` 安装包仅约 **19 MB**，首次安装会按本机网卡联网拉取对应 Wi-Fi 固件并校验 SHA-256；安装包由 SignPath 签名，目前用的还是测试证书，见[代码签名政策](../CODE-SIGNING.md)；若 Windows SmartScreen 弹出提示，点击「更多信息 → 仍要运行」即可；所有二进制均由本开源仓库构建，详见[隐私说明](../PRIVACY.md)）。
3. 点击系统托盘里的紫色小猫，打开 **允许接收**；iPhone 隔空投送设为 **所有人（10 分钟）**（或登录 Apple ID 开启「仅限联系人」）。
4. 如需使用 **OPPO 互传**、**小米互传**、**Quick Share**、**华为分享**、**LocalSend** 或 **跨生态中继**，在 **设置 → 互传与中继** 中按需开启即可。（预览版 2.7.4 起全新安装只带 AirDrop，先在 **设置 → 插件** 里打开对应模块；升级的用户原有功能都保留。）

**出问题了一键恢复**：开始菜单 → **nekodrop - restore Windows Wi-Fi**，网卡立即交还 Windows 原厂驱动。更多排查见 [常见问题](../SUPPORT.zh-CN.md)。

## 界面截图

<table>
  <tr>
    <td align="center"><img src="../screenshots/gpui-home.png" width="295" alt="全新 Rust + GPUI 主面板：雷达、拖拽与最近记录"><br><sub>全新 GPUI 主面板：Fluent 磨砂 + 雷达与拖拽收发</sub></td>
    <td align="center"><img src="../screenshots/gpui-settings.png" width="460" alt="全新 Rust + GPUI 一体化侧栏设置页"><br><sub>一体化侧栏展开：云母背景、主题色与卡片圆角实时调节</sub></td>
  </tr>
</table>

更多截图和全部功能说明：[使用指南](../USAGE.zh-CN.md)。

## 文档

| 文档 | 内容 |
|---|---|
| [使用指南](../USAGE.zh-CN.md) | 全部功能、安装细节、联网方式、Wi-Fi 加密、仅限联系人、OPPO 互传 / LocalSend / 中继、更新与卸载 |
| [常见问题](../SUPPORT.zh-CN.md) | 常见故障排查、一键回退、生成脱敏诊断报告 |
| [网卡兼容性](../COMPATIBILITY.zh-CN.md) · [网卡状态](../CARDS.zh-CN.md) | 全部 PCI ID、固件、单卡说明与适配新网卡指南 |
| [可发送文件类型](../FILE-TYPES.zh-CN.md) | 文件/文件夹发送规则与限制说明 |
| [全景架构](../ARCHITECTURE.zh-CN.md) · [工作原理](../HOW-IT-WORKS.zh-CN.md) | Rust 架构图、底层原理、开发进度与从源码构建 |
| [致谢与代码来源](../CREDITS.zh-CN.md) | 贡献者名单、上游开源代码来源与许可证 |
| [硬件适配补贴计划与收支记录](../SPONSOR.zh-CN.md) | 社区网卡适配补贴规则、申请流程与收支明细 |
| [模块制作指南](../MODULE-GUIDE.md) · [模块规范](../PLUGINS.md) | 自己写模块、权限和设置、上架插件商店 |
| [隐私说明](../PRIVACY.md) | nekodrop 会连接哪些地址、发送什么数据 |
| [代码签名政策](../CODE-SIGNING.md) | 安装包由谁签名、谁批准，目前的证书状态 |
| [更新日志](../../CHANGELOG.md) | 稳定版与预览版完整变更记录 |

## 交流群

欢迎加入 nekodrop 用户 QQ 群交流和反馈真机测试结果：**1137780084**

社区友链：[LINUX DO](https://linux.do/)。

## 贡献者

[@ZyphrZero](https://github.com/ZyphrZero) 在 AX201 SoF/HR2 实机上验证了双向 AirDrop、不同带宽和联网模式，见[测试记录](../AX201-SOF.md)。

感谢 [@BaiBaiAi](https://github.com/BaiBaiAi)、[@XXD051030](https://github.com/XXD051030)、[@GGBond-cer](https://github.com/GGBond-cer)、[@DaiJiequn](https://github.com/DaiJiequn)、[@sh17632](https://github.com/sh17632)、[@YiHoooong](https://github.com/YiHoooong)、[@Yanlyn](https://github.com/Yanlyn)、[@lincoo2019](https://github.com/lincoo2019)、[@CarzyBilly](https://github.com/CarzyBilly)、[@Aobing-code](https://github.com/Aobing-code)、[@Futaoj](https://github.com/Futaoj)、[@Benson5650](https://github.com/Benson5650)、[@FaithAluten](https://github.com/FaithAluten)、[@CaoLiang114](https://github.com/CaoLiang114)、[@LiGonghao3](https://github.com/LiGonghao3)、[@Zhanyuanium](https://github.com/Zhanyuanium)、[@fysdm](https://github.com/fysdm)、[@xiaohei2333](https://github.com/xiaohei2333)、[@dddd-zdf](https://github.com/dddd-zdf)、[@xiaoyueRX](https://github.com/xiaoyueRX)、[@GUOLTAI](https://github.com/GUOLTAI)、[@leod86](https://github.com/leod86)、[@jebhi](https://github.com/jebhi)、[@Ptnan7](https://github.com/Ptnan7)、[@pedestrian139](https://github.com/pedestrian139)、[@mitang-tal](https://github.com/mitang-tal)、[@Kaleidoscope-C](https://github.com/Kaleidoscope-C)、[@Valtarean](https://github.com/Valtarean)、[@projecthorizon993](https://github.com/projecthorizon993)、[@luna-kaze](https://github.com/luna-kaze)、[@charleszhang309](https://github.com/charleszhang309)、[@RayrenSX](https://github.com/RayrenSX)、[@konik-yt](https://github.com/konik-yt)、[@mihomoQ](https://github.com/mihomoQ)、[@eitelkeit0708](https://github.com/eitelkeit0708)、[@cute-aaa](https://github.com/cute-aaa)、[@TakeruF](https://github.com/TakeruF)、[@Anira-Dev](https://github.com/Anira-Dev)、[@zero1025](https://github.com/zero1025)、[@Windyskr](https://github.com/Windyskr)、[@Shigz007](https://github.com/Shigz007)、[@puppywang](https://github.com/puppywang)、[@yiming564](https://github.com/yiming564)、[@imReker](https://github.com/imReker)、[@nyako-cake](https://github.com/nyako-cake)、[@J1mmyLau](https://github.com/J1mmyLau)，以及所有提交真机日志和测试反馈的朋友。详细贡献见 [致谢](../CREDITS.zh-CN.md#贡献者)。

界面翻译（繁体中文、日语、韩语、法语、西班牙语、俄语、乌克兰语）在 [Crowdin](https://crowdin.com/project/nekodrop) 上协作，新文案先由 AI 补齐、标为待审核，欢迎熟悉当地用语的朋友直接在网页上校对和改译。

欢迎在 [Issues](../../../../issues) 反馈问题，提交时请附上[诊断报告](../SUPPORT.zh-CN.md#反馈问题诊断报告)。

## 赞助

赞助将优先用于补贴社区贡献者自购无线网卡进行适配开发与真机测试，收支明细与申请规则公开在 **[硬件适配补贴计划与收支记录](../SPONSOR.zh-CN.md)**。

<a href="https://afdian.com/a/nanohana"><img alt="爱发电" src="https://img.shields.io/badge/%E7%88%B1%E5%8F%91%E7%94%B5-nanohana-946ce6?style=for-the-badge"></a>
<a href="https://buymeacoffee.com/nanohana"><img alt="Buy Me a Coffee" src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-nanohana-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black"></a>

## 代码签名政策 / Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

- **提交者 / Committers**：[@zheznanohana](https://github.com/zheznanohana)、[@Futaoj](https://github.com/Futaoj)
- **审核与签名批准 / Reviewer and approver**：[@zheznanohana](https://github.com/zheznanohana)
- **隐私政策 / Privacy policy**：[docs/PRIVACY.md](../PRIVACY.md)

目前发布版用的是测试证书，正式证书签发后切换。完整内容见[代码签名政策](../CODE-SIGNING.md)。

## 许可

**GPL-2.0**（[LICENSE](../../LICENSE)）。桌面端适用 [GPUI 链接例外](../GPUI.md#gplv2-linking-exception)，[第三方组件](../CREDITS.zh-CN.md#许可)保留各自的许可证。

### 免责声明

- **独立项目与商标声明**：nekodrop 是独立开源项目，与 Apple、Microsoft、Google、华为、小米、OPPO、vivo、荣耀、Intel、MediaTek、Realtek 及任何设备或芯片厂商无任何隶属、合作或官方认可关系。AirDrop、iPhone、iPad、Mac 为 Apple Inc. 的注册商标；Windows 为 Microsoft Corporation 的商标；Intel 为 Intel Corporation 的商标；Quick Share、华为分享（Huawei Share）、小米互传（Xiaomi Share）、LocalSend 等名称及标识均归各自权利人所有，此处仅作兼容性说明。
- **互操作研究与合规使用**：本项目仅基于公开开源驱动、公开协议文档与跨生态互操作性研究构建，不包含任何受保密协议（NDA）约束的厂商专有源码或内部资料。使用者应自行遵守所在地无线电管理、网络安全及相关法律法规。
- **可选账号、插件与分发渠道边界**：「仅限联系人」等可选登录功能完全由用户自愿启用并在本地直连官方服务，本项目不收集、不存储、不中转任何账号凭据或传输文件；第三方插件、主题以及任何非本仓库 [GitHub Releases](https://github.com/zheznanohana/nekodrop/releases) 或官方主页 [nekodrop.studiozhe.com](https://nekodrop.studiozhe.com/) 分发的安装包均由各自发布者独立负责，与本项目无关。
- **无担保与风险自担**：nekodrop 运行时会通过用户态代理临时接管无线网卡，属于实验性软件，依据 GPL-2.0 按「原样（AS IS）」提供，不提供任何明示或暗示担保。因安装、使用或卸载本软件引发的网络中断、系统异常、数据丢失或兼容性风险均由使用者自行承担。

## GitHub 贡献者

<a href="https://github.com/zheznanohana/nekodrop/graphs/contributors">
  <img alt="nekodrop · GitHub 贡献者" src="https://contrib.rocks/image?repo=zheznanohana/nekodrop&amp;columns=21&amp;max=500" width="100%" />
</a>

## Star 趋势

<a href="https://star-history.com/#zheznanohana/nekodrop&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=zheznanohana/nekodrop&type=Date" />
  </picture>
</a>
