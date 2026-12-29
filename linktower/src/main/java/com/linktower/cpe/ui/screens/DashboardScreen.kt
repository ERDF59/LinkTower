package com.linktower.cpe.ui.screens

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ArrowDownward
import androidx.compose.material.icons.rounded.ArrowUpward
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.linktower.cpe.R
import com.linktower.cpe.core.NavTab
import com.linktower.cpe.core.QuotaConfig
import com.linktower.cpe.core.UiState
import com.linktower.cpe.ui.components.BentoCard
import com.linktower.cpe.ui.components.TonePill
import com.linktower.cpe.ui.components.formatGb
import com.linktower.cpe.ui.components.formatSpeedPair
import com.linktower.cpe.ui.theme.LocalSoftPalette
import java.util.Locale

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun DashboardScreen(
    state: UiState,
    isWide: Boolean,
    onSaveQuota: (QuotaConfig) -> Unit,
    onJumpTab: (NavTab) -> Unit,
) {
    val soft = LocalSoftPalette.current
    val snap = state.snapshot
    val rf = snap.rf
    var showRfSheet by remember { mutableStateOf(false) }
    var showQuotaSheet by remember { mutableStateOf(false) }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .navigationBarsPadding()
            .padding(horizontal = 12.dp)
            .padding(top = 4.dp, bottom = if (isWide) 18.dp else 92.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {

        // Hero Card: 3-column layout (Pedestal | Operator + Multi-CC Band Pills | Vertical Right-Aligned Speed Stack)
        val (dlVal, dlUnit) = formatSpeedPair(state.speed.downKbps)
        val (ulVal, ulUnit) = formatSpeedPair(state.speed.upKbps)
        BentoCard(modifier = Modifier.fillMaxWidth(), padding = 12.dp) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    modifier = Modifier
                        .width(62.dp)
                        .height(100.dp)
                        .clip(RoundedCornerShape(13.dp))
                        .background(
                            Brush.verticalGradient(
                                if (soft.isDark) listOf(Color(0xFF232B3D), Color(0xFF161C29))
                                else listOf(Color(0xFFEEF2FF), Color(0xFFE2E8F0)),
                            ),
                        )
                        .border(1.dp, soft.cardBorder, RoundedCornerShape(13.dp))
                        .padding(vertical = 5.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    val deviceDrawable = when (snap.family) {
                        "air6" -> R.drawable.ic_device_air6
                        "fiberhome" -> R.drawable.ic_device_fiberhome
                        else -> R.drawable.ic_device_x300gt
                    }
                    Image(
                        painter = painterResource(deviceDrawable),
                        contentDescription = snap.identity.model,
                        modifier = Modifier.fillMaxSize(),
                        contentScale = ContentScale.Fit,
                    )
                }
                Spacer(Modifier.width(12.dp))
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .heightIn(min = 100.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(5.dp, Alignment.CenterVertically),
                ) {
                    Text(
                        text = snap.identity.operator.ifBlank { "--" },
                        color = soft.textPrimary,
                        fontSize = 15.5.sp,
                        fontWeight = FontWeight.ExtraBold,
                        letterSpacing = (-0.3).sp,
                        textAlign = TextAlign.Center,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    val compactCa = rf.caSummary
                        .takeIf { it.isNotBlank() && it != "--" }
                        ?.replace("MHz", "M")
                        ?.replace(" / ", "/")
                        ?: "等待网络数据"
                    Text(
                        text = compactCa,
                        color = soft.textSecondary,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.Medium,
                        textAlign = TextAlign.Center,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    FlowRow(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(4.dp, Alignment.CenterHorizontally),
                        verticalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        if (snap.carriers.isNotEmpty()) {
                            snap.carriers.forEach { c ->
                                val isPcc = c.role == "PCC"
                                Box(
                                    modifier = Modifier
                                        .clip(RoundedCornerShape(7.dp))
                                        .background(if (isPcc) soft.goodBg else soft.accentSoft)
                                        .padding(horizontal = 6.dp, vertical = 2.dp),
                                ) {
                                    Text(
                                        text = c.band + (c.dlMhz?.let { " ${it.toInt()}M" } ?: ""),
                                        color = if (isPcc) soft.goodFg else soft.accent,
                                        fontSize = 10.5.sp,
                                        fontWeight = FontWeight.Bold,
                                        maxLines = 1,
                                    )
                                }
                            }
                        } else if (rf.bandTag.isNotBlank() && rf.bandTag != "--") {
                            Box(
                                modifier = Modifier
                                    .clip(RoundedCornerShape(7.dp))
                                    .background(soft.accentSoft)
                                    .padding(horizontal = 6.dp, vertical = 2.dp),
                            ) {
                                Text(
                                    text = rf.bandTag,
                                    color = soft.accent,
                                    fontSize = 10.5.sp,
                                    fontWeight = FontWeight.Bold,
                                    maxLines = 1,
                                )
                            }
                        }
                    }
                }
                Box(
                    modifier = Modifier
                        .padding(horizontal = 10.dp)
                        .width(1.dp)
                        .height(76.dp)
                        .background(soft.hairline),
                )
                Column(
                    modifier = Modifier.widthIn(min = 80.dp),
                    horizontalAlignment = Alignment.End,
                    verticalArrangement = Arrangement.Center,
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Rounded.ArrowDownward, contentDescription = null, tint = soft.goodFg, modifier = Modifier.size(11.dp))
                        Spacer(Modifier.width(2.dp))
                        Text("下行", color = soft.textMuted, fontSize = 10.sp)
                    }
                    Row(verticalAlignment = Alignment.Bottom) {
                        Text(
                            text = dlVal,
                            color = soft.textPrimary,
                            style = TextStyle(
                                fontSize = 17.5.sp,
                                fontWeight = FontWeight.ExtraBold,
                                fontFeatureSettings = "tnum",
                            ),
                            maxLines = 1,
                        )
                        Spacer(Modifier.width(2.dp))
                        Text(dlUnit, color = soft.textSecondary, fontSize = 10.sp, modifier = Modifier.padding(bottom = 1.dp))
                    }
                    Box(
                        modifier = Modifier
                            .padding(vertical = 6.dp)
                            .width(58.dp)
                            .height(1.dp)
                            .background(soft.hairline),
                    )
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Rounded.ArrowUpward, contentDescription = null, tint = soft.accent, modifier = Modifier.size(11.dp))
                        Spacer(Modifier.width(2.dp))
                        Text("上行", color = soft.textMuted, fontSize = 10.sp)
                    }
                    Row(verticalAlignment = Alignment.Bottom) {
                        Text(
                            text = ulVal,
                            color = soft.textPrimary,
                            style = TextStyle(
                                fontSize = 17.5.sp,
                                fontWeight = FontWeight.ExtraBold,
                                fontFeatureSettings = "tnum",
                            ),
                            maxLines = 1,
                        )
                        Spacer(Modifier.width(2.dp))
                        Text(ulUnit, color = soft.textSecondary, fontSize = 10.sp, modifier = Modifier.padding(bottom = 1.dp))
                    }
                }
            }
        }

        // 2x2 Bento Grid (Row 1: Signal Score Ring + Monthly Traffic Quota)
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            BentoCard(
                modifier = Modifier.weight(1f),
                padding = 12.dp,
                onClick = { showRfSheet = true },
            ) {
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("信号质量", color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                    TonePill(rf.gradeText.replace("信号", ""), rf.gradeTone)
                }
                Spacer(Modifier.height(8.dp))
                val ringColor = when (rf.gradeTone) {
                    "good" -> Color(0xFF10B981)
                    "warn" -> Color(0xFFF59E0B)
                    "bad" -> Color(0xFFEF4444)
                    else -> soft.accent
                }
                val sweep by animateFloatAsState(
                    targetValue = ((rf.score ?: 0.0).toFloat() / 10f).coerceIn(0f, 1f) * 270f,
                    animationSpec = tween(550),
                    label = "scoreSweep",
                )
                Box(modifier = Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                    Box(modifier = Modifier.size(68.dp), contentAlignment = Alignment.Center) {
                        Canvas(modifier = Modifier.size(64.dp)) {
                            drawArc(
                                color = soft.track,
                                startAngle = 135f,
                                sweepAngle = 270f,
                                useCenter = false,
                                style = Stroke(width = 7.dp.toPx(), cap = StrokeCap.Round),
                            )
                            drawArc(
                                color = ringColor,
                                startAngle = 135f,
                                sweepAngle = sweep,
                                useCenter = false,
                                style = Stroke(width = 7.dp.toPx(), cap = StrokeCap.Round),
                            )
                        }
                        Column(horizontalAlignment = Alignment.CenterHorizontally) {
                            Text(
                                text = rf.score?.let { String.format(Locale.US, "%.1f", it) } ?: "--",
                                color = soft.textPrimary,
                                fontSize = 18.sp,
                                fontWeight = FontWeight.ExtraBold,
                            )
                            Text("评分", color = soft.textMuted, fontSize = 9.sp)
                        }
                    }
                }
                Spacer(Modifier.height(6.dp))
                Text(
                    text = "RSRP ${rf.rsrp?.toInt() ?: "--"} · SINR ${rf.sinr?.toInt() ?: "--"}",
                    color = soft.textMuted,
                    fontSize = 10.5.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }

            BentoCard(
                modifier = Modifier.weight(1f),
                padding = 12.dp,
                onClick = { showQuotaSheet = true },
            ) {
                Text("本月流量", color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                Spacer(Modifier.height(6.dp))
                val monthGb = snap.traffic.monthTotalGb ?: 0.0
                Text(
                    text = formatGb(snap.traffic.monthTotalGb),
                    color = soft.textPrimary,
                    fontSize = 20.sp,
                    fontWeight = FontWeight.ExtraBold,
                    maxLines = 1,
                )
                Text(
                    text = "今日 ${formatGb(snap.traffic.todayGb)}",
                    color = soft.textMuted,
                    fontSize = 11.sp,
                )
                Spacer(Modifier.height(8.dp))
                val limit = state.quota.limitGb
                val ratio = if (limit > 0) (monthGb / limit).toFloat().coerceIn(0f, 1f) else 0f
                val barColor = when {
                    limit <= 0 -> soft.accent
                    monthGb >= limit -> Color(0xFFEF4444)
                    ratio * 100 >= state.quota.warnPct -> Color(0xFFF59E0B)
                    else -> soft.accent
                }
                LinearProgressIndicator(
                    progress = { if (limit > 0) ratio else 0.0f },
                    color = barColor,
                    trackColor = soft.track,
                    gapSize = 0.dp,
                    drawStopIndicator = {},
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(6.dp)
                        .clip(CircleShape),
                )
                Spacer(Modifier.height(5.dp))
                Text(
                    text = if (limit > 0) "上限 ${limit.toInt()} GB · ${(ratio * 100).toInt()}%" else "点击设置月预警",
                    color = soft.textMuted,
                    fontSize = 10.5.sp,
                    maxLines = 1,
                )
                Spacer(Modifier.height(5.dp))
                Text(
                    text = "↓${formatGb(snap.traffic.monthDlGb)}  ↑${formatGb(snap.traffic.monthUlGb)}",
                    color = soft.textSecondary,
                    fontSize = 10.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }

        // Row 2: System Resources + Wi-Fi 7 & Clients
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            BentoCard(modifier = Modifier.weight(1f), padding = 12.dp) {
                Text("硬件状态", color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                ResourceRow("CPU", snap.system.cpuPct, soft.accent)
                Spacer(Modifier.height(6.dp))
                ResourceRow("内存", snap.system.ramPct, Color(0xFF10B981))
                Spacer(Modifier.height(8.dp))
                Text(
                    text = "运行 ${snap.system.uptimeText}" + (snap.system.flashPct?.let { " · 闪存 $it%" } ?: ""),
                    color = soft.textMuted,
                    fontSize = 10.5.sp,
                    maxLines = 1,
                )
            }

            BentoCard(
                modifier = Modifier.weight(1f),
                padding = 12.dp,
                onClick = { onJumpTab(NavTab.CONNECT) },
            ) {
                Text("无线与终端", color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                Text(
                    text = "${snap.clientCount} 台在线",
                    color = soft.textPrimary,
                    fontSize = 18.sp,
                    fontWeight = FontWeight.ExtraBold,
                )
                Spacer(Modifier.height(6.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                    val bands = state.wifiBands.map { it.band }.distinct()
                    val fallbackBands = if (snap.family == "zlt") listOf("6G", "5G", "2.4G") else listOf("5G", "2.4G")
                    (if (bands.isNotEmpty()) bands else fallbackBands).forEach { b ->
                        val tone = when (b) {
                            "6G" -> "6g"
                            "5G" -> "5g"
                            else -> "24g"
                        }
                        TonePill(b, tone)
                    }
                }
                Spacer(Modifier.height(6.dp))
                Text(
                    text = if (snap.family == "zlt") "点击管理 Wi-Fi 与 SIM" else "点击管理 Wi-Fi 与设备",
                    color = soft.textMuted,
                    fontSize = 10.5.sp,
                    maxLines = 1,
                )
            }
        }

        // Quick Radio Strip
        if (snap.carriers.isNotEmpty()) {
            BentoCard(
                modifier = Modifier.fillMaxWidth(),
                padding = 12.dp,
                onClick = { onJumpTab(NavTab.RADIO) },
            ) {
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("载波聚合", color = soft.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Bold)
                    Text(rf.caSummary, color = soft.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                }
                Spacer(Modifier.height(8.dp))
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    snap.carriers.chunked(2).forEach { pair ->
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp), modifier = Modifier.fillMaxWidth()) {
                            pair.forEach { c ->
                                Row(
                                    modifier = Modifier
                                        .weight(1f)
                                        .clip(RoundedCornerShape(10.dp))
                                        .background(soft.surfaceSubtle)
                                        .padding(horizontal = 9.dp, vertical = 7.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(7.dp),
                                ) {
                                    TonePill(c.role, if (c.role == "PCC") "good" else "indigo")
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(
                                            text = c.band + (c.dlMhz?.let { " · ${it.toInt()}M" } ?: ""),
                                            color = soft.textPrimary,
                                            fontSize = 12.5.sp,
                                            fontWeight = FontWeight.Bold,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                        Text(
                                            text = "PCI ${c.pci}",
                                            color = soft.textMuted,
                                            fontSize = 10.5.sp,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }
                                }
                            }
                            if (pair.size == 1 && snap.carriers.size > 1) {
                                Spacer(Modifier.weight(1f))
                            }
                        }
                    }
                }
            }
        }
    }

    if (showRfSheet) {
        ModalBottomSheet(
            onDismissRequest = { showRfSheet = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = soft.card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .padding(horizontal = 20.dp)
                    .padding(bottom = 20.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("5G 射频工程参数", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                val rows = listOf(
                    "RSRP / RSRQ" to "${rf.rsrp?.toInt() ?: "--"} dBm / ${rf.rsrq?.toInt() ?: "--"} dB",
                    "SINR / RSSI" to "${rf.sinr?.toInt() ?: "--"} dB / ${rf.rssi?.toInt() ?: "--"} dBm",
                    "MIMO 层数 / CQI" to "${rf.rank.ifBlank { "--" }} / ${rf.cqi.ifBlank { "--" }}",
                    "MCS (下/上)" to "${rf.dlMcs.ifBlank { "--" }} / ${rf.ulMcs.ifBlank { "--" }}",
                    "最高调制 (下/上)" to "${rf.maxDlQam.ifBlank { "--" }} / ${rf.maxUlQam.ifBlank { "--" }}",
                    "BLER" to (rf.bler.ifBlank { "--" } + if (rf.bler.isNotBlank()) "%" else ""),
                    "gNB / TAC" to "${rf.gnbId.ifBlank { "--" }} / ${rf.tac.ifBlank { "--" }}",
                    "APN" to snap.identity.apn.ifBlank { "--" },
                ) + if (rf.txPowerPusch.isNotBlank() || rf.txPowerPucch.isNotBlank()) {
                    listOf(
                        "发射功率 (PUSCH / PUCCH)" to "${rf.txPowerPusch.ifBlank { "--" }} / ${rf.txPowerPucch.ifBlank { "--" }} dBm",
                    )
                } else emptyList()
                rows.forEach { (k, v) ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .background(soft.surfaceSubtle)
                            .padding(horizontal = 12.dp, vertical = 10.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text(k, color = soft.textSecondary, fontSize = 13.sp)
                        Text(v, color = soft.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.Bold)
                    }
                }
            }
        }
    }

    if (showQuotaSheet) {
        var gbText by remember(state.quota) { mutableStateOf(if (state.quota.limitGb > 0) state.quota.limitGb.toInt().toString() else "") }
        var warnText by remember(state.quota) { mutableStateOf(state.quota.warnPct.toString()) }
        ModalBottomSheet(
            onDismissRequest = { showQuotaSheet = false },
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
                Text("月流量预警设置", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text("仅保存在本机，不会修改路由器配置。", color = soft.textMuted, fontSize = 12.5.sp)
                OutlinedTextField(
                    value = gbText,
                    onValueChange = { gbText = it.filter { ch -> ch.isDigit() || ch == '.' } },
                    label = { Text("每月流量上限（GB，0 为不限制）") },
                    singleLine = true,
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.fillMaxWidth(),
                )
                OutlinedTextField(
                    value = warnText,
                    onValueChange = { warnText = it.filter(Char::isDigit) },
                    label = { Text("预警阈值（%）") },
                    singleLine = true,
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.fillMaxWidth(),
                )
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    OutlinedButton(
                        onClick = { showQuotaSheet = false },
                        modifier = Modifier.weight(1f),
                    ) { Text("取消") }
                    Button(
                        onClick = {
                            val gb = gbText.toDoubleOrNull() ?: 0.0
                            val warn = (warnText.toIntOrNull() ?: 80).coerceIn(1, 100)
                            onSaveQuota(QuotaConfig(gb, warn))
                            showQuotaSheet = false
                        },
                        colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                        modifier = Modifier.weight(1f),
                    ) { Text("保存") }
                }
            }
        }
    }
}

@Composable
private fun ResourceRow(label: String, pct: Double?, color: Color) {
    val soft = LocalSoftPalette.current
    Column {
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            Text(label, color = soft.textMuted, fontSize = 11.5.sp)
            Text(
                text = pct?.let { String.format(Locale.US, "%.1f%%", it) } ?: "--",
                color = soft.textPrimary,
                fontSize = 12.sp,
                fontWeight = FontWeight.Bold,
            )
        }
        Spacer(Modifier.height(4.dp))
        LinearProgressIndicator(
            progress = { ((pct ?: 0.0) / 100.0).toFloat().coerceIn(0f, 1f) },
            color = color,
            trackColor = soft.track,
            gapSize = 0.dp,
            drawStopIndicator = {},
            modifier = Modifier
                .fillMaxWidth()
                .height(6.dp)
                .clip(CircleShape),
        )
    }
}
