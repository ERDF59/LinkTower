package com.linktower.cpe.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Message
import androidx.compose.material.icons.rounded.CellTower
import androidx.compose.material.icons.rounded.Dashboard
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Router
import androidx.compose.material.icons.rounded.Thermostat
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.PlatformTextStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.linktower.cpe.core.NavTab
import com.linktower.cpe.core.UiState
import com.linktower.cpe.ui.theme.LocalSoftPalette
import java.util.Locale

fun maskSecret(raw: String): String {
    val s = raw.trim()
    if (s.isEmpty() || s == "--") return "--"
    if (s.length <= 8) return s
    return "${s.take(4)}••••${s.takeLast(4)}"
}

fun formatSpeedPair(kbps: Double): Pair<String, String> {
    if (kbps >= 1024.0) {
        val mbps = kbps * 8.0 / 1000.0
        return String.format(Locale.US, if (mbps >= 100) "%.0f" else "%.1f", mbps) to "Mbps"
    }
    return String.format(Locale.US, "%.1f", kbps.coerceAtLeast(0.0)) to "KB/s"
}

fun formatGb(gb: Double?): String {
    if (gb == null || !gb.isFinite() || gb < 0.0) return "--"
    return when {
        gb >= 100.0 -> String.format(Locale.US, "%.1f GB", gb)
        gb >= 1.0 -> String.format(Locale.US, "%.2f GB", gb)
        else -> String.format(Locale.US, "%.0f MB", gb * 1024.0)
    }
}

