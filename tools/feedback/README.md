# NekoDrop 反馈 CLI / MCP

在[维护者看板](https://nekodrop.studiozhe.com/feedback/admin/)用白名单 GitHub 账号登录，展开「本机 CLI / MCP」，下载 cli.mjs 和个人密钥文件。密钥只读，有效期七天。重新签发或撤销后，旧文件失效。把文件保存在本人可读的本机私人目录，不上传给 AI，不放进项目仓库。

Node.js 24 示例（在下载目录）：

```powershell
node cli.mjs --key-file "./nekodrop-feedback.key.json" list
node cli.mjs --key-file "./nekodrop-feedback.key.json" list working
node cli.mjs --key-file "./nekodrop-feedback.key.json" detail <反馈编号>
```

本机 MCP 使用 stdio。把示例路径替换为两个实际文件的绝对路径，无需在配置里写明文密钥：

```json
{
  "mcpServers": {
    "nekodrop-feedback": {
      "command": "node",
      "args": ["C:/private/cli.mjs", "--key-file", "C:/private/nekodrop-feedback.key.json"]
    }
  }
}
```

也可设置 NEKODROP_FEEDBACK_KEY_FILE 为绝对路径。读取优先级：--key-file、NEKODROP_FEEDBACK_KEY_FILE、旧版 NEKODROP_FEEDBACK_TOKEN、用户主目录下的 .nekodrop/feedback-key.json。密钥文件是明文凭证，持有人可读取反馈。工具不会把密钥传给模型；调用者能读取查询返回的反馈和诊断记录。
