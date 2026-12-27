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

private val NeutralGrayDarkScheme = darkColorScheme(
    primary = Color(0xFFD0D0D0),
    onPrimary = Color(0xFF141414),
    primaryContainer = Color(0xFF383838),
    onPrimaryContainer = Color(0xFFECECEC),
    secondary = Color(0xFFA0A0A0),
    background = Color(0xFF1C1C1C),
    onBackground = Color(0xFFE2E2E2),
    surface = Color(0xFF1C1C1C),
    onSurface = Color(0xFFE2E2E2),
    surfaceVariant = Color(0xFF262626),
    onSurfaceVariant = Color(0xFFA8A8A8),
    surfaceContainer = Color(0xFF262626),
    surfaceContainerHigh = Color(0xFF303030),
    outline = Color(0xFF3D3D3D)
)

@Composable
fun AchromaTheme(
    effectiveNeutralGray: Boolean,
    content: @Composable () -> Unit
) {
    val context = LocalContext.current
    val dark = isSystemInDarkTheme()

    val scheme = when {
        // Strict zero-chroma neutral gray during measurement / spot / scanner alignment
        effectiveNeutralGray -> NeutralGrayDarkScheme
        // 100% genuine Android 12+ Material You / Monet dynamic color while browsing
        Build.VERSION.SDK_INT >= Build.VERSION_CODES.S -> {
            if (dark) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
        }
        dark -> darkColorScheme()
        else -> lightColorScheme()
    }

    MaterialTheme(colorScheme = scheme, content = content)
}