@Composable
fun BentoCard(
    modifier: Modifier = Modifier,
    padding: Dp = 13.dp,
    onClick: (() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val soft = LocalSoftPalette.current
    val shape = RoundedCornerShape(18.dp)
    Surface(
        modifier = modifier
            .then(
                if (!soft.isDark) {
                    Modifier.shadow(
                        elevation = 10.dp,
                        shape = shape,
                        ambientColor = Color(0x3394A3B8),
                        spotColor = Color(0x2894A3B8),
                    )
                } else Modifier
            )
            .clip(shape)
            .then(if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier),
        shape = shape,
        color = soft.card,
        border = BorderStroke(1.dp, soft.cardBorder),
    ) {
        Column(modifier = Modifier.padding(padding), content = content)
    }
}

@Composable
fun TonePill(
    text: String,
    tone: String,
    modifier: Modifier = Modifier,
) {
    val soft = LocalSoftPalette.current
    val (bg, fg) = when (tone) {
        "good" -> soft.goodBg to soft.goodFg
        "warn" -> soft.warnBg to soft.warnFg
        "bad" -> soft.badBg to soft.badFg
        "6g" -> soft.band6gBg to soft.band6gFg
        "5g" -> soft.band5gBg to soft.band5gFg
        "24g" -> soft.band24gBg to soft.band24gFg
        "eth" -> soft.ethBg to soft.ethFg
        else -> soft.accentSoft to soft.accent
    }
    Box(
        modifier = modifier
            .clip(CircleShape)
            .background(bg)
            .padding(horizontal = 8.dp, vertical = 3.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = text,
            color = fg,
            fontSize = 11.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

private fun NavTab.icon(): ImageVector = when (this) {
    NavTab.DASHBOARD -> Icons.Rounded.Dashboard
    NavTab.RADIO -> Icons.Rounded.CellTower
    NavTab.CONNECT -> Icons.Rounded.Router
    NavTab.SMS -> Icons.AutoMirrored.Rounded.Message
    NavTab.DEVICE -> Icons.Rounded.Tune
}

/**
 * Phone-style 4-bar cellular signal indicator.
 */
@Composable
fun SignalBars(
    bars: Int,
    activeColor: Color,
    inactiveColor: Color,
    modifier: Modifier = Modifier,
) {
    val heights = listOf(3.5.dp, 5.5.dp, 7.5.dp, 9.5.dp)
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(1.8.dp),
        verticalAlignment = Alignment.Bottom,
    ) {
        heights.forEachIndexed { idx, h ->
            Box(
                modifier = Modifier
                    .width(2.6.dp)
                    .height(h)
                    .clip(RoundedCornerShape(1.3.dp))
                    .background(if (idx < bars) activeColor else inactiveColor),
            )
        }
    }
}

/**
 * Persistent global top status bar shared across all 5 tabs:
 * Left: device switcher | Center: RAT + phone-style signal bars | Right: temp + refresh.
 */
@Composable
fun LinkTowerTopBar(
    state: UiState,
    onOpenLogin: () -> Unit,
    onRefresh: () -> Unit,
    onClickSignal: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val soft = LocalSoftPalette.current
    val snap = state.snapshot
    val rf = snap.rf
    val spin by animateFloatAsState(if (state.refreshing) 360f else 0f, tween(520), label = "topBarSpin")

    val (bars, barColor) = when {
        !snap.online || (rf.rsrp == null && rf.score == null) -> 0 to soft.textMuted
        (rf.rsrp != null && rf.rsrp >= -85.0) || (rf.score != null && rf.score >= 8.5) -> 4 to soft.goodFg
        (rf.rsrp != null && rf.rsrp >= -98.0) || (rf.score != null && rf.score >= 6.5) -> 3 to soft.goodFg
        (rf.rsrp != null && rf.rsrp >= -110.0) || (rf.score != null && rf.score >= 4.5) -> 2 to soft.warnFg
        else -> 1 to soft.badFg
    }

    Box(
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 6.dp),
    ) {
        // Left: Device switcher pill
        Surface(
            shape = CircleShape,
            color = soft.card,
            border = BorderStroke(1.dp, soft.cardBorder),
            modifier = Modifier
                .align(Alignment.CenterStart)
                .widthIn(max = 148.dp)
                .clip(CircleShape)
                .clickable(onClick = onOpenLogin),
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    modifier = Modifier
                        .size(7.dp)
                        .clip(CircleShape)
                        .background(if (snap.online) Color(0xFF10B981) else soft.textMuted),
                )
                Spacer(Modifier.width(6.dp))
                Text(
                    text = state.activeProfile?.name?.ifBlank { snap.identity.model } ?: snap.identity.model,
                    color = soft.textPrimary,
                    fontWeight = FontWeight.Bold,
                    fontSize = 12.5.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false),
                )
                Icon(Icons.Rounded.KeyboardArrowDown, contentDescription = null, tint = soft.textMuted, modifier = Modifier.size(16.dp))
            }
        }

        // Center: Network RAT + Phone-style Signal Bars
        Surface(
            shape = CircleShape,
            color = soft.card,
            border = BorderStroke(1.dp, soft.cardBorder),
            modifier = Modifier
                .align(Alignment.Center)
                .clip(CircleShape)
                .clickable(onClick = onClickSignal),
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = rf.ratMode.ifBlank { "--" },
                    color = soft.accent,
                    style = TextStyle(
                        fontSize = 12.sp,
                        lineHeight = 12.sp,
                        fontWeight = FontWeight.ExtraBold,
                        platformStyle = PlatformTextStyle(includeFontPadding = false),
                    ),
                    maxLines = 1,
                    modifier = Modifier.alignByBaseline(),
                )
                Spacer(Modifier.width(5.dp))
                SignalBars(
                    bars = bars,
                    activeColor = barColor,
                    inactiveColor = soft.track,
                    modifier = Modifier.alignBy { it.measuredHeight },
                )
            }
        }

        // Right: Temperature + Refresh
        Row(
            modifier = Modifier.align(Alignment.CenterEnd),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            snap.system.tempC?.let { temp ->
                Surface(
                    shape = CircleShape,
                    color = soft.card,
                    border = BorderStroke(1.dp, soft.cardBorder),
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(
                            Icons.Rounded.Thermostat,
                            contentDescription = null,
                            tint = if (temp >= 72) soft.badFg else if (temp >= 62) soft.warnFg else soft.goodFg,
                            modifier = Modifier.size(13.dp),
                        )
                        Text(
                            text = String.format(Locale.US, "%.1f°", temp),
                            color = soft.textPrimary,
                            fontSize = 11.5.sp,
                            fontWeight = FontWeight.Bold,
                        )
                    }
                }
            }
            Surface(
                shape = CircleShape,
                color = soft.card,
                border = BorderStroke(1.dp, soft.cardBorder),
            ) {
                IconButton(onClick = onRefresh, modifier = Modifier.size(32.dp)) {
                    Icon(
                        Icons.Rounded.Refresh,
                        contentDescription = "刷新",
                        tint = soft.accent,
                        modifier = Modifier
                            .size(17.dp)
                            .rotate(spin),
                    )
                }
            }
        }
    }
}

/**
 * Floating frosted-glass 5-Tab Capsule Dock for Compact screens (<600dp).
 */
