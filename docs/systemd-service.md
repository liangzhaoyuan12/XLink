# XLink systemd 服务配置指南

## 前提条件

- XLink 已编译为 release 二进制文件
- 系统使用 systemd 作为 init 系统（Ubuntu/Debian/Fedora/Arch 等主流发行版均默认使用）

## 服务文件

创建文件 `/etc/systemd/system/xlink.service`，内容如下：

```ini
[Unit]
Description=XLink Xbox Streaming Client
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
WorkingDirectory=/opt/xlink
ExecStart=/opt/xlink/XLink
Restart=on-failure
RestartSec=5
Environment=RUST_LOG=info,XLink=debug

[Install]
WantedBy=multi-user.target
```

### 字段说明

| 字段 | 说明 |
|------|------|
| `After=network-online.target` | 等待网络就绪后才启动，因为 XLink 依赖 Xbox 在线服务 |
| `WorkingDirectory` | 工作目录，改为你的 XLink 实际安装路径 |
| `ExecStart` | XLink 二进制文件的绝对路径 |
| `Restart=on-failure` | 进程异常退出时自动重启 |
| `RestartSec=5` | 重启间隔 5 秒 |
| `Environment=RUST_LOG=info,XLink=debug` | 日志级别：全局 info，XLink 模块 debug |

### 日志级别说明

```
# 仅错误
Environment=RUST_LOG=error

# 默认：全局 info，XLink 模块 debug（推荐日常使用）
Environment=RUST_LOG=info,XLink=debug

# 调试模式：全部 debug
Environment=RUST_LOG=debug

# 最详细：全部 trace
Environment=RUST_LOG=trace
```

## 部署步骤

```bash
# 1. 将编译好的二进制放到安装目录
sudo mkdir -p /opt/xlink
sudo cp target/release/XLink /opt/xlink/
sudo chmod +x /opt/xlink/XLink

# 如果有 static 目录，也一并复制
sudo cp -r static /opt/xlink/

# 2. 创建 service 文件
sudo nano /etc/systemd/system/xlink.service
# 粘贴上面的内容，修改 WorkingDirectory 和 ExecStart 为实际路径

# 3. 重载 systemd 配置
sudo systemctl daemon-reload

# 4. 设置开机自启
sudo systemctl enable xlink

# 5. 启动服务
sudo systemctl start xlink
```

## 常用命令

```bash
# 查看服务状态
sudo systemctl status xlink

# 实时查看日志
sudo journalctl -u xlink -f

# 查看今天的日志
sudo journalctl -u xlink --since today

# 查看最近 100 条日志
sudo journalctl -u xlink -n 100

# 按时间段查看
sudo journalctl -u xlink --since "2024-01-01" --until "2024-01-02"

# 按日志级别筛选
sudo journalctl -u xlink -p err    # 仅错误
sudo journalctl -u xlink -p warning # 警告及以上

# 重启服务
sudo systemctl restart xlink

# 停止服务
sudo systemctl stop xlink

# 取消开机自启
sudo systemctl disable xlink
```

## 目录结构

部署后的安装目录应如下所示：

```
/opt/xlink/
├── XLink              # 二进制文件
├── static/            # 前端页面
│   ├── index.html
│   ├── console/
│   ├── setting/
│   └── sisu-login/
├── data/              # 数据库（自动创建）
│   └── app.db
└── sdp/               # SDP 文件（自动创建）
    ├── AudioSDP.sdp
    └── VideoSDP.sdp
```

注意：`data/` 和 `sdp/` 目录由程序运行时自动创建，不需要手动创建。
