package app.focusforge.android

import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.focusforge.android.data.FocusStateStore
import app.focusforge.android.data.FocusUiState
import app.focusforge.android.policy.PolicyEvaluator
import app.focusforge.android.service.ForegroundAppAccessibilityService
import app.focusforge.android.ui.components.FocusProgressRing
import app.focusforge.android.ui.components.GlassCard
import app.focusforge.android.ui.components.QuestItemCard
import app.focusforge.android.ui.components.ShieldToggleCard
import app.focusforge.android.ui.components.WeeklyFocusChart
import app.focusforge.android.ui.theme.FocusForgeTheme
import app.focusforge.android.ui.theme.LocalFocusPalette
import kotlinx.coroutines.delay

private enum class DashboardTab(val label: String, val icon: ImageVector) {
    OVERVIEW("Home", Icons.Rounded.SpaceDashboard),
    SHIELDS("Shields", Icons.Rounded.Shield),
    QUESTS("Quests", Icons.Rounded.EmojiEvents),
    SAFETY("Safety", Icons.Rounded.Security),
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val store = FocusStateStore(applicationContext)
        setContent {
            var uiState by remember { mutableStateOf(store.load()) }
            val updateState: (FocusUiState) -> Unit = { next ->
                uiState = next
                store.save(next)
            }
            FocusForgeTheme(darkTheme = uiState.darkTheme) {
                FocusForgeApp(uiState = uiState, onUpdate = updateState)
            }
        }
    }
}

