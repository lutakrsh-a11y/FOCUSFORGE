package app.focusforge.android.policy

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PolicyEvaluatorTest {
    @Test
    fun protectedSystemPackagesAreNeverBlocked() {
        val allProtected = setOf(
            "com.android.settings",
            "com.android.systemui",
            "com.android.packageinstaller",
            "com.google.android.packageinstaller",
            "com.android.phone",
            "com.android.dialer",
            "app.focusforge.android",
        )
        allProtected.forEach { pkg ->
            assertTrue("Expected protected: $pkg", PolicyEvaluator.isProtectedSystemPackage(pkg))
            assertFalse(
                "Must never block $pkg",
                PolicyEvaluator.shouldBlockApp(
                    packageName = pkg,
                    appShieldEnabled = true,
                    sessionActive = true,
                    blockedPackages = allProtected,
                ),
            )
        }
    }

    @Test
    fun selectedDistractingAppBlocksOnlyDuringActiveSession() {
        val blocked = setOf("com.zhiliaoapp.musically")
        assertTrue(
            PolicyEvaluator.shouldBlockApp(
                packageName = "com.zhiliaoapp.musically",
                appShieldEnabled = true,
                sessionActive = true,
                blockedPackages = blocked,
            ),
        )
        assertFalse(
            PolicyEvaluator.shouldBlockApp(
                packageName = "com.zhiliaoapp.musically",
                appShieldEnabled = true,
                sessionActive = false,
                blockedPackages = blocked,
            ),
        )
        assertFalse(
            PolicyEvaluator.shouldBlockApp(
                packageName = "com.zhiliaoapp.musically",
                appShieldEnabled = false,
                sessionActive = true,
                blockedPackages = blocked,
            ),
        )
    }

    @Test
    fun matchingIsCaseInsensitiveAndIgnoresUnlistedApps() {
        assertTrue(
            PolicyEvaluator.shouldBlockApp(
                packageName = "COM.INSTAGRAM.ANDROID",
                appShieldEnabled = true,
                sessionActive = true,
                blockedPackages = setOf("com.instagram.android"),
            ),
        )
        assertFalse(
            PolicyEvaluator.shouldBlockApp(
                packageName = "com.whatsapp",
                appShieldEnabled = true,
                sessionActive = true,
                blockedPackages = setOf("com.instagram.android"),
            ),
        )
    }
}
