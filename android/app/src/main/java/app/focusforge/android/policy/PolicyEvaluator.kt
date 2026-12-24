package app.focusforge.android.policy

/**
 * Pure Kotlin mirror of engine/focus-rules core safety & schedule checks.
 * Ready to be unit-tested or swapped with a JNI bridge to the Rust library.
 */
object PolicyEvaluator {
    private val PROTECTED_PACKAGES = setOf(
        "com.android.settings",
        "com.android.systemui",
        "com.android.packageinstaller",
        "com.google.android.packageinstaller",
        "com.android.phone",
        "com.android.dialer",
        "com.google.android.dialer",
        "com.android.emergency",
        "app.focusforge.android",
    )

    val DEFAULT_DISTRACTING_APPS = listOf(
        DistractingApp("com.instagram.android", "Instagram"),
        DistractingApp("com.google.android.youtube", "YouTube"),
        DistractingApp("com.zhiliaoapp.musically", "TikTok"),
        DistractingApp("com.facebook.katana", "Facebook"),
        DistractingApp("com.snapchat.android", "Snapchat"),
        DistractingApp("com.twitter.android", "X / Twitter"),
    )

    data class DistractingApp(val packageName: String, val label: String)

    fun isProtectedSystemPackage(packageName: String): Boolean =
        PROTECTED_PACKAGES.contains(packageName.trim().lowercase())

    fun shouldBlockApp(
        packageName: String,
        appShieldEnabled: Boolean,
        sessionActive: Boolean,
        blockedPackages: Set<String>,
    ): Boolean {
        if (!appShieldEnabled || !sessionActive) return false
        val normalized = packageName.trim().lowercase()
        if (normalized.isEmpty() || isProtectedSystemPackage(normalized)) return false
        return blockedPackages.any { it.trim().lowercase() == normalized }
    }
}
