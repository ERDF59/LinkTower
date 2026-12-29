package com.linktower.cpe.ui.theme

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import com.linktower.cpe.core.ThemeMode

@Immutable
data class SoftPalette(
    val isDark: Boolean,
    val canvas: Color,
    val card: Color,
    val cardBorder: Color,
    val surfaceSubtle: Color,
    val track: Color,
    val hairline: Color,
    val textPrimary: Color,
    val textSecondary: Color,
    val textMuted: Color,
    val accent: Color,
    val accentSoft: Color,
    val goodBg: Color,
    val goodFg: Color,
    val warnBg: Color,
    val warnFg: Color,
    val badBg: Color,
    val badFg: Color,
    val band6gBg: Color,
    val band6gFg: Color,
    val band5gBg: Color,
    val band5gFg: Color,
    val band24gBg: Color,
    val band24gFg: Color,
    val ethBg: Color,
    val ethFg: Color,
    val dockBg: Color,
)

private val LightSoft = SoftPalette(
    isDark = false,
    canvas = Color(0xFFF1F5F9),
    card = Color(0xFFFFFFFF),
    cardBorder = Color(0x120F172A),
    surfaceSubtle = Color(0xFFF1F5F9),
    track = Color(0xFFE2E8F0),
    hairline = Color(0xFFEEF2F7),
    textPrimary = Color(0xFF0F172A),
    textSecondary = Color(0xFF475569),
    textMuted = Color(0xFF94A3B8),
    accent = Color(0xFF6366F1),
    accentSoft = Color(0x1F6366F1),
    goodBg = Color(0x2410B981),
    goodFg = Color(0xFF047857),
    warnBg = Color(0x29F59E0B),
    warnFg = Color(0xFFB45309),
    badBg = Color(0x24EF4444),
    badFg = Color(0xFFDC2626),
    band6gBg = Color(0x248B5CF6),
    band6gFg = Color(0xFF7C3AED),
    band5gBg = Color(0x246366F1),
    band5gFg = Color(0xFF4F46E5),
    band24gBg = Color(0x2414B8A6),
    band24gFg = Color(0xFF0F766E),
    ethBg = Color(0x2464748B),
    ethFg = Color(0xFF475569),
    dockBg = Color(0xFCFFFFFF),
)

private val DarkSoft = SoftPalette(
    isDark = true,
    canvas = Color(0xFF0E1117),
    card = Color(0xFF171B24),
    cardBorder = Color(0x16FFFFFF),
    surfaceSubtle = Color(0xFF212633),
    track = Color(0x22FFFFFF),
    hairline = Color(0x14FFFFFF),
    textPrimary = Color(0xFFF1F5F9),
    textSecondary = Color(0xFFCBD5E1),
    textMuted = Color(0xFF8392A5),
    accent = Color(0xFF818CF8),
    accentSoft = Color(0x2E818CF8),
    goodBg = Color(0x2E34D399),
    goodFg = Color(0xFF6EE7B7),
    warnBg = Color(0x2EFBBF24),
    warnFg = Color(0xFFFCD34D),
    badBg = Color(0x2EF87171),
    badFg = Color(0xFFFCA5A5),
    band6gBg = Color(0x30A78BFA),
    band6gFg = Color(0xFFC4B5FD),
    band5gBg = Color(0x30818CF8),
    band5gFg = Color(0xFFA5B4FC),
    band24gBg = Color(0x302DD4BF),
    band24gFg = Color(0xFF5EEAD4),
    ethBg = Color(0x2C94A3B8),
    ethFg = Color(0xFFCBD5E1),
    dockBg = Color(0xF6151922),
)

val LocalSoftPalette = staticCompositionLocalOf { LightSoft }

private val LightScheme = lightColorScheme(
    primary = Color(0xFF6366F1),
    onPrimary = Color.White,
    primaryContainer = Color(0xFFE0E7FF),
    onPrimaryContainer = Color(0xFF1E1B4B),
    background = Color(0xFFF1F5F9),
    surface = Color(0xFFFFFFFF),
    surfaceVariant = Color(0xFFF1F5F9),
    onBackground = Color(0xFF0F172A),
    onSurface = Color(0xFF0F172A),
    onSurfaceVariant = Color(0xFF475569),
    error = Color(0xFFDC2626),
)

private val DarkScheme = darkColorScheme(
    primary = Color(0xFF818CF8),
    onPrimary = Color(0xFF1E1B4B),
    primaryContainer = Color(0xFF312E81),
    onPrimaryContainer = Color(0xFFE0E7FF),
    background = Color(0xFF0E1117),
    surface = Color(0xFF171B24),
    surfaceVariant = Color(0xFF212633),
    onBackground = Color(0xFFF1F5F9),
    onSurface = Color(0xFFF1F5F9),
    onSurfaceVariant = Color(0xFFCBD5E1),
    error = Color(0xFFF87171),
)

private val LinkTowerTypography = Typography(
    headlineLarge = TextStyle(fontSize = 28.sp, fontWeight = FontWeight.ExtraBold, letterSpacing = (-0.6).sp),
    headlineMedium = TextStyle(fontSize = 22.sp, fontWeight = FontWeight.Bold, letterSpacing = (-0.3).sp),
    titleLarge = TextStyle(fontSize = 18.sp, fontWeight = FontWeight.Bold),
    titleMedium = TextStyle(fontSize = 15.sp, fontWeight = FontWeight.SemiBold),
    bodyMedium = TextStyle(fontSize = 14.sp),
    bodySmall = TextStyle(fontSize = 12.sp),
    labelMedium = TextStyle(fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold),
    labelSmall = TextStyle(fontSize = 10.5.sp, fontWeight = FontWeight.SemiBold),
)

@Composable
fun LinkTowerTheme(
    themeMode: ThemeMode,
    dynamicColor: Boolean,
    content: @Composable () -> Unit,
) {
    val isDark = when (themeMode) {
        ThemeMode.SYSTEM -> isSystemInDarkTheme()
        ThemeMode.LIGHT -> false
        ThemeMode.DARK -> true
    }
    val context = LocalContext.current
    val useDynamic = dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S
    val scheme = when {
        useDynamic && isDark -> dynamicDarkColorScheme(context)
        useDynamic && !isDark -> dynamicLightColorScheme(context)
        isDark -> DarkScheme
        else -> LightScheme
    }
    val baseSoft = if (isDark) DarkSoft else LightSoft
    val soft = if (useDynamic) {
        baseSoft.copy(
            accent = scheme.primary,
            accentSoft = scheme.primary.copy(alpha = if (isDark) 0.24f else 0.14f),
        )
    } else baseSoft

    CompositionLocalProvider(
        LocalSoftPalette provides soft,
    ) {
        MaterialTheme(
            colorScheme = scheme,
            typography = LinkTowerTypography,
            content = content,
        )
    }
}
