package app.focusforge.android.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color

@Immutable
data class FocusPalette(
    val isDark: Boolean,
    val bgTop: Color,
    val bgBottom: Color,
    val cardSurface: Color,
    val cardBorder: Color,
    val inkPrimary: Color,
    val inkSecondary: Color,
    val accentPrimary: Color,
    val accentMint: Color,
    val accentAmber: Color,
    val accentDanger: Color,
    val heroStart: Color,
    val heroMid: Color,
    val heroEnd: Color,
    val navSurface: Color,
)

private val LightPalette = FocusPalette(
    isDark = false,
    bgTop = Color(0xFFEEF0FF),
    bgBottom = Color(0xFFF3FAF9),
    cardSurface = Color(0xD9FFFFFF),
    cardBorder = Color(0x99FFFFFF),
    inkPrimary = Color(0xFF1D2240),
    inkSecondary = Color(0xFF6B728E),
    accentPrimary = Color(0xFF5F54E8),
    accentMint = Color(0xFF18B59B),
    accentAmber = Color(0xFFF59E0B),
    accentDanger = Color(0xFFD9465A),
    heroStart = Color(0xFF232959),
    heroMid = Color(0xFF584AC4),
    heroEnd = Color(0xFF229C9A),
    navSurface = Color(0xEBFFFFFF),
)

private val DarkPalette = FocusPalette(
    isDark = true,
    bgTop = Color(0xFF121526),
    bgBottom = Color(0xFF19162B),
    cardSurface = Color(0xCC22263C),
    cardBorder = Color(0x2EFFFFFF),
    inkPrimary = Color(0xFFF3F5FF),
    inkSecondary = Color(0xFFA0A7C4),
    accentPrimary = Color(0xFF8B82FF),
    accentMint = Color(0xFF42E0C4),
    accentAmber = Color(0xFFFFB84D),
    accentDanger = Color(0xFFFF6B7F),
    heroStart = Color(0xFF1E224A),
    heroMid = Color(0xFF463AA3),
    heroEnd = Color(0xFF197A7D),
    navSurface = Color(0xEB1A1E32),
)

val LocalFocusPalette = staticCompositionLocalOf { LightPalette }

@Composable
fun FocusForgeTheme(
    darkTheme: Boolean,
    content: @Composable () -> Unit,
) {
    val palette = if (darkTheme) DarkPalette else LightPalette
    val colorScheme = if (darkTheme) {
        darkColorScheme(
            primary = palette.accentPrimary,
            secondary = palette.accentMint,
            background = palette.bgTop,
            surface = palette.cardSurface,
            error = palette.accentDanger,
        )
    } else {
        lightColorScheme(
            primary = palette.accentPrimary,
            secondary = palette.accentMint,
            background = palette.bgTop,
            surface = palette.cardSurface,
            error = palette.accentDanger,
        )
    }

    CompositionLocalProvider(LocalFocusPalette provides palette) {
        MaterialTheme(
            colorScheme = colorScheme,
            content = content,
        )
    }
}
