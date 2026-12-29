# LinkTower

**LinkTower** is a zero-WebView native Android 5G-A CPE console powered by a **Rust JNI core** (`linktower-core` → `liblinktower_core.so`) and **Kotlin Jetpack Compose** (Material 3 × Soft-OS).

## Screenshots

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/dashboard.png" width="240" alt="Dashboard" /><br /><b>看板总览</b></td>
    <td align="center"><img src="docs/screenshots/rf-telemetry.png" width="240" alt="RF Telemetry" /><br /><b>5G 射频工程参数</b></td>
    <td align="center"><img src="docs/screenshots/radio-workshop.png" width="240" alt="Radio Workshop" /><br /><b>射频工坊</b></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/ca-control.png" width="240" alt="Carrier Aggregation Control" /><br /><b>载波聚合控制</b></td>
    <td align="center"><img src="docs/screenshots/band-roles.png" width="240" alt="P/S Band Roles" /><br /><b>主/辅载波权限 (P / S)</b></td>
    <td align="center"><img src="docs/screenshots/tx-power.png" width="240" alt="TX Power & Multi-Cell Lock" /><br /><b>发射功率与多小区锁定</b></td>
  </tr>
</table>

## Supported Devices

- **ZLT X300 GT** (`/cgi-bin/http.cgi` JSON UUID protocol): 5G-A/4G telemetry, multi-CC CA, 128-bit hex band locking, cell scan & lock, antenna modes, tri-band Wi-Fi 7 (2.4G/5G/6G), clients, SMS + OTP extraction + read sync, SIM/eSIM management, network config (APN/DHCP/DNS/IP passthrough/UPnP/DMZ/remote ports), Ping diagnostics, scheduled reboot, AT console, and FOTA checks.
- **SoftBank Air6** (OpenWrt / LuCI `cmodem` + `/ubus/`): Real-time RF telemetry (including `PUSCH`/`PUCCH` TX power, `MIMO`/`MCS`/`QAM`, `CQI`), daily & monthly traffic, **carrier aggregation switches (`LTE CA` / `NR CA`) and 5G DL/UL carrier count limits**, **per-band Primary/Secondary (`P/S`) role permissions**, band/cell/multi-cell locking, CFUN modes, auto-failover protection, RF power (with per-device local persistence), scheduler cron tasks, USB mode, IMEI management, SMS storage/forwarding/ServerChan/SMTP/auto-cleanup, Wi-Fi, DHCP/DHCPv6 leases, AT console, and OTA checks.
- **FiberHome CPE** (`upstream_local.js` protocol with pure-Rust AES-128-CBC): Multi-line auto-probing, RF telemetry + XML node merge (CPU/RAM/uptime/firmware/traffic/hardware IDs), Wi-Fi read/write, LAN devices, SMS read/send/mark-read, and reboot.

## Architecture

| Path | Description |
| --- | --- |
| `rust-core/` | Pure-Rust device engines, protocol crypto, SMS/PDU parsing, JNI bridge (Android), and C-FFI staticlib bridge (iOS) |
| `linktower/` | Native Jetpack Compose Android app (`com.linktower.cpe`, Material 3, adaptive light/dark/dynamic themes) |
| `ios/` | Native SwiftUI iOS 16+ app (`LinkTower`, XcodeGen `project.yml`, reusing `rust-core` via C-FFI) |
| `app/` | Legacy WebView module (kept intact for reference) |
| `.github/workflows/build-release.yml` | Automated CI/CD for Android APK (signed when Secrets set) and iOS unsigned IPA |

## Local Build

Requirements: JDK 21, Rust stable with Android targets (`aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`, `i686-linux-android`), Android SDK Platform 37, and NDK `28.2.13676358`.

```powershell
# 1. Run Rust unit tests
cd rust-core
cargo test --lib

# 2. Cross-compile Rust core (requires NDK linker config or cargo-ndk)
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -t x86 -o ..\linktower\src\main\jniLibs build --release

# 3. Build & lint Android app
cd ..
.\gradlew.bat :linktower:assembleDebug :linktower:lintDebug
```

## Automated Releases (GitHub Actions)

`.github/workflows/build-release.yml` runs automatically on pushes to `main`, `v*` tags, pull requests, and manual dispatches:

- **Android APK**: Tests `rust-core`, builds all 4 ABIs via `cargo-ndk`, compiles debug and release APKs, uploads workflow artifacts, and attaches APKs to GitHub Releases on `main` (rolling `latest` pre-release) and `v*` tags. Add optional repository secrets `KEYSTORE_BASE64`, `KEYSTORE_PASSWORD`, `KEY_ALIAS`, and `KEY_PASSWORD` for signed release APKs.
- **iOS IPA**: Automatically runs on `macos-15` once an iOS Xcode project exists at `ios/LinkTower.xcodeproj` (or `ios/project.yml` for XcodeGen), cross-compiling `rust-core` for `aarch64-apple-ios` and packaging `LinkTower-unsigned.ipa`.

## Privacy & Security

Credentials are encrypted locally on-device with Android Keystore AES-256-GCM. No passwords, IMEI/IMSI/ICCID, private keys, or APKs are committed to this repository.
