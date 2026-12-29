# LinkTower

[![Build & Release](https://github.com/ERDF59/LinkTower/actions/workflows/build-release.yml/badge.svg)](https://github.com/ERDF59/LinkTower/actions/workflows/build-release.yml)
[![Latest Release](https://img.shields.io/github/v/release/ERDF59/LinkTower?include_prereleases&label=Release)](https://github.com/ERDF59/LinkTower/releases)

**LinkTower** 是一款零 WebView 的原生跨平台 **5G-A CPE 路由器控制台**，采用 **Rust 跨平台核心**（`linktower-core`）驱动，提供 **Android（Kotlin Jetpack Compose · Material 3）** 与 **iOS（SwiftUI 16+）** 双端原生客户端。

---

## 实机预览图

> 以下截图均已移除手机状态栏、底部手势栏、个人设备备注与小区 PCI 等隐私信息。

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/01-dashboard.png" width="240" alt="看板总览" /><br /><b>看板总览</b></td>
    <td align="center"><img src="docs/screenshots/02-rf-telemetry.png" width="240" alt="5G 射频工程参数" /><br /><b>5G 射频工程参数</b></td>
    <td align="center"><img src="docs/screenshots/03-radio-workshop.png" width="240" alt="射频工坊" /><br /><b>射频工坊</b></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/04-ca-control.png" width="240" alt="载波聚合控制" /><br /><b>载波聚合控制</b></td>
    <td align="center"><img src="docs/screenshots/05-band-roles.png" width="240" alt="主/辅载波权限 (P / S)" /><br /><b>主/辅载波权限 (P / S)</b></td>
    <td align="center"><img src="docs/screenshots/06-tx-power.png" width="240" alt="发射功率与多小区锁定" /><br /><b>发射功率与多小区锁定</b></td>
  </tr>
</table>

---

## 核心特性

- **零 WebView 原生架构**：协议解析、加密、短信 PDU 解码、信号评分与状态机全部在 Rust 中完成（Android 走 JNI `liblinktower_core.so`，iOS 走 C-FFI `liblinktower_core.a`）。
- **多方式直连登录**：支持 **IPv4**、**IPv6**、**Tailscale**、**DDNS / 域名** 与 **自定义端口**，自动探测设备类型。
- **自适应优雅界面**：Material 3 × Soft-OS 卡片设计，支持浅色 / 深色 / 跟随系统（Android 12+ 支持 Material You 动态取色）。
- **本机加密存储**：Android 使用 Keystore AES-256-GCM 加密凭证，iOS 使用 Keychain 存储，不上传任何云端服务器。

---

## 设备支持矩阵

| 功能模块 | ZLT X300 GT | SoftBank Air6 (`cmodem`) | FiberHome 烽火 CPE |
| --- | :---: | :---: | :---: |
| 连接协议 | `/cgi-bin/http.cgi` JSON UUID | OpenWrt / LuCI `cmodem` + `/ubus/` | `upstream_local.js`（纯 Rust AES-128-CBC） |
| 信号与多载波（RSRP/SINR/CA） | ✅ | ✅（含 `PUSCH/PUCCH`、`MIMO`、`MCS`、`QAM`、`CQI`） | ✅ |
| 实时网速与流量统计 | ✅ | ✅（含每日/月流量） | ✅（XML 合并） |
| 驻网模式 / 锁频段 / 锁小区 | ✅（128-bit 掩码 + 扫网 + 天线） | ✅（含多小区锁定） | 只读邻区 |
| 载波聚合开关 & P/S 主辅权限 | 5G/4G CA 开关 | ✅（LTE/NR CA、DL 1–4CC、UL 1–2CC、P/S 权限） | — |
| CFUN / 自动回退 / 发射功率 | — | ✅ | — |
| Wi-Fi 管理与在线设备 | 2.4G / 5G / 6G | 2.4G / 5G（及固件支持的 6G）+ IPv6 租约 | 2.4G / 5G |
| 短信收发 / 验证码提取 / 已读 | ✅ | ✅（含 SIM/ME/MT 存储、转发、Server 酱、SMTP） | ✅（读取/发送/已读） |
| SIM / eSIM 管理 | ✅ | — | — |
| 网络高级配置（DHCP/DNS/直通/DMZ） | ✅ | LAN/WAN IPv4/IPv6、APN 展示 | — |
| AT 指令台 / 定时任务 / 重启 | AT、Ping、定时重启、FOTA | AT、Cron 定时任务、USB 模式、IMEI、OTA | 重启 |

---

## 目录结构

| 路径 | 说明 |
| --- | --- |
| `rust-core/` | 纯 Rust 协议引擎、加解密、PDU 解码、Android JNI 与 iOS C-FFI 桥接层 |
| `linktower/` | Android 原生 Jetpack Compose 应用（`com.linktower.cpe`） |
| `ios/` | iOS 16+ 原生 SwiftUI 应用（XcodeGen `project.yml`，复用 `rust-core`） |
| `app/` | 旧版 WebView 工程（保留作协议参考） |
| `docs/screenshots/` | README 展示用脱敏实机预览图 |
| `.github/workflows/build-release.yml` | GitHub Actions 自动编译与发布 APK / IPA 工作流 |

---

## 本地构建

### 环境要求
- JDK 21、Android SDK Platform 37、NDK `28.2.13676358`
- Rust stable（以及 Android 4 架构目标：`aarch64-linux-android`、`armv7-linux-androideabi`、`x86_64-linux-android`、`i686-linux-android`）
- iOS 构建需 macOS + Xcode + XcodeGen + Rust `aarch64-apple-ios` 目标

### Android 构建
```powershell
# 1. 运行 Rust 单元测试
cd rust-core
cargo test --lib

# 2. 编译 4 架构 Rust 动态库
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -t x86 -o ..\linktower\src\main\jniLibs build --release

# 3. 编译 Debug / 正式 Release APK 与 Lint 检查
cd ..
.\gradlew.bat :linktower:assembleDebug :linktower:lintDebug
# 若根目录存在 keystore.properties，将自动产出已签名的正式包
.\gradlew.bat :linktower:assembleRelease
```

### iOS 构建（macOS）
```bash
cd rust-core
cargo build --release --target aarch64-apple-ios

cd ../ios
xcodegen generate
open LinkTower.xcodeproj
```

---

## GitHub Actions 自动编译（APK & IPA）

提交推送至 `main` 或打 `v*` 标签时，[.github/workflows/build-release.yml](.github/workflows/build-release.yml) 会自动执行：

1. **Android APK**：运行 `cargo test --lib` → `cargo-ndk` 编译 4 架构 `.so` → `./gradlew :linktower:assembleDebug :linktower:lintDebug :linktower:assembleRelease`，上传 Artifacts 并自动挂载至 Release。
   - 在仓库 *Settings → Secrets and variables → Actions* 配置以下 4 个 Secrets 后，会自动产出**正式签名 APK**：
     - `KEYSTORE_BASE64`（`.jks` 文件的 Base64 编码）
     - `KEYSTORE_PASSWORD`
     - `KEY_ALIAS`
     - `KEY_PASSWORD`
2. **iOS IPA**：在 `macos-15` Runner 自动编译 `aarch64-apple-ios` Rust 静态库、使用 XcodeGen 生成工程并打包未签名的 `LinkTower-unsigned.ipa` 上传至 Artifacts 与 Release（可用 AltStore / Sideloadly / 自签证书安装）。

---

## 隐私与安全

- 路由器账号与密码仅使用系统级加密存储（Android Keystore AES-256-GCM / iOS Keychain）保存在设备本地。
- 仓库及 CI 不包含任何真实密码、IMEI/IMSI/ICCID、签名密钥库（`.jks`）、`keystore.properties` 或本机 APK 文件。

---

## English Overview

**LinkTower** is a zero-WebView native 5G-A CPE console powered by a shared **Rust core** (`rust-core`), with native **Android (Kotlin Jetpack Compose · Material 3)** (`linktower/`) and **iOS 16+ (SwiftUI)** (`ios/`) clients. It supports **ZLT X300 GT**, **SoftBank Air6** (`cmodem` + `/ubus/`), and **FiberHome CPE** (`upstream_local.js` AES-128-CBC), including IPv4/IPv6/Tailscale/DDNS login, live RF telemetry (`PUSCH`/`PUCCH`, `MIMO`, `MCS`, `QAM`, `CQI`), Air6 CA switches & DL/UL carrier count limits, per-band P/S roles, SMS/OTP tools, and automated GitHub Actions builds for both signed Android APKs and unsigned iOS IPAs.