@Composable
private fun FocusForgeApp(
    uiState: FocusUiState,
    onUpdate: (FocusUiState) -> Unit,
) {
    val p = LocalFocusPalette.current
    val context = LocalContext.current
    var selectedTab by remember { mutableStateOf(DashboardTab.OVERVIEW) }
    var nowMs by remember { mutableLongStateOf(System.currentTimeMillis()) }

    LaunchedEffect(uiState.sessionEndEpochMs) {
        while (uiState.sessionEndEpochMs > System.currentTimeMillis()) {
            nowMs = System.currentTimeMillis()
            delay(1_000L)
        }
        nowMs = System.currentTimeMillis()
    }

    val accessibilityEnabled = remember(selectedTab, nowMs / 5_000L) {
        isAccessibilityServiceEnabled(context)
    }

    Scaffold(
        containerColor = Color.Transparent,
        bottomBar = {
            NavigationBar(
                containerColor = p.navSurface,
                tonalElevation = 0.dp,
            ) {
                DashboardTab.entries.forEach { tab ->
                    NavigationBarItem(
                        selected = selectedTab == tab,
                        onClick = {
                            selectedTab = tab
                            if (tab == DashboardTab.SHIELDS && !uiState.questShieldsReviewed) {
                                onUpdate(uiState.copy(questShieldsReviewed = true, xpPoints = uiState.xpPoints + 25))
                            }
                            if (tab == DashboardTab.SAFETY && !uiState.questSafetyChecked) {
                                onUpdate(uiState.copy(questSafetyChecked = true, xpPoints = uiState.xpPoints + 25))
                            }
                        },
                        icon = { Icon(tab.icon, contentDescription = tab.label) },
                        label = { Text(tab.label, fontSize = 11.sp, fontWeight = FontWeight.SemiBold) },
                        colors = NavigationBarItemDefaults.colors(
                            selectedIconColor = p.accentPrimary,
                            selectedTextColor = p.accentPrimary,
                            indicatorColor = p.accentPrimary.copy(alpha = 0.14f),
                            unselectedIconColor = p.inkSecondary,
                            unselectedTextColor = p.inkSecondary,
                        ),
                    )
                }
            }
        },
    ) { padding ->
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(Brush.verticalGradient(listOf(p.bgTop, p.bgBottom)))
                .padding(padding),
        ) {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(horizontal = 20.dp, vertical = 18.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                item {
                    HeaderRow(
                        darkTheme = uiState.darkTheme,
                        streakDays = uiState.streakDays,
                        onToggleTheme = { onUpdate(uiState.copy(darkTheme = !uiState.darkTheme)) },
                    )
                }

                when (selectedTab) {
                    DashboardTab.OVERVIEW -> {
                        item {
                            HeroFocusCard(
                                uiState = uiState,
                                nowMs = nowMs,
                                onToggleSession = {
                                    if (uiState.sessionEndEpochMs > nowMs) {
                                        onUpdate(uiState.copy(sessionEndEpochMs = 0L))
                                    } else {
                                        val endMs = nowMs + uiState.sessionDurationMin * 60_000L
                                        val bonusXp = if (!uiState.questSessionStarted) 50 else 10
                                        onUpdate(
                                            uiState.copy(
                                                sessionEndEpochMs = endMs,
                                                questSessionStarted = true,
                                                xpPoints = uiState.xpPoints + bonusXp,
                                            )
                                        )
                                    }
                                },
                                onSelectDuration = { minutes ->
                                    if (uiState.sessionEndEpochMs <= nowMs) {
                                        onUpdate(uiState.copy(sessionDurationMin = minutes))
                                    }
                                },
                            )
                        }
                        item {
                            QuickMetricsRow(
                                activeShields = countActiveShields(uiState),
                                xpPoints = uiState.xpPoints,
                                accessibilityEnabled = accessibilityEnabled,
                            )
                        }
                        item {
                            WeeklyFocusChart(todayMinutes = uiState.totalFocusMinutesToday)
                        }
                    }

                    DashboardTab.SHIELDS -> {
                        item {
                            SectionLabel("UNIFIED SHIELD RULES")
                        }
                        item {
                            ShieldToggleCard(
                                icon = Icons.Rounded.ChatBubbleOutline,
                                tint = Color(0xFFE1306C),
                                title = "Instagram Shield",
                                subtitle = "Target: hide Feed, Explore & Reels while keeping DMs and Stories.",
                                statusBadge = if (uiState.instagramShield) "Policy ON · Adapter planned" else "Paused",
                                checked = uiState.instagramShield,
                                onCheckedChange = { onUpdate(uiState.copy(instagramShield = it)) },
                            )
                        }
                        item {
                            ShieldToggleCard(
                                icon = Icons.Rounded.PlayArrow,
                                tint = Color(0xFFFF0033),
                                title = "YouTube Shield",
                                subtitle = "Target: block Shorts shelf and player while keeping standard videos.",
                                statusBadge = if (uiState.youtubeShield) "Policy ON · Adapter planned" else "Paused",
                                checked = uiState.youtubeShield,
                                onCheckedChange = { onUpdate(uiState.copy(youtubeShield = it)) },
                            )
                        }
                        item {
                            ShieldToggleCard(
                                icon = Icons.Rounded.Language,
                                tint = Color(0xFF3B82F6),
                                title = "Web Shield",
                                subtitle = "URL-path filtering for /reels/ and /shorts/ on mobile browsers.",
                                statusBadge = if (uiState.webShield) "Policy ON · Browser ext ready" else "Paused",
                                checked = uiState.webShield,
                                onCheckedChange = { onUpdate(uiState.copy(webShield = it)) },
                            )
                        }
                        item {
                            ShieldToggleCard(
                                icon = Icons.Rounded.Apps,
                                tint = Color(0xFF10B981),
                                title = "App Shield",
                                subtitle = "Pause selected apps during an active focus session (requires Observer ON).",
                                statusBadge = if (uiState.appShield) "LIVE · ${uiState.blockedPackages.size} apps selected" else "Off",
                                checked = uiState.appShield,
                                onCheckedChange = { onUpdate(uiState.copy(appShield = it)) },
                            )
                        }
                        item {
                            GlassCard {
                                Text(
                                    text = "Apps Paused During Focus Session",
                                    color = p.inkPrimary,
                                    fontWeight = FontWeight.Bold,
                                    fontSize = 14.sp,
                                )
                                Spacer(Modifier.height(4.dp))
                                Text(
                                    text = "System Settings, Package Installer, Dialer, and FOCUSFORGE are always protected.",
                                    color = p.inkSecondary,
                                    fontSize = 11.sp,
                                )
                                Spacer(Modifier.height(10.dp))
                                PolicyEvaluator.DEFAULT_DISTRACTING_APPS.chunked(2).forEach { pair ->
                                    Row(
                                        modifier = Modifier.fillMaxWidth().padding(vertical = 3.dp),
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    ) {
                                        pair.forEach { app ->
                                            val selected = uiState.blockedPackages.contains(app.packageName)
                                            FilterChip(
                                                selected = selected,
                                                onClick = {
                                                    val next = uiState.blockedPackages.toMutableSet()
                                                    if (selected) next.remove(app.packageName) else next.add(app.packageName)
                                                    onUpdate(uiState.copy(blockedPackages = next))
                                                },
                                                label = { Text(app.label, fontSize = 12.sp) },
                                                modifier = Modifier.weight(1f),
                                            )
                                        }
                                        if (pair.size == 1) Spacer(Modifier.weight(1f))
                                    }
                                }
                            }
                        }
                        item {
                            GlassCard {
                                Text(
                                    text = "Transparent Status",
                                    color = p.inkPrimary,
                                    fontWeight = FontWeight.Bold,
                                    fontSize = 14.sp,
                                )
                                Spacer(Modifier.height(4.dp))
                                Text(
                                    text = "App Shield enforcement runs via ForegroundAppAccessibilityService + BlockedActivity when enabled in Settings. Selective in-app IG/YT surface filtering uses the browser extension on web; native app-internal filtering remains experimental.",
                                    color = p.inkSecondary,
                                    fontSize = 12.sp,
                                    lineHeight = 17.sp,
                                )
                            }
                        }
                    }

                    DashboardTab.QUESTS -> {
                        item {
                            val level = (uiState.xpPoints / 100) + 1
                            val levelProgress = (uiState.xpPoints % 100) / 100f
                            GlassCard {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Column {
                                        Text("Level $level · Discipline Builder", color = p.inkPrimary, fontWeight = FontWeight.ExtraBold, fontSize = 16.sp)
                                        Text("${uiState.xpPoints} XP total · ${uiState.streakDays}-day streak", color = p.inkSecondary, fontSize = 12.sp)
                                    }
                                    Surface(shape = CircleShape, color = p.accentAmber.copy(alpha = 0.2f)) {
                                        Icon(
                                            Icons.Rounded.LocalFireDepartment,
                                            contentDescription = null,
                                            tint = p.accentAmber,
                                            modifier = Modifier.padding(10.dp).size(22.dp),
                                        )
                                    }
                                }
                                Spacer(Modifier.height(12.dp))
                                LinearProgressIndicator(
                                    progress = { levelProgress },
                                    modifier = Modifier.fillMaxWidth().height(10.dp).clip(RoundedCornerShape(999.dp)),
                                    color = p.accentPrimary,
                                    trackColor = p.accentPrimary.copy(alpha = 0.16f),
                                )
                            }
                        }
                        item { SectionLabel("TODAY'S QUESTS") }
                        item {
                            QuestItemCard(
                                title = "Start your first focus session",
                                xpLabel = "+50 XP",
                                completed = uiState.questSessionStarted,
                            )
                        }
                        item {
                            QuestItemCard(
                                title = "Review your unified Shields tab",
                                xpLabel = "+25 XP",
                                completed = uiState.questShieldsReviewed,
                            )
                        }
                        item {
                            QuestItemCard(
                                title = "Inspect Safety & Recovery controls",
                                xpLabel = "+25 XP",
                                completed = uiState.questSafetyChecked,
                            )
                        }
                    }

                    DashboardTab.SAFETY -> {
                        item { SectionLabel("PERMISSIONS & OWNER RECOVERY") }
                        item {
                            GlassCard {
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    Icon(
                                        imageVector = if (accessibilityEnabled) Icons.Rounded.VerifiedUser else Icons.Rounded.Info,
                                        contentDescription = null,
                                        tint = if (accessibilityEnabled) p.accentMint else p.accentAmber,
                                    )
                                    Spacer(Modifier.width(10.dp))
                                    Column(Modifier.weight(1f)) {
                                        Text(
                                            text = if (accessibilityEnabled) "Accessibility Observer: Enabled" else "Accessibility Observer: Off",
                                            color = p.inkPrimary,
                                            fontWeight = FontWeight.Bold,
                                            fontSize = 14.sp,
                                        )
                                        Text(
                                            text = "Package transitions only (canRetrieveWindowContent = false). Zero screen text, messages, or screenshots.",
                                            color = p.inkSecondary,
                                            fontSize = 12.sp,
                                        )
                                    }
                                }
                                Spacer(Modifier.height(12.dp))
                                Button(
                                    onClick = {
                                        context.startActivity(
                                            Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)
                                                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                                        )
                                    },
                                    colors = ButtonDefaults.buttonColors(containerColor = p.accentPrimary),
                                    shape = RoundedCornerShape(14.dp),
                                ) {
                                    Text("Open Accessibility Settings")
                                }
                            }
                        }
                        item {
                            GlassCard {
                                Text("Emergency Pause & Reversible Exit", color = p.inkPrimary, fontWeight = FontWeight.Bold, fontSize = 14.sp)
                                Spacer(Modifier.height(4.dp))
                                Text(
                                    text = "FOCUSFORGE never hides Settings, never takes silent Device Admin, and never blocks uninstallation. Pause active sessions anytime below.",
                                    color = p.inkSecondary,
                                    fontSize = 12.sp,
                                    lineHeight = 17.sp,
                                )
                                Spacer(Modifier.height(12.dp))
                                OutlinedButton(
                                    onClick = { onUpdate(uiState.copy(sessionEndEpochMs = 0L)) },
                                    shape = RoundedCornerShape(14.dp),
                                ) {
                                    Icon(Icons.Rounded.PauseCircle, contentDescription = null, tint = p.accentDanger)
                                    Spacer(Modifier.width(8.dp))
                                    Text("Emergency Pause Session", color = p.accentDanger, fontWeight = FontWeight.SemiBold)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun HeaderRow(
    darkTheme: Boolean,
    streakDays: Int,
    onToggleTheme: () -> Unit,
) {
    val p = LocalFocusPalette.current
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Surface(
            shape = RoundedCornerShape(14.dp),
            color = p.accentPrimary,
        ) {
            Text(
                text = "F",
                color = Color.White,
                fontWeight = FontWeight.ExtraBold,
                fontSize = 20.sp,
                modifier = Modifier.padding(horizontal = 13.dp, vertical = 7.dp),
            )
        }
        Spacer(Modifier.width(12.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = "FOCUSFORGE",
                color = p.inkPrimary,
                fontWeight = FontWeight.ExtraBold,
                letterSpacing = 1.8.sp,
                fontSize = 16.sp,
            )
            Text(
                text = "Unified digital discipline",
                color = p.inkSecondary,
                fontSize = 12.sp,
            )
        }
        Surface(
            shape = CircleShape,
            color = p.accentAmber.copy(alpha = 0.16f),
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(Icons.Rounded.LocalFireDepartment, contentDescription = null, tint = p.accentAmber, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(3.dp))
                Text("$streakDays", color = p.accentAmber, fontWeight = FontWeight.Bold, fontSize = 12.sp)
            }
        }
        Spacer(Modifier.width(6.dp))
        IconButton(onClick = onToggleTheme) {
            Icon(
                imageVector = if (darkTheme) Icons.Rounded.LightMode else Icons.Rounded.DarkMode,
                contentDescription = "Toggle theme",
                tint = p.inkPrimary,
            )
        }
    }
}

@Composable
private fun HeroFocusCard(
    uiState: FocusUiState,
    nowMs: Long,
    onToggleSession: () -> Unit,
    onSelectDuration: (Int) -> Unit,
) {
    val active = uiState.sessionEndEpochMs > nowMs
    val remainingSec = if (active) ((uiState.sessionEndEpochMs - nowMs) / 1_000L).coerceAtLeast(0L) else uiState.sessionDurationMin * 60L
    val totalSec = (uiState.sessionDurationMin * 60L).coerceAtLeast(1L)
    val progress = if (active) 1f - (remainingSec.toFloat() / totalSec.toFloat()) else 0.72f
    val minutes = remainingSec / 60L
    val seconds = remainingSec % 60L
    val formatted = "%02d:%02d".format(minutes, seconds)

    Surface(
        shape = RoundedCornerShape(28.dp),
        color = Color.Transparent,
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(
            modifier = Modifier
                .background(
                    Brush.linearGradient(
                        listOf(
                            LocalFocusPalette.current.heroStart,
                            LocalFocusPalette.current.heroMid,
                            LocalFocusPalette.current.heroEnd,
                        )
                    )
                )
                .padding(22.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = if (active) "SESSION ACTIVE" else "READY TO FOCUS",
                        color = Color(0xFFD6D7FF),
                        fontSize = 11.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = 1.6.sp,
                    )
                    Spacer(Modifier.height(8.dp))
                    Text(
                        text = "Less scroll.\nMore life.",
                        color = Color.White,
                        fontSize = 28.sp,
                        fontWeight = FontWeight.ExtraBold,
                        lineHeight = 32.sp,
                    )
                    Spacer(Modifier.height(8.dp))
                    Text(
                        text = if (active) "Timer running locally · pause anytime" else "Pick a timer and start locally",
                        color = Color.White.copy(alpha = 0.78f),
                        fontSize = 12.sp,
                    )
                }
                Spacer(Modifier.width(12.dp))
                FocusProgressRing(
                    progress = progress,
                    centerLabel = formatted,
                    caption = if (active) "remaining" else "target",
                )
            }
            Spacer(Modifier.height(16.dp))
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                listOf(25, 45, 60).forEach { mins ->
                    val selected = uiState.sessionDurationMin == mins
                    FilterChip(
                        selected = selected,
                        onClick = { onSelectDuration(mins) },
                        label = { Text("${mins}m", fontSize = 12.sp) },
                        colors = FilterChipDefaults.filterChipColors(
                            selectedContainerColor = Color.White.copy(alpha = 0.28f),
                            selectedLabelColor = Color.White,
                            labelColor = Color.White.copy(alpha = 0.8f),
                        ),
                    )
                }
                Spacer(Modifier.weight(1f))
                Button(
                    onClick = onToggleSession,
                    colors = ButtonDefaults.buttonColors(
                        containerColor = Color(0xFFA6F0DE),
                        contentColor = Color(0xFF1A203E),
                    ),
                    shape = RoundedCornerShape(14.dp),
                ) {
                    Text(if (active) "Pause" else "Start", fontWeight = FontWeight.Bold)
                }
            }
        }
    }
}

