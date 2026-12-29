package com.linktower.cpe.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.LockOpen
import androidx.compose.material.icons.rounded.Radar
import androidx.compose.material.icons.rounded.SettingsInputAntenna
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.linktower.cpe.core.Air6BandRole
import com.linktower.cpe.core.CellInfo
import com.linktower.cpe.core.UiState
import com.linktower.cpe.ui.components.BentoCard
import com.linktower.cpe.ui.components.TonePill
import com.linktower.cpe.ui.theme.LocalSoftPalette

private val ANTENNA_MODES = listOf(
    "0" to "自动（默认）",
    "1" to "前向定向",
    "2" to "后向定向",
    "3" to "前向 + 后向",
    "4" to "全向",
    "8" to "内置天线",
    "10" to "外置天线",
)

private val ANTENNA_SHORT_LABELS = mapOf(
    "0" to "自动",
    "1" to "前向",
    "2" to "后向",
    "3" to "前后向",
    "4" to "全向",
    "8" to "内置",
    "10" to "外置",
)

@OptIn(ExperimentalLayoutApi::class, ExperimentalMaterial3Api::class)
@Composable
fun RadioScreen(
    state: UiState,
    isWide: Boolean,
    onApplyRat: (String) -> Unit,
    onApplyBands: (nr: List<Int>, lte: List<Int>, reset: Boolean) -> Unit,
    onLockCell: (rat: String, pci: String, arfcn: String, band: String) -> Unit,
    onUnlockCell: () -> Unit,
    onScanCells: () -> Unit,
    onSaveAntenna: (String) -> Unit,
    onSetMobileNet: (field: String, enabled: Boolean) -> Unit,
    onRedial: () -> Unit,
    onSaveApnBase: (pdpType: String, apnNat: Boolean, apnMtu: String) -> Unit,
    onSetAir6Cfun: (String) -> Unit,
    onSetAir6Failover: (kind: String, enabled: Boolean, timeout: Int) -> Unit,
    onSetAir6RfPower: (rat: String, power: Int, enabled: Boolean) -> Unit,
    onSaveAir6MultiCells: (List<String>) -> Unit,
    onSetAir6CaSwitch: (rat: String, enabled: Boolean) -> Unit,
    onSetAir6CaCount: (direction: String, count: Int) -> Unit,
    onLoadAir6BandRoles: () -> Unit,
    onApplyAir6BandRoles: (List<Pair<Air6BandRole, Int>>) -> Unit,
) {
    val soft = LocalSoftPalette.current
    val radio = state.radio
    val snap = state.snapshot
    val nc = state.networkConfig
    val a6 = state.air6Tools

    var selectedNr by remember(radio.bands.nrSelected) { mutableStateOf(radio.bands.nrSelected.toSet()) }
    var selectedLte by remember(radio.bands.lteSelected) { mutableStateOf(radio.bands.lteSelected.toSet()) }
    var ratExpanded by remember { mutableStateOf(false) }
    var showAntennaSheet by remember { mutableStateOf(false) }
    var showApnSheet by remember { mutableStateOf(false) }
    var showManualLock by remember { mutableStateOf(false) }
    var showAir6FailoverSheet by remember { mutableStateOf(false) }
    var showAir6PowerSheet by remember { mutableStateOf(false) }
    var showAir6CaSheet by remember { mutableStateOf(false) }
    var showAir6BandRolesSheet by remember { mutableStateOf(false) }
    var pendingConfirm by remember { mutableStateOf<Pair<String, () -> Unit>?>(null) }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .navigationBarsPadding()
            .padding(horizontal = 12.dp)
            .padding(top = 4.dp, bottom = if (isWide) 18.dp else 92.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        // Header with RAT mode selector pill
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text("射频工坊", color = soft.textPrimary, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold)
            if (radio.ratOptions.isNotEmpty()) {
                Box {
                    val curLabel = radio.ratOptions.firstOrNull { it.value == radio.ratMode }?.label?.take(10) ?: "驻网模式"
                    Surface(
                        shape = CircleShape,
                        color = soft.card,
                        onClick = { ratExpanded = true },
                    ) {
                        Text(
                            text = "$curLabel ▾",
                            color = soft.accent,
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Bold,
                            modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp),
                        )
                    }
                    DropdownMenu(expanded = ratExpanded, onDismissRequest = { ratExpanded = false }) {
                        radio.ratOptions.forEach { opt ->
                            DropdownMenuItem(
                                text = { Text(opt.label) },
                                onClick = {
                                    ratExpanded = false
                                    pendingConfirm = "确认切换驻网模式为「${opt.label}」？网络将短暂重连。" to { onApplyRat(opt.value) }
                                },
                            )
                        }
                    }
                }
            }
        }

        // Quick action pills: Scan Cells & Antenna Mode (ZLT only)
        if (snap.family == "zlt") {
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
            OutlinedButton(
                onClick = { pendingConfirm = "小区扫描期间可能会短暂断网，是否继续？" to onScanCells },
                enabled = !state.scanning && !state.busyAction,
                shape = RoundedCornerShape(14.dp),
                modifier = Modifier.weight(1f),
            ) {
                if (state.scanning) {
                    CircularProgressIndicator(strokeWidth = 2.dp, modifier = Modifier.size(16.dp))
                } else {
                    Icon(Icons.Rounded.Radar, contentDescription = null, modifier = Modifier.size(16.dp))
                }
                Spacer(Modifier.width(6.dp))
                Text(
                    if (state.scanning) "扫描中…" else "扫描小区",
                    fontSize = 13.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1,
                    softWrap = false,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            OutlinedButton(
                onClick = { showAntennaSheet = true },
                shape = RoundedCornerShape(14.dp),
                modifier = Modifier.weight(1f),
            ) {
                Icon(Icons.Rounded.SettingsInputAntenna, contentDescription = null, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(6.dp))
                val antLabel = ANTENNA_SHORT_LABELS[radio.antennaMode] ?: "自动"
                Text(
                    "天线 · $antLabel",
                    fontSize = 13.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1,
                    softWrap = false,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        }

        // Compact Mobile Network Config Card (ZLT X300 GT)
        if (snap.family == "zlt") {
            BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text("网络配置", color = soft.textPrimary, fontSize = 14.5.sp, fontWeight = FontWeight.Bold)
                    TonePill(if (nc.flightMode) "飞行模式" else if (nc.dialMode) "数据已开" else "数据已关", if (nc.flightMode) "bad" else if (nc.dialMode) "good" else "warn")
                }
                Spacer(Modifier.height(8.dp))
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    listOf(
                        Triple("dialMode", "移动数据", nc.dialMode),
                        Triple("roamingEnable", "数据漫游", nc.roamingEnable),
                        Triple("flightMode", "飞行模式", nc.flightMode),
                        Triple("nrCA", "5G CA", nc.nrCa),
                        Triple("lteCA", "4G CA", nc.lteCa),
                    ).forEach { (field, label, active) ->
                        val next = !active
                        val dangerTone = field == "flightMode" && active
                        Surface(
                            shape = RoundedCornerShape(10.dp),
                            color = if (dangerTone) soft.badBg else if (active) soft.accentSoft else soft.surfaceSubtle,
                            border = BorderStroke(1.dp, if (dangerTone) soft.badFg else if (active) soft.accent else soft.cardBorder),
                            modifier = Modifier
                                .height(30.dp)
                                .clip(RoundedCornerShape(10.dp))
                                .clickable {
                                    pendingConfirm = "确认${if (next) "开启" else "关闭"}「$label」？" to {
                                        onSetMobileNet(field, next)
                                    }
                                },
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 9.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(5.dp),
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(6.dp)
                                        .clip(CircleShape)
                                        .background(if (dangerTone) soft.badFg else if (active) soft.accent else soft.textMuted),
                                )
                                Text(
                                    text = label,
                                    color = if (dangerTone) soft.badFg else if (active) soft.accent else soft.textSecondary,
                                    fontSize = 11.5.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    maxLines = 1,
                                )
                            }
                        }
                    }
                }
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
                    OutlinedButton(
                        onClick = { pendingConfirm = "确认重新拨号？网络将短暂重连。" to onRedial },
                        enabled = !state.busyAction,
                        shape = RoundedCornerShape(12.dp),
                        modifier = Modifier.weight(1f).height(36.dp),
                    ) {
                        Text("重新拨号", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, maxLines = 1)
                    }
                    OutlinedButton(
                        onClick = { showApnSheet = true },
                        shape = RoundedCornerShape(12.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp),
                        modifier = Modifier.weight(1.3f).height(36.dp),
                    ) {
                        Text("APN · ${nc.pdpType} (${nc.apnMtu})", fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                }
            }
        }

        // Air6 cmodem RF utility card
        if (snap.family == "air6") {
            BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text("cmodem 射频工具", color = soft.textPrimary, fontSize = 14.5.sp, fontWeight = FontWeight.Bold)
                    val tone = when (a6.cfunMode) {
                        "1" -> "good"
                        "0" -> "bad"
                        "4" -> "warn"
                        else -> "indigo"
                    }
                    TonePill(a6.cfunLabel.ifBlank { "读取中" }, tone)
                }
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), modifier = Modifier.fillMaxWidth()) {
                    listOf("1" to "全功能", "0" to "飞行模式", "4" to "关闭射频").forEach { (code, label) ->
                        val active = a6.cfunMode == code
                        Surface(
                            shape = RoundedCornerShape(10.dp),
                            color = if (active) soft.accentSoft else soft.surfaceSubtle,
                            border = BorderStroke(1.dp, if (active) soft.accent else soft.cardBorder),
                            modifier = Modifier
                                .weight(1f)
                                .height(32.dp)
                                .clip(RoundedCornerShape(10.dp))
                                .clickable {
                                    pendingConfirm = "确认切换 CFUN 模式为「$label」？蜂窝网络将受到影响。" to {
                                        onSetAir6Cfun(code)
                                    }
                                },
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Text(
                                    label,
                                    color = if (active) soft.accent else soft.textSecondary,
                                    fontSize = 11.5.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    maxLines = 1,
                                )
                            }
                        }
                    }
                }
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
                    OutlinedButton(
                        onClick = { showAir6FailoverSheet = true },
                        shape = RoundedCornerShape(12.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp),
                        modifier = Modifier.weight(1f).height(36.dp),
                    ) {
                        Text("自动回退保护", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, maxLines = 1)
                    }
                    OutlinedButton(
                        onClick = { showAir6PowerSheet = true },
                        shape = RoundedCornerShape(12.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp),
                        modifier = Modifier.weight(1.1f).height(36.dp),
                    ) {
                        Text("发射功率 / 多小区", fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold, maxLines = 1)
                    }
                }
            }
        }

        // Carrier Aggregation Card
        BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Text("载波聚合", color = soft.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.Bold)
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                    TonePill(snap.rf.caSummary, "indigo")
                    if (snap.family == "air6") {
                        Surface(
                            shape = CircleShape,
                            color = soft.accentSoft,
                            onClick = { showAir6CaSheet = true },
                        ) {
                            Text(
                                "聚合控制",
                                color = soft.accent,
                                fontSize = 11.sp,
                                fontWeight = FontWeight.Bold,
                                modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp),
                            )
                        }
                    }
                }
            }
            if (snap.family == "air6" && a6.caSupported) {
                Spacer(Modifier.height(6.dp))
                val lteTxt = a6.caLteEnabled?.let { if (it) "开" else "关" } ?: "--"
                val nrTxt = a6.caNrEnabled?.let { if (it) "开" else "关" } ?: "--"
                val dlTxt = a6.caDlCount?.let { "${it}CC" } ?: "--"
                val ulTxt = a6.caUlCount?.let { "${it}CC" } ?: "--"
                Text(
                    "4G CA $lteTxt · 5G CA $nrTxt · 下行上限 $dlTxt · 上行上限 $ulTxt",
                    color = soft.textSecondary,
                    fontSize = 11.5.sp,
                )
            }
            Spacer(Modifier.height(10.dp))
            if (snap.carriers.isEmpty()) {
                Text("暂无载波数据", color = soft.textMuted, fontSize = 13.sp)
            } else {
                snap.carriers.forEach { c ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 4.dp)
                            .clip(RoundedCornerShape(12.dp))
                            .background(soft.surfaceSubtle)
                            .padding(horizontal = 12.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        TonePill(c.role, if (c.role == "PCC") "good" else "warn")
                        Spacer(Modifier.width(10.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                "${c.band}" + (c.dlMhz?.let { " · ${it.toInt()} MHz" } ?: ""),
                                color = soft.textPrimary,
                                fontSize = 14.sp,
                                fontWeight = FontWeight.Bold,
                            )
                            Text("PCI ${c.pci} · ARFCN ${c.arfcn}", color = soft.textMuted, fontSize = 11.5.sp)
                        }
                        if (c.rsrp != null) {
                            Text("${c.rsrp.toInt()} dBm", color = soft.textPrimary, fontSize = 12.5.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                }
            }
        }

        // Inline 5G / 4G Band Lock Card (compact full-band grid)
        if (snap.family != "fiberhome") {
        BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Text("5G / 4G 频段锁定", color = soft.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.Bold)
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                    if (snap.family == "air6") {
                        Surface(
                            shape = CircleShape,
                            color = soft.accentSoft,
                            onClick = {
                                showAir6BandRolesSheet = true
                                onLoadAir6BandRoles()
                            },
                        ) {
                            Text(
                                "主/辅载波 P/S",
                                color = soft.accent,
                                fontSize = 11.sp,
                                fontWeight = FontWeight.Bold,
                                modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp),
                            )
                        }
                    }
                    TonePill(if (radio.bands.isLocked) "已锁定" else "自动", if (radio.bands.isLocked) "warn" else "good")
                }
            }
            Spacer(Modifier.height(10.dp))
            BandSectionHeader(
                title = "5G NR (${radio.bands.nrSupported.size})",
                selectedCount = selectedNr.size,
                onSelectAll = { selectedNr = radio.bands.nrSupported.toSet() },
                onClear = { selectedNr = emptySet() },
            )
            Spacer(Modifier.height(6.dp))
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                radio.bands.nrSupported.forEach { b ->
                    val on = b in selectedNr
                    CompactBandChip(
                        label = "N$b",
                        selected = on,
                        onClick = { selectedNr = if (on) selectedNr - b else selectedNr + b },
                    )
                }
            }
            Spacer(Modifier.height(10.dp))
            BandSectionHeader(
                title = "4G LTE (${radio.bands.lteSupported.size})",
                selectedCount = selectedLte.size,
                onSelectAll = { selectedLte = radio.bands.lteSupported.toSet() },
                onClear = { selectedLte = emptySet() },
            )
            Spacer(Modifier.height(6.dp))
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                radio.bands.lteSupported.forEach { b ->
                    val on = b in selectedLte
                    CompactBandChip(
                        label = "B$b",
                        selected = on,
                        onClick = { selectedLte = if (on) selectedLte - b else selectedLte + b },
                    )
                }
            }
            Spacer(Modifier.height(12.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
                OutlinedButton(
                    onClick = {
                        pendingConfirm = "确认解除所有频段限制并恢复自动选网？" to {
                            selectedNr = emptySet()
                            selectedLte = emptySet()
                            onApplyBands(emptyList(), emptyList(), true)
                        }
                    },
                    enabled = !state.busyAction,
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.weight(1f),
                ) { Text("恢复自动") }
                Button(
                    onClick = {
                        pendingConfirm = "确认锁定已选频段？模组可能重新搜网。" to {
                            onApplyBands(selectedNr.sorted(), selectedLte.sorted(), false)
                        }
                    },
                    enabled = !state.busyAction && (selectedNr.isNotEmpty() || selectedLte.isNotEmpty()),
                    shape = RoundedCornerShape(14.dp),
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    modifier = Modifier.weight(1f),
                ) { Text("应用频段", fontWeight = FontWeight.Bold) }
            }
        }
        }

        // Neighbor Cell Strength-Bar Rank Table with 1-Tap LOCK!
        val cells = if (state.scannedCells.isNotEmpty()) state.scannedCells else snap.neighbors
        val canLockCells = snap.family != "fiberhome"
        BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Column {
                    Text(
                        if (state.scannedCells.isNotEmpty()) "扫描结果 (${cells.size})" else "邻区强度排行 (${cells.size})",
                        color = soft.textPrimary,
                        fontSize = 15.sp,
                        fontWeight = FontWeight.Bold,
                    )
                    if (canLockCells && radio.cellLock.locked) {
                        Text(
                            "已锁小区 PCI ${radio.cellLock.pci} · ${radio.cellLock.arfcn}",
                            color = soft.warnFg,
                            fontSize = 11.5.sp,
                            fontWeight = FontWeight.SemiBold,
                        )
                    }
                }
                if (canLockCells) {
                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                        if (radio.cellLock.locked) {
                            TextButton(onClick = { pendingConfirm = "确认解除小区锁定？" to onUnlockCell }) {
                                Icon(Icons.Rounded.LockOpen, contentDescription = null, modifier = Modifier.size(16.dp))
                                Spacer(Modifier.width(3.dp))
                                Text("解锁", fontSize = 12.sp)
                            }
                        }
                        TextButton(onClick = { showManualLock = true }) {
                            Icon(Icons.Rounded.Lock, contentDescription = null, modifier = Modifier.size(15.dp))
                            Spacer(Modifier.width(3.dp))
                            Text("手动锁", fontSize = 12.sp)
                        }
                    }
                }
            }
            Spacer(Modifier.height(8.dp))
            if (cells.isEmpty()) {
                Text(if (snap.family == "zlt") "暂无邻区数据，可点击上方「扫描小区」主动探测。" else "暂无邻区数据。", color = soft.textMuted, fontSize = 12.5.sp)
            } else {
                Row(modifier = Modifier.fillMaxWidth().padding(bottom = 6.dp)) {
                    Text("频段", color = soft.textMuted, fontSize = 11.sp, modifier = Modifier.width(56.dp))
                    Text("PCI", color = soft.textMuted, fontSize = 11.sp, modifier = Modifier.width(46.dp))
                    Text("信号条", color = soft.textMuted, fontSize = 11.sp, modifier = Modifier.weight(1f))
                    Text("RSRP", color = soft.textMuted, fontSize = 11.sp, modifier = Modifier.width(62.dp), textAlign = TextAlign.End)
                    if (canLockCells) {
                        Text("操作", color = soft.textMuted, fontSize = 11.sp, modifier = Modifier.width(52.dp), textAlign = TextAlign.End)
                    }
                }
                cells.forEach { c ->
                    NeighborRankRow(
                        cell = c,
                        showLock = canLockCells,
                        onLock = {
                            pendingConfirm = "确认锁定小区 ${c.band} · PCI ${c.pci}（频点 ${c.arfcn}）？" to {
                                onLockCell(c.rat, c.pci, c.arfcn, c.band)
                            }
                        },
                    )
                }
            }
        }
    }

    if (showAntennaSheet) {
        ModalBottomSheet(
            onDismissRequest = { showAntennaSheet = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = soft.card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .padding(horizontal = 20.dp)
                    .padding(bottom = 20.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("天线模式", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                ANTENNA_MODES.forEach { (value, label) ->
                    val active = radio.antennaMode == value
                    Surface(
                        shape = RoundedCornerShape(14.dp),
                        color = if (active) soft.accentSoft else soft.surfaceSubtle,
                        onClick = {
                            showAntennaSheet = false
                            pendingConfirm = "确认将天线模式切换为「$label」？" to { onSaveAntenna(value) }
                        },
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 14.dp, vertical = 12.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(label, color = if (active) soft.accent else soft.textPrimary, fontWeight = FontWeight.SemiBold)
                            if (active) TonePill("当前", "indigo")
                        }
                    }
                }
            }
        }
    }

    if (showApnSheet) {
        var pdp by remember(nc.pdpType) { mutableStateOf(nc.pdpType) }
        var nat by remember(nc.apnNat) { mutableStateOf(nc.apnNat) }
        var mtu by remember(nc.apnMtu) { mutableStateOf(nc.apnMtu) }
        ModalBottomSheet(
            onDismissRequest = { showApnSheet = false },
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
                Text("APN / PDP 协议配置", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text("协议类型", color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf("IP" to "IPv4", "IPV6" to "IPv6", "IPV4V6" to "IPv4/IPv6").forEach { (v, lbl) ->
                        FilterChip(selected = pdp == v, onClick = { pdp = v }, label = { Text(lbl) })
                    }
                }
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("NAT（仅 IPv4 生效）", color = soft.textPrimary, fontSize = 14.sp)
                    Switch(checked = nat, onCheckedChange = { nat = it })
                }
                OutlinedTextField(
                    value = mtu,
                    onValueChange = { mtu = it.filter(Char::isDigit).take(4) },
                    label = { Text("MTU（常用 1500 / 1420）") },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.fillMaxWidth(),
                )
                Button(
                    onClick = {
                        showApnSheet = false
                        pendingConfirm = "确认保存 APN 协议为 $pdp、MTU $mtu？模组可能重新拨号。" to {
                            onSaveApnBase(pdp, nat, mtu.ifBlank { "1500" })
                        }
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存配置", fontWeight = FontWeight.Bold) }
            }
        }
    }

    if (showManualLock) {
        var rat by remember { mutableStateOf("nr") }
        var pci by remember { mutableStateOf("") }
        var arfcn by remember { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = { showManualLock = false },
            title = { Text("手动锁定小区") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        FilterChip(selected = rat == "nr", onClick = { rat = "nr" }, label = { Text("5G NR") })
                        FilterChip(selected = rat == "lte", onClick = { rat = "lte" }, label = { Text("4G LTE") })
                    }
                    OutlinedTextField(value = pci, onValueChange = { pci = it.filter(Char::isDigit) }, label = { Text("PCI") }, singleLine = true)
                    OutlinedTextField(value = arfcn, onValueChange = { arfcn = it.filter(Char::isDigit) }, label = { Text("ARFCN / EARFCN") }, singleLine = true)
                }
            },
            confirmButton = {
                Button(
                    onClick = {
                        showManualLock = false
                        onLockCell(rat, pci, arfcn, "")
                    },
                    enabled = pci.isNotBlank() && arfcn.isNotBlank(),
                ) { Text("锁定") }
            },
            dismissButton = { TextButton(onClick = { showManualLock = false }) { Text("取消") } },
        )
    }

    pendingConfirm?.let { (msg, act) ->
        AlertDialog(
            onDismissRequest = { pendingConfirm = null },
            title = { Text("操作确认") },
            text = { Text(msg) },
            confirmButton = {
                Button(onClick = {
                    pendingConfirm = null
                    act()
                }) { Text("确认") }
            },
            dismissButton = { TextButton(onClick = { pendingConfirm = null }) { Text("取消") } },
        )
    }

    if (showAir6FailoverSheet) {
        var bandEn by remember(a6.failoverBandEnabled) { mutableStateOf(a6.failoverBandEnabled) }
        var bandSec by remember(a6.failoverBandTimeout) { mutableIntStateOf(a6.failoverBandTimeout) }
        var pciEn by remember(a6.failoverPciEnabled) { mutableStateOf(a6.failoverPciEnabled) }
        var pciSec by remember(a6.failoverPciTimeout) { mutableIntStateOf(a6.failoverPciTimeout) }
        val presets = listOf(30, 60, 90, 120, 180, 300, 600)
        ModalBottomSheet(
            onDismissRequest = { showAir6FailoverSheet = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = soft.card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .imePadding()
                    .padding(horizontal = 20.dp)
                    .padding(bottom = 22.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("自动回退保护", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text("锁频段或锁小区失联超时后自动解除限制恢复联网。", color = soft.textMuted, fontSize = 12.sp)
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("频段锁定自动回退", color = soft.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                    Switch(checked = bandEn, onCheckedChange = { bandEn = it })
                }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    presets.forEach { sec ->
                        FilterChip(selected = bandSec == sec, onClick = { bandSec = sec }, label = { Text("${sec}s", fontSize = 11.5.sp) })
                    }
                }
                Button(
                    onClick = {
                        showAir6FailoverSheet = false
                        onSetAir6Failover("band", bandEn, bandSec)
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存频段回退") }
                Box(Modifier.fillMaxWidth().height(1.dp).background(soft.hairline))
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("小区锁定自动回退", color = soft.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                    Switch(checked = pciEn, onCheckedChange = { pciEn = it })
                }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    presets.forEach { sec ->
                        FilterChip(selected = pciSec == sec, onClick = { pciSec = sec }, label = { Text("${sec}s", fontSize = 11.5.sp) })
                    }
                }
                Button(
                    onClick = {
                        showAir6FailoverSheet = false
                        onSetAir6Failover("pci", pciEn, pciSec)
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存小区回退") }
            }
        }
    }

    if (showAir6PowerSheet) {
        val pref = state.air6RfPower
        var rfRat by remember(pref) { mutableStateOf(pref.rat.ifBlank { "nr" }) }
        var rfPower by remember(pref) { mutableStateOf(pref.power.toString()) }
        var rfEnable by remember(pref) { mutableStateOf(pref.enabled) }
        var multiText by remember(a6.multiLockCells) { mutableStateOf(a6.multiLockCells.joinToString("\n")) }
        ModalBottomSheet(
            onDismissRequest = { showAir6PowerSheet = false },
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
                    .padding(bottom = 22.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("发射功率与多小区锁定", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                if (snap.rf.txPowerPusch.isNotBlank() || snap.rf.txPowerPucch.isNotBlank()) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .background(soft.surfaceSubtle)
                            .padding(horizontal = 12.dp, vertical = 10.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text("当前实时发射功率", color = soft.textSecondary, fontSize = 12.5.sp)
                        Text(
                            "PUSCH ${snap.rf.txPowerPusch.ifBlank { "--" }} · PUCCH ${snap.rf.txPowerPucch.ifBlank { "--" }} dBm",
                            color = soft.textPrimary,
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Bold,
                        )
                    }
                }
                Text(
                    "注意：Air6 固件未提供 set_rf_power 回读接口，Web 端保存在浏览器本地存储，App 保存在本机配置中，两端独立记录。修改射频功率可能损坏硬件。",
                    color = soft.badFg,
                    fontSize = 11.5.sp,
                    lineHeight = 16.sp,
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(selected = rfRat == "nr", onClick = { rfRat = "nr" }, label = { Text("5G NR") })
                    FilterChip(selected = rfRat == "lte", onClick = { rfRat = "lte" }, label = { Text("4G LTE") })
                    Spacer(Modifier.weight(1f))
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text("本机记录：${if (rfEnable) "启用" else "禁用"}", color = soft.textSecondary, fontSize = 12.sp)
                        Spacer(Modifier.width(4.dp))
                        Switch(checked = rfEnable, onCheckedChange = { rfEnable = it })
                    }
                }
                OutlinedTextField(
                    value = rfPower,
                    onValueChange = { rfPower = it.filter(Char::isDigit).take(2) },
                    label = { Text("功率 (0–29 dBm)") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                OutlinedButton(
                    onClick = {
                        val p = (rfPower.toIntOrNull() ?: 26).coerceIn(0, 29)
                        showAir6PowerSheet = false
                        pendingConfirm = "确认下发 ${rfRat.uppercase()} 功率 ${p} dBm（${if (rfEnable) "启用" else "禁用"}）？" to {
                            onSetAir6RfPower(rfRat, p, rfEnable)
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("提交发射功率") }
                Box(Modifier.fillMaxWidth().height(1.dp).background(soft.hairline))
                Text("多小区锁定列表（每行 NR/LTE,频点,PCI）", color = soft.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold)
                OutlinedTextField(
                    value = multiText,
                    onValueChange = { multiText = it },
                    placeholder = { Text("例如：NR,504990,238") },
                    minLines = 3,
                    modifier = Modifier.fillMaxWidth(),
                )
                Button(
                    onClick = {
                        val lines = multiText.lines().map { it.trim() }.filter { it.isNotEmpty() }
                        showAir6PowerSheet = false
                        pendingConfirm = "确认应用多小区锁定（${lines.size} 个）？网络可能短暂重连。" to {
                            onSaveAir6MultiCells(lines)
                        }
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("应用多小区锁定") }
            }
        }
    }

    if (showAir6CaSheet) {
        var dlDraft by remember(a6.caDlCount) { mutableIntStateOf(a6.caDlCount ?: 4) }
        var ulDraft by remember(a6.caUlCount) { mutableIntStateOf(a6.caUlCount ?: 2) }
        ModalBottomSheet(
            onDismissRequest = { showAir6CaSheet = false },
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
                    .padding(bottom = 22.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("载波聚合控制", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text("实际聚合数量由运营商网络分配；保存会写入模组并回读确认。", color = soft.textMuted, fontSize = 12.sp)
                if (!a6.caSupported) {
                    Text("当前尚未读取到聚合配置，或此固件暂不支持 get_ca_config。", color = soft.warnFg, fontSize = 12.5.sp)
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Column {
                        Text("4G LTE CA", color = soft.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                        Text(a6.caLteEnabled?.let { if (it) "已开启" else "已关闭" } ?: "状态未确认", color = soft.textMuted, fontSize = 11.5.sp)
                    }
                    Switch(
                        checked = a6.caLteEnabled == true,
                        enabled = a6.caLteEnabled != null && !state.busyAction,
                        onCheckedChange = { next ->
                            pendingConfirm = "确认${if (next) "开启" else "关闭"} 4G LTE 载波聚合？" to {
                                onSetAir6CaSwitch("lte", next)
                            }
                        },
                    )
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Column {
                        Text("5G NR CA", color = soft.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                        Text(a6.caNrEnabled?.let { if (it) "已开启" else "已关闭" } ?: "状态未确认", color = soft.textMuted, fontSize = 11.5.sp)
                    }
                    Switch(
                        checked = a6.caNrEnabled == true,
                        enabled = a6.caNrEnabled != null && !state.busyAction,
                        onCheckedChange = { next ->
                            pendingConfirm = "确认${if (next) "开启" else "关闭"} 5G NR 载波聚合？" to {
                                onSetAir6CaSwitch("nr", next)
                            }
                        },
                    )
                }
                Box(Modifier.fillMaxWidth().height(1.dp).background(soft.hairline))
                Text("5G 下行载波上限（当前 ${a6.caDlCount?.toString() ?: "--"} CC）", color = soft.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    (1..4).forEach { n ->
                        FilterChip(selected = dlDraft == n, onClick = { dlDraft = n }, label = { Text("${n}CC") })
                    }
                }
                OutlinedButton(
                    onClick = {
                        pendingConfirm = "确认将 5G 下行载波上限设为 ${dlDraft}CC？" to {
                            onSetAir6CaCount("dl", dlDraft)
                        }
                    },
                    enabled = a6.caDlCount != null && dlDraft != a6.caDlCount && !state.busyAction,
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存下行上限") }
                Text("5G 上行载波上限（当前 ${a6.caUlCount?.toString() ?: "--"} CC）", color = soft.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    (1..2).forEach { n ->
                        FilterChip(selected = ulDraft == n, onClick = { ulDraft = n }, label = { Text("${n}CC") })
                    }
                }
                Button(
                    onClick = {
                        pendingConfirm = "确认将 5G 上行载波上限设为 ${ulDraft}CC？" to {
                            onSetAir6CaCount("ul", ulDraft)
                        }
                    },
                    enabled = a6.caUlCount != null && ulDraft != a6.caUlCount && !state.busyAction,
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存上行上限") }
            }
        }
    }

    if (showAir6BandRolesSheet) {
        var draftMasks by remember(state.air6BandRoles) {
            mutableStateOf(state.air6BandRoles.associate { (it.rat to it.band) to it.mask })
        }
        val dirtyItems = state.air6BandRoles.mapNotNull { role ->
            val newMask = draftMasks[role.rat to role.band] ?: role.mask
            if (newMask != role.mask) role to newMask else null
        }
        ModalBottomSheet(
            onDismissRequest = { showAir6BandRolesSheet = false },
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
                    .padding(bottom = 22.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("主/辅载波权限 (P / S)", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                    TextButton(onClick = onLoadAir6BandRoles) { Text("刷新") }
                }
                Text("P 为主载波，S 为辅载波。应用 P/S 后将自动执行重新注册网络（需配套 BR1 基带）。", color = soft.textMuted, fontSize = 11.5.sp)
                if (state.air6BandRolesLoading) {
                    Row(Modifier.fillMaxWidth().padding(vertical = 18.dp), horizontalArrangement = Arrangement.Center, verticalAlignment = Alignment.CenterVertically) {
                        CircularProgressIndicator(strokeWidth = 2.dp, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(8.dp))
                        Text("正在读取 P / S 权限…", color = soft.textSecondary, fontSize = 13.sp)
                    }
                } else if (!state.air6BandRolesSupported || state.air6BandRoles.isEmpty()) {
                    Text("当前基带暂不支持 P/S 主辅载波权限读取。", color = soft.warnFg, fontSize = 12.5.sp)
                } else {
                    state.air6BandRoles.forEach { role ->
                        val mask = draftMasks[role.rat to role.band] ?: role.mask
                        val pOn = (mask and 1) != 0
                        val sOn = (mask and 2) != 0
                        val label = (if (role.rat == 128) "N" else "B") + role.band
                        val stText = when {
                            mask != role.mask -> "未保存"
                            mask == 3 -> "主辅均允许"
                            mask == 1 -> "仅主载波"
                            mask == 2 -> "仅辅载波"
                            else -> "全部禁用"
                        }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(10.dp))
                                .background(soft.surfaceSubtle)
                                .padding(horizontal = 10.dp, vertical = 6.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(label, color = soft.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.Bold, modifier = Modifier.width(46.dp))
                            Text(stText, color = if (mask != role.mask) soft.warnFg else soft.textMuted, fontSize = 11.sp, modifier = Modifier.weight(1f))
                            FilterChip(
                                selected = pOn,
                                onClick = {
                                    val next = if (pOn) mask and 2 else mask or 1
                                    draftMasks = draftMasks + ((role.rat to role.band) to next)
                                },
                                label = { Text("P", fontSize = 11.5.sp, fontWeight = FontWeight.Bold) },
                            )
                            Spacer(Modifier.width(6.dp))
                            FilterChip(
                                selected = sOn,
                                onClick = {
                                    val next = if (sOn) mask and 1 else mask or 2
                                    draftMasks = draftMasks + ((role.rat to role.band) to next)
                                },
                                label = { Text("S", fontSize = 11.5.sp, fontWeight = FontWeight.Bold) },
                            )
                        }
                    }
                    Spacer(Modifier.height(4.dp))
                    Button(
                        onClick = {
                            showAir6BandRolesSheet = false
                            pendingConfirm = "确认保存 ${dirtyItems.size} 个频段的 P/S 权限并重新注册网络？" to {
                                onApplyAir6BandRoles(dirtyItems)
                            }
                        },
                        enabled = dirtyItems.isNotEmpty() && !state.busyAction,
                        colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                        modifier = Modifier.fillMaxWidth(),
                    ) { Text("应用并重新注册 (${dirtyItems.size})") }
                }
            }
        }
    }
}

@Composable
private fun BandSectionHeader(
    title: String,
    selectedCount: Int,
    onSelectAll: () -> Unit,
    onClear: () -> Unit,
) {
    val soft = LocalSoftPalette.current
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(title, color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            if (selectedCount > 0) {
                Text("已选 $selectedCount", color = soft.accent, fontSize = 11.sp, fontWeight = FontWeight.Bold)
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(
                "全选",
                color = soft.accent,
                fontSize = 11.5.sp,
                fontWeight = FontWeight.Medium,
                modifier = Modifier
                    .clip(RoundedCornerShape(6.dp))
                    .clickable(onClick = onSelectAll)
                    .padding(horizontal = 4.dp, vertical = 1.dp),
            )
            Text(
                "清空",
                color = soft.textMuted,
                fontSize = 11.5.sp,
                fontWeight = FontWeight.Medium,
                modifier = Modifier
                    .clip(RoundedCornerShape(6.dp))
                    .clickable(onClick = onClear)
                    .padding(horizontal = 4.dp, vertical = 1.dp),
            )
        }
    }
}

@Composable
private fun CompactBandChip(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
) {
    val soft = LocalSoftPalette.current
    Surface(
        shape = RoundedCornerShape(10.dp),
        color = if (selected) soft.accentSoft else soft.surfaceSubtle,
        border = BorderStroke(1.dp, if (selected) soft.accent else soft.cardBorder),
        modifier = Modifier
            .height(32.dp)
            .clip(RoundedCornerShape(10.dp))
            .clickable(onClick = onClick),
    ) {
        Box(
            modifier = Modifier.padding(horizontal = 10.dp),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                text = label,
                color = if (selected) soft.accent else soft.textPrimary,
                fontSize = 12.sp,
                fontWeight = FontWeight.Bold,
                maxLines = 1,
                softWrap = false,
            )
        }
    }
}

@Composable
private fun NeighborRankRow(cell: CellInfo, showLock: Boolean, onLock: () -> Unit) {
    val soft = LocalSoftPalette.current
    val barColor = when (cell.tone) {
        "good" -> Color(0xFF10B981)
        "warn" -> Color(0xFFF59E0B)
        "bad" -> Color(0xFFEF4444)
        else -> soft.accent
    }
    Column {
        Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(soft.hairline))
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(vertical = 9.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(modifier = Modifier.width(56.dp)) {
                TonePill(cell.band.ifBlank { cell.rat.uppercase() }, if (cell.rat == "nr") "5g" else "24g")
            }
            Text(cell.pci, color = soft.textSecondary, fontSize = 12.5.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.width(46.dp))
            LinearProgressIndicator(
                progress = { (cell.barPct / 100f).coerceIn(0.04f, 1f) },
                color = barColor,
                trackColor = soft.track,
                modifier = Modifier
                    .weight(1f)
                    .height(7.dp)
                    .clip(CircleShape),
            )
            Text(
                text = cell.rsrp?.let { "${it.toInt()} dBm" } ?: "--",
                color = soft.textPrimary,
                fontSize = 12.sp,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.width(62.dp),
                textAlign = TextAlign.End,
            )
            if (showLock) {
                Box(modifier = Modifier.width(52.dp), contentAlignment = Alignment.CenterEnd) {
                    Surface(
                        shape = CircleShape,
                        color = soft.accentSoft,
                        onClick = onLock,
                    ) {
                        Text(
                            "锁定",
                            color = soft.accent,
                            fontSize = 11.sp,
                            fontWeight = FontWeight.Bold,
                            modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
                        )
                    }
                }
            }
        }
    }
}
