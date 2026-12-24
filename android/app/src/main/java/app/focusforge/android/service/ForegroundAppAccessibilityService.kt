package app.focusforge.android.service

import android.accessibilityservice.AccessibilityService
import android.content.Intent
import android.util.Log
import android.view.accessibility.AccessibilityEvent
import app.focusforge.android.BlockedActivity
import app.focusforge.android.data.FocusStateStore
import app.focusforge.android.policy.PolicyEvaluator

/**
 * Opt-in event-driven AccessibilityService.
 * Strictly inspects only foreground package transitions (canRetrieveWindowContent="false"):
 * no window text, no messages, no screenshots, no keystrokes.
 * Never blocks system Settings, installers, dialer, emergency apps, or FOCUSFORGE itself.
 */
class ForegroundAppAccessibilityService : AccessibilityService() {
    private var lastBlockedPkg: String? = null
    private var lastBlockedAtMs: Long = 0L

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        if (event?.eventType != AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED) return
        val packageName = event.packageName?.toString() ?: return

        val store = FocusStateStore(applicationContext)
        val state = store.load()

        val shouldBlock = PolicyEvaluator.shouldBlockApp(
            packageName = packageName,
            appShieldEnabled = state.appShield,
            sessionActive = state.isSessionActive,
            blockedPackages = state.blockedPackages,
        )

        if (!shouldBlock) return

        // Avoid rapid re-launch loop for the same event burst.
        val now = System.currentTimeMillis()
        if (packageName == lastBlockedPkg && now - lastBlockedAtMs < 1_500L) return
        lastBlockedPkg = packageName
        lastBlockedAtMs = now

        store.recordBlockedAttempt()
        Log.d(TAG, "Focus session paused access to: $packageName")

        val intent = Intent(this, BlockedActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            putExtra(BlockedActivity.EXTRA_PACKAGE_NAME, packageName)
        }
        startActivity(intent)
    }

    override fun onInterrupt() = Unit

    companion object {
        private const val TAG = "FocusForgeObserver"
    }
}