@Composable
private fun QuickMetricsRow(
    activeShields: Int,
    xpPoints: Int,
    accessibilityEnabled: Boolean,
) {
    val p = LocalFocusPalette.current
    Row(horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.fillMaxWidth()) {
        GlassCard(modifier = Modifier.weight(1f), cornerRadius = 18.dp, contentPadding = 14.dp) {
            Text("ACTIVE RULES", color = p.inkSecondary, fontSize = 10.sp, letterSpacing = 1.sp, fontWeight = FontWeight.Bold)
            Spacer(Modifier.height(4.dp))
            Text("$activeShields / 4", color = p.inkPrimary, fontWeight = FontWeight.ExtraBold, fontSize = 20.sp)
        }
        GlassCard(modifier = Modifier.weight(1f), cornerRadius = 18.dp, contentPadding = 14.dp) {
            Text("XP EARNED", color = p.inkSecondary, fontSize = 10.sp, letterSpacing = 1.sp, fontWeight = FontWeight.Bold)
            Spacer(Modifier.height(4.dp))
            Text("$xpPoints", color = p.accentPrimary, fontWeight = FontWeight.ExtraBold, fontSize = 20.sp)
        }
        GlassCard(modifier = Modifier.weight(1f), cornerRadius = 18.dp, contentPadding = 14.dp) {
            Text("OBSERVER", color = p.inkSecondary, fontSize = 10.sp, letterSpacing = 1.sp, fontWeight = FontWeight.Bold)
            Spacer(Modifier.height(4.dp))
            Text(
                text = if (accessibilityEnabled) "ON" else "OFF",
                color = if (accessibilityEnabled) p.accentMint else p.accentAmber,
                fontWeight = FontWeight.ExtraBold,
                fontSize = 20.sp,
            )
        }
    }
}

@Composable
private fun SectionLabel(text: String) {
    val p = LocalFocusPalette.current
    Text(
        text = text,
        color = p.inkSecondary,
        fontSize = 11.sp,
        fontWeight = FontWeight.Bold,
        letterSpacing = 1.6.sp,
    )
}

private fun countActiveShields(state: FocusUiState): Int = listOf(
    state.instagramShield,
    state.youtubeShield,
    state.webShield,
    state.appShield,
).count { it }

private fun isAccessibilityServiceEnabled(context: Context): Boolean {
    val expected = "${context.packageName}/${ForegroundAppAccessibilityService::class.java.name}"
    val enabled = Settings.Secure.getString(
        context.contentResolver,
        Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES,
    ) ?: return false
    return enabled.split(':').any { it.equals(expected, ignoreCase = true) }
}
