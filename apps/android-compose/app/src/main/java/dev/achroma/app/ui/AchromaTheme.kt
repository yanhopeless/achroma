package dev.achroma.app.ui

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext

private val StudioLightScheme = lightColorScheme(
    primary = Color(0xFF2563EB),
    onPrimary = Color(0xFFFFFFFF),
    primaryContainer = Color(0xFFDBEAFE),
    onPrimaryContainer = Color(0xFF1E3A8A),
    secondary = Color(0xFF475569),
    background = Color(0xFFF4F6F9),
    onBackground = Color(0xFF0F172A),
    surface = Color(0xFFF4F6F9),
    onSurface = Color(0xFF0F172A),
    surfaceVariant = Color(0xFFE8ECF2),
    onSurfaceVariant = Color(0xFF475569),
    surfaceContainer = Color(0xFFFFFFFF),
    surfaceContainerHigh = Color(0xFFF8FAFC),
    outline = Color(0xFFCBD5E1)
)

private val StudioDarkScheme = darkColorScheme(
    primary = Color(0xFF4D8DF6),
    onPrimary = Color(0xFF0A1429),
    primaryContainer = Color(0xFF1E3A5F),
    onPrimaryContainer = Color(0xFFD6E6FF),
    secondary = Color(0xFF94A3B8),
    background = Color(0xFF13161B),
    onBackground = Color(0xFFF1F5F9),
    surface = Color(0xFF13161B),
    onSurface = Color(0xFFF1F5F9),
    surfaceVariant = Color(0xFF1E242E),
    onSurfaceVariant = Color(0xFF94A3B8),
    surfaceContainer = Color(0xFF1B1F27),
    surfaceContainerHigh = Color(0xFF232934),
    outline = Color(0xFF2F3746)
)

private val NeutralGrayDarkScheme = darkColorScheme(
    primary = Color(0xFFDADADA),
    onPrimary = Color(0xFF141414),
    primaryContainer = Color(0xFF343434),
    onPrimaryContainer = Color(0xFFEEEEEE),
    secondary = Color(0xFFA0A0A0),
    background = Color(0xFF1C1C1C),
    onBackground = Color(0xFFE6E6E6),
    surface = Color(0xFF1C1C1C),
    onSurface = Color(0xFFE6E6E6),
    surfaceVariant = Color(0xFF242424),
    onSurfaceVariant = Color(0xFFA2A2A2),
    surfaceContainer = Color(0xFF242424),
    surfaceContainerHigh = Color(0xFF2E2E2E),
    outline = Color(0xFF383838)
)

@Composable
fun AchromaTheme(
    themeMode: String,
    content: @Composable () -> Unit
) {
    val context = LocalContext.current
    val systemDark = isSystemInDarkTheme()
    val useDark = when (themeMode) {
        "light" -> false
        "dark", "neutral_gray" -> true
        else -> systemDark
    }

    val scheme = when {
        themeMode == "neutral_gray" -> NeutralGrayDarkScheme
        themeMode == "light" -> StudioLightScheme
        themeMode == "dark" -> StudioDarkScheme
        Build.VERSION.SDK_INT >= Build.VERSION_CODES.S -> {
            if (useDark) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
        }
        useDark -> StudioDarkScheme
        else -> StudioLightScheme
    }

    MaterialTheme(colorScheme = scheme, content = content)
}
