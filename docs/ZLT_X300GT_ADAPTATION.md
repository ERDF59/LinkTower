# ZLT X300 GT 适配说明

面向 **ZLT X300 GT**（固件 `3.02.3`，硬件版本 `7.823.908`）的 `/cgi-bin/http.cgi` JSON UUID 接口，保留原有 SoftBank Air6 与烽火协议，自动探测设备类型。

## 探测与认证

- **设备探测**：`POST /cgi-bin/http.cgi` `{"cmd":"9f2861ee-baf8-4038-bab6-774ad4e930b0","method":"GET","sessionId":""}`（`cmd 1008`），检查 `success === true` 且包含 `cmd === 1008` 或 `board_type`。
- **登录流程**：
  1. `GET` `3830c61a-620d-47da-ae47-33d8401401c4`（`cmd 232`）获取临时 `token`。
  2. `POST` `d2aa9843-494b-4947-9621-a46ec652ecd9`（`cmd 100`），`passwd = sha256(token + password)`（纯 JS 同步 SHA-256，不依赖 `crypto.subtle`）。
  3. 登录后及每次 `POST` 后（AT 指令除外）通过 `GET` `f3b70f2f-8721-48c4-87ec-22d8c92dd3c9`（`cmd 233`）刷新 CSRF `token`。
- **锁定保护**：设备连续输错 3 次会锁登录；失败、`alreadyLogin` 或 `login_fail2` 均映射为 `AUTH_REJECTED`，禁止自动循环重试。
- **会话失效**：响应包含 `NO_AUTH` 或 `LOGIN_TIMEOUT` 时映射为 `SESSION_EXPIRED`。

## 数据口径

| 项目 | 接口与字段 |
| --- | --- |
| 信号与多载波 | `cmd 1002`（`currentband_5g` / `PCI_5G` / `FREQ_5G` / `bandwidth_5g` 按 `+` 拆分 PCC/SCC），例如 `41+79` + `100+100` → `DL 200MHz · 2CC`（`5GA`） |
| 邻区 | `cmd 1009`（`nr_info` / `lte_info`，`arfcn,pci,rsrp,rsrq,sinr;`） |
| CPU / 内存 / 温度 | `cmd 1009` / `cmd 1001`（`memory` 为 `total, free, cache, avail`，按 `(total - avail) / total` 计算；温度取 `temp_list` 最大值，回退 `device_temperature`） |
| 实时网速 | `cmd 133` `wan_rx_bytes` / `wan_tx_bytes` 两次采样差值（KB/s），Counter 回退时返回 `null` |
| 月流量 | 优先 `cmd 1009` / `cmd 1002` 的 `dl_mon_flow` / `ul_mon_flow` / `mon_total_flow`（`cmd 337` 在 3.02.3 上存在上下行对调） |
| 已连设备 | `cmd 1000` 合并 `dhcp_list_info` 与 `wlan24g_wifi_info` / `wlan5g_wifi_info` / `wlan6g_wifi_info`（附带频段、RSSI、协商速率） |
| 三频 Wi-Fi | 2.4G（`cmd 2`）、5G（`cmd 211`）、6G（`cmd 490`），UTF-8 Base64 编解码，保存前检查 `cmd 417` `wifiStatus === "1"` |
| 短信 | `cmd 12` 收发列表（UTF-8 Base64）、发送、标已读、删除；`cmd 16` 转发与存储设置 |
| 射频控制 | 网络模式（`cmd 256`）、频段掩码（`cmd 161`，128-bit 十六进制位图）、物理小区锁定（`cmd 160`）、小区扫描 |
| 其他 | WAN / DHCP（`cmd 133` / `cmd 208`）、AT 指令（跳过 CSRF 刷新）、定时重启（`cmd 263`）、天线（`cmd 363`）、FOTA 状态/检查、重启 |

> 注：仓库及测试固件均不包含任何真实设备密码、IMSI、ICCID、IMEI、手机号、Wi-Fi 密钥或私人短信内容。
