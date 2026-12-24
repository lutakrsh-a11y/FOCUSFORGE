package app.focusforge.android

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.focusforge.android.data.FocusStateStore
import app.focusforge.android.ui.theme.FocusForgeTheme
import app.focusforge.android.ui.theme.LocalFocusPalette
import kotlinx.coroutines.delay

/**
 * Transparent, owner-reversible focus overlay shown when a user-selected distracting app
 * is opened during an active focus session. Always provides a Home button and Emergency Pause.
 */
class BlockedActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val blockedPkg = intent.getStringExtra(EXTRA_PACKAGE_NAME).orEmpty()
        val store = FocusStateStore(applicationContext)

        setContent {
            val state = remember { store.load() }
            var nowMs by remember { mutableLongStateOf(System.currentTimeMillis()) }

            LaunchedEffect(state.sessionEndEpochMs) {
                while (state.sessionEndEpochMs > System.currentTimeMillis()) {
                    nowMs = System.currentTimeMillis()
                    delay(1_000L)
                }
                finish()
            }

            FocusForgeTheme(darkTheme = state.darkTheme) {
                val p = LocalFocusPalette.current
                val remainingSec = ((state.sessionEndEpochMs - nowMs) / 1_000L).coerceAtLeast(0L)
                val formatted = "%02d:%02d".format(remainingSec / 60L, remainingSec % 60L)

                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .background(Brush.linearGradient(listOf(p.heroStart, p.heroMid, p.heroEnd)))
                        .padding(28.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Surface(
                        shape = RoundedCornerShape(28.dp),
                        color = Color.White.copy(alpha = 0.14f),
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Column(
                            modifier = Modifier.padding(28.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            Text("✦", color = Color.White, fontSize = 36.sp)
                            Spacer(Modifier.height(10.dp))
                            Text(
                                text = "FOCUSFORGE",
                                color = Color.White,
                                fontWeight = FontWeight.ExtraBold,
                                letterSpacing = 2.sp,
                                fontSize = 20.sp,
                            )
                            Spacer(Modifier.height(12.dp))
                            Text(
                                text = "This app is paused during your focus session.",
                                color = Color.White,
                                fontSize = 16.sp,
                                fontWeight = FontWeight.SemiBold,
                                textAlign = TextAlign.Center,
                            )
                            if (blockedPkg.isNotBlank()) {
                                Spacer(Modifier.height(6.dp))
                                Text(
                                    text = blockedPkg,
                                    color = Color.White.copy(alpha = 0.7f),
                                    fontSize = 12.sp,
                                )
                            }
                            Spacer(Modifier.height(18.dp))
                            Text(
                                text = formatted,
                                color = Color(0xFFA6F0DE),
                                fontSize = 42.sp,
                                fontWeight = FontWeight.ExtraBold,
                            )
                            Text(
                                text = "remaining in session",
                                color = Color.White.copy(alpha = 0.75f),
                                fontSize = 12.sp,
                            )
                            Spacer(Modifier.height(24.dp))
                            Button(
                                onClick = {
                                    val home = Intent(Intent.ACTION_MAIN).apply {
                                        addCategory(Intent.CATEGORY_HOME)
                                        flags = Intent.FLAG_ACTIVITY_NEW_TASK
                                    }
                                    startActivity(home)
                                    finish()
                                },
                                colors = ButtonDefaults.buttonColors(
                                    containerColor = Color(0xFFA6F0DE),
                                    contentColor = Color(0xFF1A203E),
                                ),
                                shape = RoundedCornerShape(14.dp),
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text("Back to Home", fontWeight = FontWeight.Bold)
                            }
                            Spacer(Modifier.height(10.dp))
                            TextButton(
                                onClick = {
                                    store.pauseSessionNow()
                                    finish()
                                },
                            ) {
                                Text(
                                    text = "Emergency Pause Session",
                                    color = Color.White.copy(alpha = 0.85f),
                                    fontSize = 12.sp,
                                )
                            }
                        }
                    }
                }
            }
        }
    }

    companion object {
        const val EXTRA_PACKAGE_NAME = "extra_package_name"
    }
}