@Composable
fun LinkTowerDock(
    activeTab: NavTab,
    unreadSms: Int,
    onSelect: (NavTab) -> Unit,
    modifier: Modifier = Modifier,
) {
    val soft = LocalSoftPalette.current
    Box(
        modifier = modifier
            .fillMaxWidth()
            .background(
                Brush.verticalGradient(
                    0.0f to Color.Transparent,
                    0.34f to soft.canvas.copy(alpha = 0.88f),
                    0.62f to soft.canvas,
                    1.0f to soft.canvas,
                ),
            )
            .navigationBarsPadding()
            .padding(start = 12.dp, end = 12.dp, top = 12.dp, bottom = 6.dp),
        contentAlignment = Alignment.Center,
    ) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .shadow(
                    elevation = if (soft.isDark) 16.dp else 12.dp,
                    shape = RoundedCornerShape(24.dp),
                    ambientColor = if (soft.isDark) Color(0x88000000) else Color(0x4094A3B8),
                    spotColor = if (soft.isDark) Color(0x88000000) else Color(0x3894A3B8),
                ),
            shape = RoundedCornerShape(24.dp),
            color = soft.dockBg,
            border = BorderStroke(1.dp, soft.cardBorder),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 6.dp, vertical = 6.dp),
                horizontalArrangement = Arrangement.SpaceEvenly,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                NavTab.entries.forEach { tab ->
                    val selected = tab == activeTab
                    val pillBg by animateColorAsState(
                        if (selected) soft.accent else Color.Transparent,
                        tween(180),
                        label = "dockPillBg",
                    )
                    val iconTint by animateColorAsState(
                        if (selected) Color.White else soft.textMuted,
                        tween(180),
                        label = "dockIconTint",
                    )
                    val textColor by animateColorAsState(
                        if (selected) soft.accent else soft.textMuted,
                        tween(180),
                        label = "dockText",
                    )
                    Column(
                        modifier = Modifier
                            .weight(1f)
                            .clickable(
                                indication = null,
                                interactionSource = remember { MutableInteractionSource() },
                                onClick = { onSelect(tab) },
                            )
                            .padding(vertical = 1.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Box(
                                modifier = Modifier
                                    .width(38.dp)
                                    .height(28.dp)
                                    .clip(RoundedCornerShape(10.dp))
                                    .background(pillBg),
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(
                                    imageVector = tab.icon(),
                                    contentDescription = tab.label,
                                    tint = iconTint,
                                    modifier = Modifier.size(18.dp),
                                )
                            }
                            if (tab == NavTab.SMS && unreadSms > 0) {
                                Box(
                                    modifier = Modifier
                                        .align(Alignment.TopEnd)
                                        .offset(x = 6.dp, y = (-3).dp)
                                        .background(Color(0xFFEF4444), CircleShape)
                                        .padding(horizontal = 4.dp, vertical = 1.dp),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Text(
                                        text = if (unreadSms > 99) "99+" else "$unreadSms",
                                        color = Color.White,
                                        fontSize = 8.5.sp,
                                        fontWeight = FontWeight.Bold,
                                    )
                                }
                            }
                        }
                        Spacer(Modifier.height(2.dp))
                        Text(
                            text = tab.label,
                            color = textColor,
                            fontSize = 10.sp,
                            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                            maxLines = 1,
                        )
                    }
                }
            }
        }
    }
}

/**
 * Left-docked Material 3 Navigation Rail for Medium/Expanded screens (>=600dp).
 */
@Composable
fun LinkTowerRail(
    activeTab: NavTab,
    unreadSms: Int,
    onSelect: (NavTab) -> Unit,
    modifier: Modifier = Modifier,
) {
    val soft = LocalSoftPalette.current
    Surface(
        modifier = modifier
            .fillMaxHeight()
            .padding(start = 10.dp, top = 8.dp, bottom = 8.dp)
            .width(72.dp),
        shape = RoundedCornerShape(26.dp),
        color = soft.dockBg,
        border = BorderStroke(1.dp, soft.cardBorder),
    ) {
        Column(
            modifier = Modifier.padding(vertical = 8.dp, horizontal = 4.dp),
            verticalArrangement = Arrangement.SpaceEvenly,
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            NavTab.entries.forEach { tab ->
                val selected = tab == activeTab
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable(
                            indication = null,
                            interactionSource = remember { MutableInteractionSource() },
                            onClick = { onSelect(tab) },
                        )
                        .padding(vertical = 2.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Box(
                            modifier = Modifier
                                .size(width = 42.dp, height = 30.dp)
                                .clip(RoundedCornerShape(10.dp))
                                .background(if (selected) soft.accent else Color.Transparent),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = tab.icon(),
                                contentDescription = tab.label,
                                tint = if (selected) Color.White else soft.textMuted,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                        if (tab == NavTab.SMS && unreadSms > 0) {
                            Box(
                                modifier = Modifier
                                    .align(Alignment.TopEnd)
                                    .offset(x = 5.dp, y = (-3).dp)
                                    .background(Color(0xFFEF4444), CircleShape)
                                    .padding(horizontal = 4.dp, vertical = 1.dp),
                            ) {
                                Text(
                                    text = if (unreadSms > 99) "99+" else "$unreadSms",
                                    color = Color.White,
                                    fontSize = 8.5.sp,
                                    fontWeight = FontWeight.Bold,
                                )
                            }
                        }
                    }
                    Spacer(Modifier.height(2.dp))
                    Text(
                        text = tab.label,
                        color = if (selected) soft.accent else soft.textMuted,
                        fontSize = 10.sp,
                        fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                        maxLines = 1,
                    )
                }
            }
        }
    }
}
