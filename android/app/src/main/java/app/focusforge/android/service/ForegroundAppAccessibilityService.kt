package app.focusforge.android.service

import android.accessibilityservice.AccessibilityService
import android.view.accessibility.AccessibilityEvent
import android.util.Log

/**
 * Opt-in starter observer. It records only the foreground package identifier.
 * It deliberately does not inspect AccessibilityNodeInfo, text, screenshots, or keystrokes.
 * Connect to the local rule engine only after onboarding and permission disclosure are built.
 */
class ForegroundAppAccessibilityService : AccessibilityService() {
    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        val packageName = event?.packageName?.toString() ?: return
        if (event.eventType == AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED) {
            Log.d(TAG, "Foreground package changed: $packageName")
        }
    }

    override fun onInterrupt() = Unit

    companion object {
        private const val TAG = "FocusForgeObserver"
    }
}
