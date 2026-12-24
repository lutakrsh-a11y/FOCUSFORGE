package app.focusforge.android.data

import android.content.Context
import android.content.SharedPreferences

/**
 * Local-first configuration stored solely in app-private SharedPreferences.
 * Contains no account tokens, network state, message data, or browsing history.
 */
data class FocusUiState(
    val darkTheme: Boolean = false,
    val instagramShield: Boolean = true,
    val youtubeShield: Boolean = true,
    val webShield: Boolean = true,
    val appShield: Boolean = false,
    val blockedPackages: Set<String> = setOf("com.zhiliaoapp.musically"),
    val cooldownMinutes: Int = 5,
    val sessionEndEpochMs: Long = 0L,
    val sessionDurationMin: Int = 45,
    val streakDays: Int = 1,
    val xpPoints: Int = 40,
    val totalFocusMinutesToday: Int = 0,
    val blockedAttemptsToday: Int = 0,
    val questSessionStarted: Boolean = false,
    val questShieldsReviewed: Boolean = false,
    val questSafetyChecked: Boolean = false,
) {
    val isSessionActive: Boolean
        get() = sessionEndEpochMs > System.currentTimeMillis()
}

class FocusStateStore(context: Context) {
    private val prefs: SharedPreferences =
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    fun load(): FocusUiState = FocusUiState(
        darkTheme = prefs.getBoolean(KEY_DARK_THEME, false),
        instagramShield = prefs.getBoolean(KEY_IG_SHIELD, true),
        youtubeShield = prefs.getBoolean(KEY_YT_SHIELD, true),
        webShield = prefs.getBoolean(KEY_WEB_SHIELD, true),
        appShield = prefs.getBoolean(KEY_APP_SHIELD, false),
        blockedPackages = prefs.getStringSet(KEY_BLOCKED_PACKAGES, setOf("com.zhiliaoapp.musically"))
            ?.toSet() ?: setOf("com.zhiliaoapp.musically"),
        cooldownMinutes = prefs.getInt(KEY_COOLDOWN_MIN, 5),
        sessionEndEpochMs = prefs.getLong(KEY_SESSION_END_MS, 0L),
        sessionDurationMin = prefs.getInt(KEY_SESSION_DUR_MIN, 45),
        streakDays = prefs.getInt(KEY_STREAK_DAYS, 1),
        xpPoints = prefs.getInt(KEY_XP_POINTS, 40),
        totalFocusMinutesToday = prefs.getInt(KEY_FOCUS_MIN_TODAY, 0),
        blockedAttemptsToday = prefs.getInt(KEY_BLOCKED_ATTEMPTS, 0),
        questSessionStarted = prefs.getBoolean(KEY_QUEST_SESSION, false),
        questShieldsReviewed = prefs.getBoolean(KEY_QUEST_SHIELDS, false),
        questSafetyChecked = prefs.getBoolean(KEY_QUEST_SAFETY, false),
    )

    fun save(state: FocusUiState) {
        prefs.edit()
            .putBoolean(KEY_DARK_THEME, state.darkTheme)
            .putBoolean(KEY_IG_SHIELD, state.instagramShield)
            .putBoolean(KEY_YT_SHIELD, state.youtubeShield)
            .putBoolean(KEY_WEB_SHIELD, state.webShield)
            .putBoolean(KEY_APP_SHIELD, state.appShield)
            .putStringSet(KEY_BLOCKED_PACKAGES, state.blockedPackages)
            .putInt(KEY_COOLDOWN_MIN, state.cooldownMinutes)
            .putLong(KEY_SESSION_END_MS, state.sessionEndEpochMs)
            .putInt(KEY_SESSION_DUR_MIN, state.sessionDurationMin)
            .putInt(KEY_STREAK_DAYS, state.streakDays)
            .putInt(KEY_XP_POINTS, state.xpPoints)
            .putInt(KEY_FOCUS_MIN_TODAY, state.totalFocusMinutesToday)
            .putInt(KEY_BLOCKED_ATTEMPTS, state.blockedAttemptsToday)
            .putBoolean(KEY_QUEST_SESSION, state.questSessionStarted)
            .putBoolean(KEY_QUEST_SHIELDS, state.questShieldsReviewed)
            .putBoolean(KEY_QUEST_SAFETY, state.questSafetyChecked)
            .apply()
    }

    fun recordBlockedAttempt() {
        val current = prefs.getInt(KEY_BLOCKED_ATTEMPTS, 0)
        prefs.edit().putInt(KEY_BLOCKED_ATTEMPTS, current + 1).apply()
    }

    fun pauseSessionNow() {
        prefs.edit().putLong(KEY_SESSION_END_MS, 0L).apply()
    }

    companion object {
        private const val PREFS_NAME = "focusforge_local_state"
        private const val KEY_DARK_THEME = "dark_theme"
        private const val KEY_IG_SHIELD = "instagram_shield"
        private const val KEY_YT_SHIELD = "youtube_shield"
        private const val KEY_WEB_SHIELD = "web_shield"
        private const val KEY_APP_SHIELD = "app_shield"
        private const val KEY_BLOCKED_PACKAGES = "blocked_packages"
        private const val KEY_COOLDOWN_MIN = "cooldown_min"
        private const val KEY_SESSION_END_MS = "session_end_ms"
        private const val KEY_SESSION_DUR_MIN = "session_dur_min"
        private const val KEY_STREAK_DAYS = "streak_days"
        private const val KEY_XP_POINTS = "xp_points"
        private const val KEY_FOCUS_MIN_TODAY = "focus_min_today"
        private const val KEY_BLOCKED_ATTEMPTS = "blocked_attempts_today"
        private const val KEY_QUEST_SESSION = "quest_session"
        private const val KEY_QUEST_SHIELDS = "quest_shields"
        private const val KEY_QUEST_SAFETY = "quest_safety"
    }
}
