package com.linktower.cpe.ui.screens

import android.content.ClipData
import android.content.ClipboardManager
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.Devices
import androidx.compose.material.icons.rounded.Dns
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Hub
import androidx.compose.material.icons.rounded.Public
import androidx.compose.material.icons.rounded.SimCard
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.linktower.cpe.core.UiState
import com.linktower.cpe.core.WifiBandInfo
import com.linktower.cpe.ui.components.BentoCard
import com.linktower.cpe.ui.components.TonePill
import com.linktower.cpe.ui.components.maskSecret
import com.linktower.cpe.ui.theme.LocalSoftPalette

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ConnectScreen(
    state: UiState,
    isWide: Boolean,
    onSaveWifi: (key: String, ssid: String, pass: String, enabled: Boolean, hidden: Boolean) -> Unit,
    onSwitchSim: (cardType: String, autoSwitch: Boolean) -> Unit,
    onSwitchEsimProfile: (String) -> Unit,
    onSaveEsimUrl: (String) -> Unit,
    onDownloadEsim: () -> Unit,
    onResetEsim: () -> Unit,
    onSaveDhcp: (lanIp: String, netMask: String, dhcpServer: Boolean, mainDns: String, viceDns: String, ipBegin: String, ipEnd: String, expireTime: String, ipv6Mode: String) -> Unit,
    onSaveIpPassthrough: (enabled: Boolean, mode: String, mac: String) -> Unit,
    onSaveUpnp: (Boolean) -> Unit,
    onSaveDmz: (enabled: Boolean, ip: String) -> Unit,
    onSaveRemoteWeb: (httpPort: String, httpsPort: String) -> Unit,
    onToast: (String) -> Unit,
) {
    val soft = LocalSoftPalette.current
    val context = LocalContext.current
    var editingWifi by remember { mutableStateOf<WifiBandInfo?>(null) }
    var revealEsim by remember { mutableStateOf(false) }
    var pendingConfirm by remember { mutableStateOf<Pair<String, () -> Unit>?>(null) }
    var secondResetConfirm by remember { mutableStateOf(false) }
    var showDhcpSheet by remember { mutableStateOf(false) }
    var showIpPassSheet by remember { mutableStateOf(false) }
    var showPortSheet by remember { mutableStateOf(false) }

    val nc = state.networkConfig

    val esim = state.esim
    var slotChoice by remember(esim.cardType) { mutableStateOf(esim.cardType) }
    var autoSwitch by remember(esim.autoSwitch) { mutableStateOf(esim.autoSwitch) }
    var esimUrl by remember(esim.esimUrl) { mutableStateOf(esim.esimUrl) }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .navigationBarsPadding()
            .padding(horizontal = 12.dp)
            .padding(top = 4.dp, bottom = if (isWide) 18.dp else 92.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Text("连接管理", color = soft.textPrimary, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold)

        // Wi-Fi Network Card
        BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
            val has6g = state.snapshot.family == "zlt" || state.wifiBands.any { it.band == "6G" }
            Text(
                if (has6g) "Wi-Fi 7 三频网络" else "Wi-Fi 无线网络",
                color = soft.textPrimary,
                fontSize = 14.5.sp,
                fontWeight = FontWeight.Bold,
            )
            Spacer(Modifier.height(6.dp))
            if (state.wifiBands.isEmpty()) {
                Text("正在读取无线配置…", color = soft.textMuted, fontSize = 13.sp)
            } else {
                state.wifiBands.forEachIndexed { idx, w ->
                    if (idx > 0) Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(soft.hairline))
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 7.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        TonePill(w.band, w.key)
                        Spacer(Modifier.width(10.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(w.ssid.ifBlank { "--" }, color = soft.textPrimary, fontWeight = FontWeight.Bold, fontSize = 14.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(
                                (if (w.enabled) "广播中" else "已关闭") + (if (w.channel.isNotBlank()) " · 信道 ${w.channel}" else "") + (if (w.hidden) " · 隐藏" else ""),
                                color = soft.textMuted,
                                fontSize = 11.5.sp,
                            )
                        }
                        IconButton(onClick = { editingWifi = w }) {
                            Icon(Icons.Rounded.Edit, contentDescription = "编辑", tint = soft.textSecondary, modifier = Modifier.size(18.dp))
                        }
                    }
                }
            }
        }

        // Online Devices Card
        BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(Icons.Rounded.Devices, contentDescription = null, tint = soft.accent, modifier = Modifier.size(17.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("在线设备 (${state.clients.size})", color = soft.textPrimary, fontSize = 14.5.sp, fontWeight = FontWeight.Bold)
                }
            }
            Spacer(Modifier.height(6.dp))
            if (state.clients.isEmpty()) {
                Text("暂无在线设备记录", color = soft.textMuted, fontSize = 13.sp)
            } else {
                state.clients.forEachIndexed { idx, c ->
                    if (idx > 0) Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(soft.hairline))
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 7.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                Text(c.name, color = soft.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                TonePill(c.link.replace(" Wi-Fi", ""), c.bandKey)
                            }
                            Spacer(Modifier.height(2.dp))
                            Text(
                                listOfNotNull(
                                    c.ipv4.takeIf { it.isNotBlank() },
                                    c.rssi.takeIf { it.isNotBlank() }?.let { "$it dBm" },
                                    if (c.txRate.isNotBlank() || c.rxRate.isNotBlank()) "↑${c.txRate.ifBlank { "--" }} / ↓${c.rxRate.ifBlank { "--" }} Mbps" else null,
                                ).joinToString(" · "),
                                color = soft.textMuted,
                                fontSize = 11.5.sp,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            if (c.ipv6.isNotBlank()) {
                                Text(
                                    text = c.ipv6,
                                    color = soft.textMuted,
                                    fontSize = 10.sp,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }
                    }
                }
            }
        }

        // Router & Network Settings Card (ZLT X300 GT)
        if (state.snapshot.family == "zlt") {
            BentoCard(modifier = Modifier.fillMaxWidth(), padding = 10.dp) {
                Text("路由与网络设置", color = soft.textSecondary, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.padding(horizontal = 6.dp, vertical = 4.dp))
                NetRow(
                    icon = Icons.Rounded.Dns,
                    title = "LAN / DHCP 与自定义 DNS",
                    subtitle = "${nc.lanIp.ifBlank { "--" }} · DNS ${nc.mainDns.ifBlank { "自动" }}",
                ) { showDhcpSheet = true }
                NetRow(
                    icon = Icons.Rounded.Hub,
                    title = "IP 直通 / 桥接模式",
                    subtitle = if (nc.ipPassthrough) "已启用（${if (nc.ipPassMode == "1") "兼容" else "标准"}）" else "已关闭",
                ) { showIpPassSheet = true }
                NetRow(
                    icon = Icons.Rounded.Public,
                    title = "UPnP / DMZ / 远程端口",
                    subtitle = "UPnP ${if (nc.upnpEnabled) "开" else "关"} · 端口 ${nc.remoteHttpPort}/${nc.remoteHttpsPort}",
                ) { showPortSheet = true }
            }
        }

        // SIM / eSIM Management Card (ZLT X300 GT)
        if (state.snapshot.family == "zlt") {
            BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Rounded.SimCard, contentDescription = null, tint = soft.goodFg, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(6.dp))
                        Text("SIM / eSIM 管理", color = soft.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.Bold)
                    }
                    val (stLabel, stTone) = when (esim.status) {
                        "sim" -> "实体卡运行中" to "good"
                        "1" -> "eSIM 已激活" to "good"
                        "2" -> "eSIM 待激活" to "indigo"
                        else -> "未写入" to "warn"
                    }
                    TonePill(stLabel, stTone)
                }

                Spacer(Modifier.height(10.dp))
                val isDualSim = esim.cardMode == "1"
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(
                        selected = slotChoice == "0",
                        onClick = { slotChoice = "0" },
                        label = { Text(if (isDualSim) "SIM 1" else "实体 SIM 卡") },
                    )
                    FilterChip(
                        selected = slotChoice == "1",
                        onClick = { slotChoice = "1" },
                        label = { Text(if (isDualSim) "SIM 2" else "eSIM") },
                    )
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text("智能自动切卡", color = soft.textSecondary, fontSize = 13.5.sp)
                    Switch(checked = autoSwitch, onCheckedChange = { autoSwitch = it })
                }
                Button(
                    onClick = {
                        pendingConfirm = "切换 SIM 卡槽会导致网络中断并重新注册，确认应用？" to { onSwitchSim(slotChoice, autoSwitch) }
                    },
                    enabled = !state.busyAction,
                    shape = RoundedCornerShape(14.dp),
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("应用卡槽设置", fontWeight = FontWeight.Bold) }

                Spacer(Modifier.height(12.dp))
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(14.dp))
                        .background(soft.surfaceSubtle)
                        .padding(12.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("EID", color = soft.textMuted, fontSize = 12.sp)
                        Text(
                            text = when {
                                esim.eid.isNotBlank() -> if (revealEsim) esim.eid else maskSecret(esim.eid)
                                esim.status == "sim" -> "切至 eSIM 槽可读"
                                else -> "--"
                            },
                            color = if (esim.eid.isBlank()) soft.textMuted else soft.textPrimary,
                            fontSize = 12.sp,
                            fontFamily = if (esim.eid.isBlank()) FontFamily.Default else FontFamily.Monospace,
                        )
                    }
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("当前 ICCID", color = soft.textMuted, fontSize = 12.sp)
                        Text(
                            if (esim.iccid.isBlank()) "--" else if (revealEsim) esim.iccid else maskSecret(esim.iccid),
                            color = soft.textPrimary,
                            fontSize = 12.sp,
                            fontFamily = FontFamily.Monospace,
                        )
                    }
                    if (esim.status == "sim" && esim.eid.isBlank()) {
                        Text(
                            text = "当前为实体 SIM 卡槽，切换至 eSIM 卡槽后可读取 EID 与配置列表。",
                            color = soft.textSecondary,
                            fontSize = 11.5.sp,
                            lineHeight = 16.sp,
                            modifier = Modifier.padding(top = 2.dp),
                        )
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        TextButton(onClick = { revealEsim = !revealEsim }) {
                            Icon(if (revealEsim) Icons.Rounded.VisibilityOff else Icons.Rounded.Visibility, contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(4.dp))
                            Text(if (revealEsim) "隐藏" else "显示完整", fontSize = 12.sp)
                        }
                        if (esim.eid.isNotBlank()) {
                            TextButton(onClick = {
                                val cm = context.getSystemService(ClipboardManager::class.java)
                                cm?.setPrimaryClip(ClipData.newPlainText("EID", esim.eid))
                                onToast("已复制 EID")
                            }) {
                                Icon(Icons.Rounded.ContentCopy, contentDescription = null, modifier = Modifier.size(15.dp))
                                Spacer(Modifier.width(4.dp))
                                Text("复制 EID", fontSize = 12.sp)
                            }
                        }
                    }
                }

                if (esim.profiles.isNotEmpty()) {
                    Spacer(Modifier.height(10.dp))
                    Text("eSIM 配置列表 (${esim.profiles.size})", color = soft.textSecondary, fontSize = 12.5.sp, fontWeight = FontWeight.SemiBold)
                    Spacer(Modifier.height(6.dp))
                    esim.profiles.forEach { p ->
                        val typeName = when (p.profileType) {
                            "0" -> "测试卡"
                            "1" -> "种子卡"
                            "2" -> "业务卡"
                            else -> "配置"
                        }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(vertical = 4.dp)
                                .clip(RoundedCornerShape(12.dp))
                                .background(soft.surfaceSubtle)
                                .padding(10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text("$typeName · ${p.apn.ifBlank { "--" }}", color = soft.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.Bold)
                                Text(if (revealEsim) p.iccid else maskSecret(p.iccid), color = soft.textMuted, fontSize = 11.sp, fontFamily = FontFamily.Monospace)
                            }
                            if (p.active) {
                                TonePill("已启用", "good")
                            } else {
                                TextButton(
                                    onClick = { pendingConfirm = "确认切换到此 eSIM 配置？网络将短暂断开。" to { onSwitchEsimProfile(p.iccid) } },
                                    enabled = p.profileType != "1" && !state.busyAction,
                                ) { Text(if (p.profileType == "1") "种子卡" else "启用") }
                            }
                        }
                    }
                }

                Spacer(Modifier.height(12.dp))
                OutlinedTextField(
                    value = esimUrl,
                    onValueChange = { esimUrl = it },
                    label = { Text("SM-DP+ / LPA 服务器地址") },
                    singleLine = true,
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.fillMaxWidth(),
                )
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
                    OutlinedButton(
                        onClick = { pendingConfirm = "确认保存 SM-DP+ 服务器地址？" to { onSaveEsimUrl(esimUrl) } },
                        enabled = !state.busyAction && esimUrl.isNotBlank(),
                        shape = RoundedCornerShape(14.dp),
                        modifier = Modifier.weight(1f),
                    ) { Text("保存地址") }
                    Button(
                        onClick = { pendingConfirm = "确认发起 eSIM 下载与激活？请保持供电。" to onDownloadEsim },
                        enabled = !state.busyAction,
                        shape = RoundedCornerShape(14.dp),
                        colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                        modifier = Modifier.weight(1f),
                    ) { Text("下载激活", fontWeight = FontWeight.Bold) }
                }
                Spacer(Modifier.height(6.dp))
                TextButton(
                    onClick = { secondResetConfirm = true },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text("重置 eSIM（需二次确认）", color = soft.badFg, fontWeight = FontWeight.Bold)
                }
            }
        }
    }

    editingWifi?.let { w ->
        var ssid by remember(w) { mutableStateOf(w.ssid) }
        var pass by remember(w) { mutableStateOf("") }
        var enabled by remember(w) { mutableStateOf(w.enabled) }
        var hidden by remember(w) { mutableStateOf(w.hidden) }
        ModalBottomSheet(
            onDismissRequest = { editingWifi = null },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = soft.card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .imePadding()
                    .padding(horizontal = 20.dp)
                    .padding(bottom = 20.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("编辑 ${w.band} Wi-Fi", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                OutlinedTextField(value = ssid, onValueChange = { ssid = it }, label = { Text("Wi-Fi 名称") }, singleLine = true, shape = RoundedCornerShape(14.dp), modifier = Modifier.fillMaxWidth())
                OutlinedTextField(
                    value = pass,
                    onValueChange = { pass = it },
                    label = { Text("新密码（留空不修改）") },
                    visualTransformation = PasswordVisualTransformation(),
                    singleLine = true,
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.fillMaxWidth(),
                )
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("启用广播", color = soft.textPrimary)
                    Switch(checked = enabled, onCheckedChange = { enabled = it })
                }
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("隐藏 SSID", color = soft.textPrimary)
                    Switch(checked = hidden, onCheckedChange = { hidden = it })
                }
                Button(
                    onClick = {
                        editingWifi = null
                        onSaveWifi(w.key, ssid, pass, enabled, hidden)
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存 ${w.band}", fontWeight = FontWeight.Bold) }
            }
        }
    }

    if (showDhcpSheet) {
        var lanIp by remember(nc.lanIp) { mutableStateOf(nc.lanIp) }
        var netMask by remember(nc.netMask) { mutableStateOf(nc.netMask) }
        var dhcpOn by remember(nc.dhcpServer) { mutableStateOf(nc.dhcpServer) }
        var mainDns by remember(nc.mainDns) { mutableStateOf(nc.mainDns) }
        var viceDns by remember(nc.viceDns) { mutableStateOf(nc.viceDns) }
        var ipBegin by remember(nc.ipBegin) { mutableStateOf(nc.ipBegin) }
        var ipEnd by remember(nc.ipEnd) { mutableStateOf(nc.ipEnd) }
        var expire by remember(nc.expireTime) { mutableStateOf(nc.expireTime) }
        var v6Mode by remember(nc.ipv6Mode) { mutableStateOf(nc.ipv6Mode) }
        ModalBottomSheet(
            onDismissRequest = { showDhcpSheet = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = soft.card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .navigationBarsPadding()
                    .imePadding()
                    .padding(horizontal = 18.dp)
                    .padding(bottom = 18.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("LAN / DHCP 与自定义 DNS", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(value = lanIp, onValueChange = { lanIp = it }, label = { Text("LAN IP") }, singleLine = true, modifier = Modifier.weight(1f))
                    OutlinedTextField(value = netMask, onValueChange = { netMask = it }, label = { Text("子网掩码") }, singleLine = true, modifier = Modifier.weight(1f))
                }
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("启用 DHCP 服务", color = soft.textPrimary, fontSize = 14.sp)
                    Switch(checked = dhcpOn, onCheckedChange = { dhcpOn = it })
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(value = mainDns, onValueChange = { mainDns = it }, label = { Text("主 DNS") }, singleLine = true, modifier = Modifier.weight(1f))
                    OutlinedTextField(value = viceDns, onValueChange = { viceDns = it }, label = { Text("备 DNS") }, singleLine = true, modifier = Modifier.weight(1f))
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(value = ipBegin, onValueChange = { ipBegin = it }, label = { Text("地址池起始") }, singleLine = true, modifier = Modifier.weight(1f))
                    OutlinedTextField(value = ipEnd, onValueChange = { ipEnd = it }, label = { Text("地址池结束") }, singleLine = true, modifier = Modifier.weight(1f))
                }
                OutlinedTextField(value = expire, onValueChange = { expire = it }, label = { Text("租期（例如 24h）") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                Text("DHCPv6 模式", color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf("0" to "SLAAC", "1" to "有状态", "2" to "关闭").forEach { (v, lbl) ->
                        FilterChip(selected = v6Mode == v, onClick = { v6Mode = v }, label = { Text(lbl, fontSize = 12.sp) })
                    }
                }
                Button(
                    onClick = {
                        showDhcpSheet = false
                        pendingConfirm = "确认保存 LAN / DHCP 配置？修改网关 IP 可能导致终端重连。" to {
                            onSaveDhcp(lanIp, netMask, dhcpOn, mainDns, viceDns, ipBegin, ipEnd, expire, v6Mode)
                        }
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存 LAN / DHCP", fontWeight = FontWeight.Bold) }
            }
        }
    }

    if (showIpPassSheet) {
        var enabled by remember(nc.ipPassthrough) { mutableStateOf(nc.ipPassthrough) }
        var mode by remember(nc.ipPassMode) { mutableStateOf(nc.ipPassMode) }
        var mac by remember(nc.ipPassMac) { mutableStateOf(nc.ipPassMac) }
        ModalBottomSheet(
            onDismissRequest = { showIpPassSheet = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = soft.card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .imePadding()
                    .padding(horizontal = 18.dp)
                    .padding(bottom = 18.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("IP 直通 / 桥接模式", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text("启用后路由器将把公网 IP 透传给下游单台主路由。", color = soft.textMuted, fontSize = 12.sp)
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("启用 IP 直通", color = soft.textPrimary, fontSize = 14.sp)
                    Switch(checked = enabled, onCheckedChange = { enabled = it })
                }
                if (enabled) {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        FilterChip(selected = mode == "0", onClick = { mode = "0" }, label = { Text("标准模式") })
                        FilterChip(selected = mode == "1", onClick = { mode = "1" }, label = { Text("兼容模式") })
                    }
                    if (mode == "0") {
                        OutlinedTextField(value = mac, onValueChange = { mac = it }, label = { Text("目标设备 MAC（可选）") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                    }
                }
                Button(
                    onClick = {
                        showIpPassSheet = false
                        pendingConfirm = "确认提交 IP 直通设置？设备将重新配置网络约 18 秒。" to {
                            onSaveIpPassthrough(enabled, mode, mac)
                        }
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("应用 IP 直通", fontWeight = FontWeight.Bold) }
            }
        }
    }

    if (showPortSheet) {
        var upnpOn by remember(nc.upnpEnabled) { mutableStateOf(nc.upnpEnabled) }
        var dmzOn by remember(nc.dmzEnabled) { mutableStateOf(nc.dmzEnabled) }
        var dmzIp by remember(nc.dmzIp) { mutableStateOf(nc.dmzIp) }
        var httpPort by remember(nc.remoteHttpPort) { mutableStateOf(nc.remoteHttpPort) }
        var httpsPort by remember(nc.remoteHttpsPort) { mutableStateOf(nc.remoteHttpsPort) }
        ModalBottomSheet(
            onDismissRequest = { showPortSheet = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = soft.card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .navigationBarsPadding()
                    .imePadding()
                    .padding(horizontal = 18.dp)
                    .padding(bottom = 18.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("UPnP / DMZ / 远程端口", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("UPnP 自动端口映射", color = soft.textPrimary, fontSize = 14.sp)
                    Switch(checked = upnpOn, onCheckedChange = {
                        upnpOn = it
                        pendingConfirm = "确认${if (it) "开启" else "关闭"} UPnP？" to { onSaveUpnp(it) }
                    })
                }
                Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(soft.hairline))
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("DMZ 主机", color = soft.textPrimary, fontSize = 14.sp)
                    Switch(checked = dmzOn, onCheckedChange = { dmzOn = it })
                }
                if (dmzOn) {
                    OutlinedTextField(value = dmzIp, onValueChange = { dmzIp = it }, label = { Text("DMZ 主机 IP") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                }
                OutlinedButton(
                    onClick = { pendingConfirm = "确认保存 DMZ 设置？" to { onSaveDmz(dmzOn, dmzIp) } },
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存 DMZ") }
                Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(soft.hairline))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(value = httpPort, onValueChange = { httpPort = it.filter(Char::isDigit).take(5) }, label = { Text("HTTP 远程端口") }, singleLine = true, modifier = Modifier.weight(1f))
                    OutlinedTextField(value = httpsPort, onValueChange = { httpsPort = it.filter(Char::isDigit).take(5) }, label = { Text("HTTPS 远程端口") }, singleLine = true, modifier = Modifier.weight(1f))
                }
                Button(
                    onClick = {
                        showPortSheet = false
                        pendingConfirm = "确认将远程管理端口设为 $httpPort / $httpsPort？" to {
                            onSaveRemoteWeb(httpPort, httpsPort)
                        }
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存远程端口", fontWeight = FontWeight.Bold) }
            }
        }
    }

    pendingConfirm?.let { (msg, act) ->
        AlertDialog(
            onDismissRequest = { pendingConfirm = null },
            title = { Text("操作确认") },
            text = { Text(msg) },
            confirmButton = { Button(onClick = { pendingConfirm = null; act() }) { Text("确认") } },
            dismissButton = { TextButton(onClick = { pendingConfirm = null }) { Text("取消") } },
        )
    }

    if (secondResetConfirm) {
        AlertDialog(
            onDismissRequest = { secondResetConfirm = false },
            title = { Text("警告：重置 eSIM") },
            text = { Text("重置可能清除当前未启用的 eSIM 配置，是否继续进入二次确认？") },
            confirmButton = {
                Button(
                    colors = ButtonDefaults.buttonColors(containerColor = soft.badFg),
                    onClick = {
                        secondResetConfirm = false
                        pendingConfirm = "最终确认：立即向设备发送 eSIM 重置指令？" to onResetEsim
                    },
                ) { Text("继续") }
            },
            dismissButton = { TextButton(onClick = { secondResetConfirm = false }) { Text("取消") } },
        )
    }
}

@Composable
private fun NetRow(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    title: String,
    subtitle: String,
    onClick: () -> Unit,
) {
    val soft = LocalSoftPalette.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 8.dp, vertical = 9.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(32.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(soft.accentSoft),
            contentAlignment = Alignment.Center,
        ) {
            Icon(icon, contentDescription = null, tint = soft.accent, modifier = Modifier.size(17.dp))
        }
        Spacer(Modifier.width(10.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(title, color = soft.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.Bold)
            Text(subtitle, color = soft.textMuted, fontSize = 11.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        Text("›", color = soft.textMuted, fontSize = 17.sp)
    }
}
