package com.linktower.cpe.ui.screens

import android.content.ClipData
import android.content.ClipboardManager
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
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
import androidx.compose.material.icons.rounded.Code
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Fingerprint
import androidx.compose.material.icons.rounded.NetworkPing
import androidx.compose.material.icons.rounded.PowerSettingsNew
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material.icons.rounded.Usb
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
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.linktower.cpe.core.RestartSchedule
import com.linktower.cpe.core.ThemeMode
import com.linktower.cpe.core.UiState
import com.linktower.cpe.ui.components.BentoCard
import com.linktower.cpe.ui.components.TonePill
import com.linktower.cpe.ui.components.maskSecret
import com.linktower.cpe.ui.theme.LocalSoftPalette

private val AT_PRESETS = listOf(
    "模组信息" to listOf("ATI" to "模组型号", "AT+CGMI" to "厂商", "AT+CGMR" to "固件版本", "AT+CGSN" to "IMEI"),
    "网络注册" to listOf("AT+COPS?" to "当前运营商", "AT+CEREG?" to "4G 注册", "AT+C5GREG?" to "5G 注册", "AT+CGATT?" to "附着状态"),
    "信号小区" to listOf("AT+CSQ" to "信号强度", "AT+CESQ" to "信号质量", "AT+ECELL" to "服务小区"),
    "SIM 状态" to listOf("AT+CPIN?" to "SIM 状态", "AT+CGDCONT?" to "APN 配置", "AT+CFUN?" to "功能模式", "AT+CEER" to "错误原因"),
)

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun DeviceScreen(
    state: UiState,
    isWide: Boolean,
    onSetTheme: (ThemeMode) -> Unit,
    onSetDynamicColor: (Boolean) -> Unit,
    onSetRefreshSec: (Int) -> Unit,
    onSendAt: (String) -> Unit,
    onClearAt: () -> Unit,
    onStartPing: (target: String, count: String) -> Unit,
    onStopPing: () -> Unit,
    onClearPing: () -> Unit,
    onSaveRestart: (RestartSchedule) -> Unit,
    onCheckFota: () -> Unit,
    onReboot: () -> Unit,
    onSetAir6Usb: (String) -> Unit,
    onSetAir6Imei: (String) -> Unit,
    onToggleAir6Task: (id: String, enabled: Boolean) -> Unit,
    onDeleteAir6Task: (id: String) -> Unit,
    onSaveAir6Task: (name: String, cron: String, action: String, paramValue: String, enabled: Boolean) -> Unit,
    onOpenLogin: () -> Unit,
    onDisconnect: () -> Unit,
    onToast: (String) -> Unit,
) {
    val soft = LocalSoftPalette.current
    val context = LocalContext.current
    val id = state.snapshot.identity
    val a6 = state.air6Tools
    var revealIds by remember { mutableStateOf(false) }
    var showAtSheet by remember { mutableStateOf(false) }
    var showPingSheet by remember { mutableStateOf(false) }
    var showRestartSheet by remember { mutableStateOf(false) }
    var showAir6TasksSheet by remember { mutableStateOf(false) }
    var showAir6UsbSheet by remember { mutableStateOf(false) }
    var showAir6ImeiSheet by remember { mutableStateOf(false) }
    var confirmReboot by remember { mutableStateOf(false) }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .navigationBarsPadding()
            .padding(horizontal = 12.dp)
            .padding(top = 4.dp, bottom = if (isWide) 18.dp else 92.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Text("设备与工具", color = soft.textPrimary, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold)

        // Hardware Profile Card
        BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(id.model.ifBlank { state.deviceLabel }, color = soft.textPrimary, fontSize = 16.sp, fontWeight = FontWeight.ExtraBold)
                    Text("固件 ${id.fwVersion} · 硬件 ${id.hwVersion}", color = soft.textMuted, fontSize = 12.sp)
                }
                Spacer(Modifier.width(8.dp))
                IconButton(onClick = { revealIds = !revealIds }) {
                    Icon(if (revealIds) Icons.Rounded.VisibilityOff else Icons.Rounded.Visibility, contentDescription = "显示或隐藏敏感信息", tint = soft.textSecondary)
                }
            }
            Spacer(Modifier.height(8.dp))
            if (state.snapshot.family == "air6") {
                InfoRow("WAN IPv4", id.wanIp.ifBlank { "--" })
                InfoRow("WAN IPv6", id.wanIpv6.ifBlank { "--" })
                InfoRow("LAN IP", id.lanIp.ifBlank { "--" })
                InfoRow("APN", id.apn.ifBlank { "--" })
                InfoRow("系统内核", id.buildDate.ifBlank { "--" })
                InfoRow("模组型号", id.hwVersion.ifBlank { "--" })
                InfoRow("基带版本", id.sn.ifBlank { "--" })
                InfoRow("IMEI", if (revealIds) id.imei.ifBlank { "--" } else maskSecret(id.imei))
                InfoRow("IMSI", if (revealIds) id.imsi.ifBlank { "--" } else maskSecret(id.imsi))
            } else {
                InfoRow("WAN IPv4", id.wanIp.ifBlank { "--" })
                if (id.wanIpv6.isNotBlank()) {
                    InfoRow("WAN IPv6", id.wanIpv6)
                }
                InfoRow("LAN IP", id.lanIp.ifBlank { "--" })
                InfoRow("APN", id.apn.ifBlank { "--" })
                InfoRow("构建日期", id.buildDate.ifBlank { "--" })
                InfoRow("IMEI", if (revealIds) id.imei.ifBlank { "--" } else maskSecret(id.imei))
                InfoRow("序列号 (SN)", if (revealIds) id.sn.ifBlank { "--" } else maskSecret(id.sn))
                InfoRow("手机号", if (revealIds) id.phone.ifBlank { "--" } else maskSecret(id.phone))
            }
        }

        // Engineering Tools Card
        BentoCard(modifier = Modifier.fillMaxWidth(), padding = 10.dp) {
            Text("工程工具", color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.padding(horizontal = 4.dp, vertical = 4.dp))
            if (state.snapshot.family != "fiberhome") {
                ToolRow(Icons.Rounded.Code, "AT 指令台", "带 4 组常用只读指令预设") { showAtSheet = true }
            }
            if (state.snapshot.family == "zlt") {
                ToolRow(Icons.Rounded.NetworkPing, "Ping 网络诊断", "路由器侧直连测延时与丢包") { showPingSheet = true }
                ToolRow(Icons.Rounded.Schedule, "定时重启", if (state.restartSchedule.enabled) "已启用" else "未启用") { showRestartSheet = true }
            }
            if (state.snapshot.family == "air6") {
                ToolRow(
                    Icons.Rounded.Schedule,
                    "定时任务",
                    (if (a6.schedulerRunning) "运行中" else "已停止") + " · ${a6.tasks.size} 项",
                ) { showAir6TasksSheet = true }
                if (a6.usbSupported) {
                    val usbDesc = when (a6.usbCurrent) {
                        "rc" -> "RC 主机"
                        "ep" -> "EP 设备"
                        else -> "未知"
                    } + if (a6.usbRebootRequired) " · 待重启" else ""
                    ToolRow(Icons.Rounded.Usb, "USB 功能模式", usbDesc) { showAir6UsbSheet = true }
                }
                ToolRow(Icons.Rounded.Fingerprint, "IMEI 管理", "读取与修改模组 IMEI") { showAir6ImeiSheet = true }
            }
            if (state.snapshot.family == "zlt" || state.snapshot.family == "air6") {
                ToolRow(Icons.Rounded.SystemUpdate, "固件更新检查", state.fota?.let { if (it.hasUpdate) "有新版本 ${it.latestVersion}" else "当前最新" } ?: "点击检查") { onCheckFota() }
            }
            ToolRow(Icons.Rounded.PowerSettingsNew, "重启设备", "中断连接约 1 分钟", danger = true) { confirmReboot = true }
        }

        // Appearance & Adaptive Theme Card (Light / Dark / System + Material You!)
        BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
            Text("外观与刷新", color = soft.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.Bold)
            Spacer(Modifier.height(10.dp))
            Text("主题模式", color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            Spacer(Modifier.height(6.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                ThemeMode.entries.forEach { mode ->
                    FilterChip(
                        selected = state.themeMode == mode,
                        onClick = { onSetTheme(mode) },
                        label = { Text(mode.label, fontSize = 12.5.sp) },
                    )
                }
            }
            Spacer(Modifier.height(6.dp))
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text("Material You 动态取色", color = soft.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                    Text("Android 12+ 跟随壁纸色彩", color = soft.textMuted, fontSize = 11.5.sp)
                }
                Switch(checked = state.dynamicColor, onCheckedChange = onSetDynamicColor)
            }
            Spacer(Modifier.height(8.dp))
            Text("数据刷新间隔", color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            Spacer(Modifier.height(6.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf(3 to "3秒", 5 to "5秒", 8 to "8秒", 0 to "关闭").forEach { (sec, label) ->
                    FilterChip(
                        selected = state.refreshSeconds == sec,
                        onClick = { onSetRefreshSec(sec) },
                        label = { Text(label, fontSize = 12.sp) },
                    )
                }
            }
        }

        // Account / Core Info Card
        BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
                OutlinedButton(onClick = onOpenLogin, shape = RoundedCornerShape(14.dp), modifier = Modifier.weight(1f)) {
                    Text("切换设备")
                }
                Button(
                    onClick = onDisconnect,
                    shape = RoundedCornerShape(14.dp),
                    colors = ButtonDefaults.buttonColors(containerColor = soft.badBg, contentColor = soft.badFg),
                    modifier = Modifier.weight(1f),
                ) { Text("断开登录", fontWeight = FontWeight.Bold) }
            }
            Spacer(Modifier.height(10.dp))
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.Center, verticalAlignment = Alignment.CenterVertically) {
                TonePill("Rust Core v${state.coreVersion}", "indigo")
                Spacer(Modifier.width(8.dp))
                Text("LinkTower", color = soft.textMuted, fontSize = 11.5.sp)
            }
        }
    }

    if (showAtSheet) {
        var cmdText by remember { mutableStateOf("ATI") }
        var showPresets by remember { mutableStateOf(false) }
        ModalBottomSheet(
            onDismissRequest = { showAtSheet = false },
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
                    .padding(bottom = 20.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("AT 指令台", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                    TextButton(onClick = { showPresets = !showPresets }) {
                        Text(if (showPresets) "收起预设 ▴" else "常用预设 ▾")
                    }
                }
                if (showPresets) {
                    AT_PRESETS.forEach { (group, items) ->
                        Text(group, color = soft.textMuted, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold)
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            items.forEach { (cmd, desc) ->
                                FilterChip(
                                    selected = cmdText == cmd,
                                    onClick = { cmdText = cmd },
                                    label = { Text("$cmd · $desc", fontSize = 11.5.sp) },
                                )
                            }
                        }
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    OutlinedTextField(
                        value = cmdText,
                        onValueChange = { cmdText = it },
                        label = { Text("AT 指令") },
                        singleLine = true,
                        shape = RoundedCornerShape(14.dp),
                        modifier = Modifier.weight(1f),
                    )
                    Button(
                        onClick = { onSendAt(cmdText) },
                        enabled = !state.atRunning && cmdText.isNotBlank(),
                        colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                        shape = RoundedCornerShape(14.dp),
                        modifier = Modifier.height(52.dp),
                    ) { Text("发送", fontWeight = FontWeight.Bold) }
                }
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("返回结果", color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                    Row {
                        TextButton(onClick = onClearAt) { Text("清空", fontSize = 12.sp) }
                        TextButton(onClick = {
                            if (state.atOutput.isNotBlank()) {
                                val cm = context.getSystemService(ClipboardManager::class.java)
                                cm?.setPrimaryClip(ClipData.newPlainText("AT Output", state.atOutput))
                                onToast("已复制输出")
                            }
                        }) {
                            Icon(Icons.Rounded.ContentCopy, contentDescription = null, modifier = Modifier.size(14.dp))
                            Spacer(Modifier.width(4.dp))
                            Text("复制", fontSize = 12.sp)
                        }
                    }
                }
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(14.dp))
                        .background(soft.surfaceSubtle)
                        .padding(12.dp),
                ) {
                    Text(
                        text = state.atOutput.ifBlank { "选择预设或输入指令后点击发送…" },
                        color = soft.textPrimary,
                        fontSize = 12.5.sp,
                        fontFamily = FontFamily.Monospace,
                    )
                }
            }
        }
    }

    if (showPingSheet) {
        var target by remember { mutableStateOf("223.5.5.5") }
        var count by remember { mutableStateOf("4") }
        ModalBottomSheet(
            onDismissRequest = {
                if (state.pingRunning) onStopPing()
                showPingSheet = false
            },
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
                    .padding(bottom = 20.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("Ping 网络诊断", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    listOf("223.5.5.5", "119.29.29.29", "1.1.1.1", "baidu.com").forEach { preset ->
                        FilterChip(selected = target == preset, onClick = { target = preset }, label = { Text(preset, fontSize = 11.5.sp) })
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    OutlinedTextField(
                        value = target,
                        onValueChange = { target = it },
                        label = { Text("目标地址 / 域名") },
                        singleLine = true,
                        shape = RoundedCornerShape(12.dp),
                        modifier = Modifier.weight(1f),
                    )
                    listOf("4", "10").forEach { c ->
                        FilterChip(selected = count == c, onClick = { count = c }, label = { Text("${c}次", fontSize = 11.5.sp) })
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
                    OutlinedButton(
                        onClick = onClearPing,
                        enabled = !state.pingRunning && state.pingOutput.isNotBlank(),
                        shape = RoundedCornerShape(12.dp),
                        modifier = Modifier.weight(1f),
                    ) { Text("清空") }
                    if (state.pingRunning) {
                        Button(
                            onClick = onStopPing,
                            colors = ButtonDefaults.buttonColors(containerColor = soft.badFg),
                            shape = RoundedCornerShape(12.dp),
                            modifier = Modifier.weight(1.4f),
                        ) { Text("停止 Ping", fontWeight = FontWeight.Bold) }
                    } else {
                        Button(
                            onClick = { onStartPing(target, count) },
                            enabled = target.isNotBlank(),
                            colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                            shape = RoundedCornerShape(12.dp),
                            modifier = Modifier.weight(1.4f),
                        ) { Text("开始 Ping", fontWeight = FontWeight.Bold) }
                    }
                }
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(12.dp))
                        .background(soft.surfaceSubtle)
                        .padding(12.dp),
                ) {
                    Text(
                        text = state.pingOutput.ifBlank { "选择目标或输入域名后点击「开始 Ping」…" },
                        color = soft.textPrimary,
                        fontSize = 12.sp,
                        fontFamily = FontFamily.Monospace,
                    )
                }
            }
        }
    }

    if (showRestartSheet) {
        val rs = state.restartSchedule
        var enabled by remember(rs) { mutableStateOf(rs.enabled) }
        var hour by remember(rs) { mutableStateOf(rs.hour) }
        var minute by remember(rs) { mutableStateOf(rs.minute) }
        ModalBottomSheet(
            onDismissRequest = { showRestartSheet = false },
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
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text("定时重启", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("启用定时重启", color = soft.textPrimary)
                    Switch(checked = enabled, onCheckedChange = { enabled = it })
                }
                if (enabled) {
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        OutlinedTextField(value = hour, onValueChange = { hour = it.filter(Char::isDigit).take(2) }, label = { Text("小时 (00-23)") }, singleLine = true, modifier = Modifier.weight(1f))
                        OutlinedTextField(value = minute, onValueChange = { minute = it.filter(Char::isDigit).take(2) }, label = { Text("分钟 (00-59)") }, singleLine = true, modifier = Modifier.weight(1f))
                    }
                }
                Button(
                    onClick = {
                        showRestartSheet = false
                        onSaveRestart(rs.copy(enabled = enabled, hour = hour.padStart(2, '0'), minute = minute.padStart(2, '0')))
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存配置", fontWeight = FontWeight.Bold) }
            }
        }
    }

    if (confirmReboot) {
        AlertDialog(
            onDismissRequest = { confirmReboot = false },
            title = { Text("重启设备") },
            text = { Text("确认重启路由器？重启期间网络将中断约 1 分钟。") },
            confirmButton = {
                Button(
                    colors = ButtonDefaults.buttonColors(containerColor = soft.badFg),
                    onClick = {
                        confirmReboot = false
                        onReboot()
                    },
                ) { Text("确认重启") }
            },
            dismissButton = { TextButton(onClick = { confirmReboot = false }) { Text("取消") } },
        )
    }

    if (showAir6TasksSheet) {
        var newName by remember { mutableStateOf("") }
        var newCron by remember { mutableStateOf("0 4 * * *") }
        var newAction by remember { mutableStateOf("rat") }
        var newParam by remember { mutableStateOf("19") }
        ModalBottomSheet(
            onDismissRequest = { showAir6TasksSheet = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = soft.card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .navigationBarsPadding()
                    .imePadding()
                    .padding(horizontal = 20.dp)
                    .padding(bottom = 24.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("Air6 定时任务", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                if (a6.tasks.isEmpty()) {
                    Text("暂无定时任务", color = soft.textMuted, fontSize = 12.5.sp)
                } else {
                    a6.tasks.forEach { t ->
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                            Column(Modifier.weight(1f)) {
                                Text(t.name, color = soft.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.Bold)
                                Text("${t.cron} · ${t.summary}", color = soft.textMuted, fontSize = 11.sp)
                            }
                            Switch(checked = t.enabled, onCheckedChange = { onToggleAir6Task(t.id, it) })
                            IconButton(onClick = { onDeleteAir6Task(t.id) }, modifier = Modifier.size(30.dp)) {
                                Icon(Icons.Rounded.DeleteOutline, contentDescription = "删除", tint = soft.badFg, modifier = Modifier.size(16.dp))
                            }
                        }
                    }
                }
                Box(Modifier.fillMaxWidth().height(1.dp).background(soft.hairline))
                Text("新增任务", color = soft.textSecondary, fontSize = 12.5.sp, fontWeight = FontWeight.SemiBold)
                OutlinedTextField(value = newName, onValueChange = { newName = it }, label = { Text("任务名称") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                OutlinedTextField(value = newCron, onValueChange = { newCron = it }, label = { Text("Cron（分 时 日 月 周）") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(selected = newAction == "rat", onClick = { newAction = "rat"; newParam = "19" }, label = { Text("切换制式") })
                    FilterChip(selected = newAction == "unlock", onClick = { newAction = "unlock"; newParam = "all" }, label = { Text("解除锁定") })
                }
                if (newAction == "rat") {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        listOf("21" to "自动", "19" to "4G+5G", "15" to "仅5G", "3" to "仅4G").forEach { (code, lbl) ->
                            FilterChip(selected = newParam == code, onClick = { newParam = code }, label = { Text(lbl, fontSize = 11.5.sp) })
                        }
                    }
                } else {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        listOf("all" to "全部", "band" to "频段", "pci" to "小区").forEach { (code, lbl) ->
                            FilterChip(selected = newParam == code, onClick = { newParam = code }, label = { Text(lbl, fontSize = 11.5.sp) })
                        }
                    }
                }
                Button(
                    onClick = {
                        onSaveAir6Task(newName.trim(), newCron.trim(), newAction, newParam, true)
                        newName = ""
                    },
                    enabled = newName.isNotBlank() && newCron.trim().split(Regex("\\s+")).size == 5,
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("添加任务") }
            }
        }
    }

    if (showAir6UsbSheet) {
        var mode by remember(a6.usbMode) { mutableStateOf(a6.usbMode.ifBlank { "ep" }) }
        ModalBottomSheet(
            onDismissRequest = { showAir6UsbSheet = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = soft.card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .imePadding()
                    .padding(horizontal = 20.dp)
                    .padding(bottom = 24.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("USB 功能模式", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text("当前运行：${if (a6.usbCurrent == "rc") "RC 主机" else if (a6.usbCurrent == "ep") "EP 设备" else "未知"}；保存模式可能需要重启后生效。", color = soft.textMuted, fontSize = 12.sp)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(selected = mode == "ep", onClick = { mode = "ep" }, label = { Text("EP 设备") })
                    FilterChip(selected = mode == "rc", onClick = { mode = "rc" }, label = { Text("RC 主机") })
                }
                Button(
                    onClick = {
                        showAir6UsbSheet = false
                        onSetAir6Usb(mode)
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存 USB 模式") }
            }
        }
    }

    if (showAir6ImeiSheet) {
        var imeiDraft by remember(a6.imei) { mutableStateOf(a6.imei) }
        var confirmWrite by remember { mutableStateOf(false) }
        ModalBottomSheet(
            onDismissRequest = { showAir6ImeiSheet = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = soft.card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .imePadding()
                    .padding(horizontal = 20.dp)
                    .padding(bottom = 24.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("IMEI 管理", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text("写入前请核对号码；修改可能影响设备联网。", color = soft.badFg, fontSize = 12.sp)
                OutlinedTextField(
                    value = imeiDraft,
                    onValueChange = { imeiDraft = it.filter(Char::isDigit).take(15) },
                    label = { Text("15 位 IMEI") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                Button(
                    onClick = { confirmWrite = true },
                    enabled = imeiDraft.length == 15,
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("写入 IMEI") }
            }
        }
        if (confirmWrite) {
            AlertDialog(
                onDismissRequest = { confirmWrite = false },
                title = { Text("确认写入 IMEI") },
                text = { Text("确认将模组 IMEI 修改为 15 位新值？操作可能影响联网。") },
                confirmButton = {
                    Button(
                        colors = ButtonDefaults.buttonColors(containerColor = soft.badFg),
                        onClick = {
                            confirmWrite = false
                            showAir6ImeiSheet = false
                            onSetAir6Imei(imeiDraft)
                        },
                    ) { Text("确认写入") }
                },
                dismissButton = { TextButton(onClick = { confirmWrite = false }) { Text("取消") } },
            )
        }
    }
}

@Composable
private fun InfoRow(label: String, value: String) {
    val soft = LocalSoftPalette.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 3.5.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(label, color = soft.textMuted, fontSize = 12.sp)
        Spacer(Modifier.width(12.dp))
        Text(
            text = value,
            color = soft.textPrimary,
            fontSize = if (value.length > 26) 10.5.sp else 12.sp,
            fontWeight = FontWeight.SemiBold,
            textAlign = TextAlign.End,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
    }
}

@Composable
private fun ToolRow(
    icon: ImageVector,
    title: String,
    subtitle: String,
    danger: Boolean = false,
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
                .background(if (danger) soft.badBg else soft.accentSoft),
            contentAlignment = Alignment.Center,
        ) {
            Icon(icon, contentDescription = null, tint = if (danger) soft.badFg else soft.accent, modifier = Modifier.size(17.dp))
        }
        Spacer(Modifier.width(10.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(title, color = if (danger) soft.badFg else soft.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.Bold)
            Text(subtitle, color = soft.textMuted, fontSize = 11.sp)
        }
        Text("›", color = soft.textMuted, fontSize = 17.sp)
    }
}
