# XLink - Xbox 云游戏串流客户端

XLink 是一个基于 Rust 开发的 Xbox 云游戏串流客户端，允许用户通过本地网络将 Xbox 游戏串流到其他设备上进行游玩。

主要是为了串流第三方手柄

## ✨ 功能特性

- ✅ Xbox 账户登录认证
- ✅ 主机列表获取与选择
- ✅ 游戏串流会话建立
- ✅ 手柄控制和输入处理
- ✅ 音频数据传输
- ✅ 手柄马达震动支持
- ✅ 手柄扳机震动支持（注：由于 Linux 内核限制，当前不可用）
- ✅ 设置音频和视频是否开启(默认视频处于关闭状态)
- ✅ 可设置手柄的x轴和y轴的翻转
- ✅ systemd 服务管理
- ✅ 日志输出到 journald

## 📋 当前状态

- 视频串流功能默认关闭（存在码率过低问题待解决）
- 音频和手柄数据传输功能正常

## 🚀 快速开始

### 前置要求

- Rust 工具链（最新稳定版）
- `ffmpeg`
- 可用的 Xbox 账户
- 本地网络中的 Xbox 主机

### 安装方式

#### 方式一：deb 包安装（Debian/Ubuntu）

```bash
sudo dpkg -i xlink_0.1.0_amd64.deb
```

#### 方式二：rpm 包安装（Fedora/RHEL）

```bash
sudo rpm -i xlink-0.1.0-1.x86_64.rpm
```

#### 方式三：Arch 安装

```bash
sudo pacman -U xlink-0.1.0-1-x86_64.pkg.tar.zst
```

#### 方式四：通用安装（tar.gz）

```bash
sudo cp xlink /usr/local/bin/
sudo cp -r static /usr/local/share/xlink/
sudo cp xlink.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable xlink
```

### 从源码构建

```bash
git clone <repository-url>
cd xlink
cargo build --release
```

## 🔧 服务管理

### 启动/停止/重启

```bash
# 启动
sudo systemctl start xlink

# 停止
sudo systemctl stop xlink

# 重启
sudo systemctl restart xlink

# 开机自启
sudo systemctl enable xlink

# 取消开机自启
sudo systemctl disable xlink
```

### 查看状态

```bash
sudo systemctl status xlink
```

### 查看日志

```bash
# 实时查看日志
sudo journalctl -u xlink -f

# 查看最近 50 行日志
sudo journalctl -u xlink -n 50

# 查看今天的日志
sudo journalctl -u xlink --since today

# 查看特定时间段的日志
sudo journalctl -u xlink --since "2026-09-04 00:00:00" --until "2026-09-04 12:00:00"
```

## 🎮 使用流程

1. 启动服务：`sudo systemctl start xlink`
2. 打开浏览器访问 `http://localhost:3200`
3. 点击"登录微软账号"，浏览器会跳转到微软登录页面
4. 在浏览器中按 **F12** 打开开发者工具，切换到 **"网络"** 标签页
5. 在微软登录页面完成登录
6. 登录完成后，在网络请求列表中找到一个 **标红的出错请求**
7. 点击该请求，在 **"标头"** 标签页中找到 **"请求网址"** 一栏，会看到以 `ms-xal-` 开头的完整地址
8. 复制该地址，粘贴到页面的 **"手动输入跳转地址"** 框中，点击确定
9. 选择要连接的主机，开始串流游戏

## 🔧 配置

- 默认访问端口：3200
- 视频串流：默认禁用（需手动开启）
- 音频传输：默认启用
- 手柄输入：默认启用

## 🛠 技术栈

- **语言**: Rust
- **多媒体处理**: FFmpeg
- **网络通信**: WebRTC 协议
- **身份验证**: Xbox Live 认证流程
- **HTTP 框架**: Axum
- **日志系统**: tracing + journald

## 📝 打包

```bash
# 打所有格式
./build.sh all

# 单独打包
./build.sh deb       # Debian/Ubuntu
./build.sh rpm       # Fedora/RHEL
./build.sh arch      # Arch Linux
./build.sh tarball   # 通用 tar.gz
```

打包脚本自动检测当前系统架构，无需手动指定。

## ❓ 常见问题

### Q: 为什么视频串流默认关闭？
A: 当前版本存在视频码率过低的问题，尚未解决，因此默认禁用视频功能。

### Q: 手柄震动功能为什么不可用？
A: 由于 Linux 内核限制，手柄马达震动和扳机震动功能目前无法正常工作。

### Q: 如何查看后端日志？
A: 使用 `sudo journalctl -u xlink -f` 实时查看日志。

## 📝 开发计划（具体时间待定）

- [ ] 支持自定义端口（默认 3200）
- [ ] 封装成 docker 镜像

## 🤝 贡献指南

欢迎提交 Issue 和 Pull Request 来帮助改进项目！

## 📄 许可证

本项目采用 MIT 许可证 - 详见 LICENSE 文件。

---

**注意**: 本项目为第三方开发工具，与 Microsoft 官方无关联。使用前请确保遵守 Xbox 服务条款。

本项目仅供学习交流使用，请勿用于非法用途。
