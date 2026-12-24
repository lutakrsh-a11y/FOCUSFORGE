package app.focusforge.android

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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent { FocusForgeScreen() }
    }
}

@Composable
private fun FocusForgeScreen() {
    var focusEnabled by remember { mutableStateOf(false) }
    var instagramEnabled by remember { mutableStateOf(true) }
    var shortsEnabled by remember { mutableStateOf(true) }
    val ink = Color(0xFF202542)
    val surface = Color(0xFFFFFFFF)

    MaterialTheme(colorScheme = lightColorScheme(primary = Color(0xFF6559E8))) {
        Column(
            modifier = Modifier.fillMaxSize()
                .background(Brush.verticalGradient(listOf(Color(0xFFF0F2FF), Color(0xFFF6FBFA))))
                .padding(22.dp),
            verticalArrangement = Arrangement.spacedBy(18.dp)
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Surface(shape = RoundedCornerShape(14.dp), color = Color(0xFF625CE8)) {
                    Text("F", color = Color.White, fontWeight = FontWeight.ExtraBold, fontSize = 22.sp, modifier = Modifier.padding(horizontal = 14.dp, vertical = 8.dp))
                }
                Spacer(Modifier.width(12.dp))
                Column {
                    Text("FOCUSFORGE", color = ink, fontWeight = FontWeight.ExtraBold, letterSpacing = 2.sp)
                    Text("Make attention yours", color = Color(0xFF8A90A5), fontSize = 12.sp)
                }
            }
            Surface(shape = RoundedCornerShape(28.dp), color = Color.Transparent, modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.background(Brush.linearGradient(listOf(Color(0xFF252B59), Color(0xFF5A4DBE), Color(0xFF279C9A)))).padding(24.dp)) {
                    Text("FOCUS MODE", color = Color(0xFFD6D7FF), fontSize = 10.sp, letterSpacing = 2.sp)
                    Spacer(Modifier.height(10.dp))
                    Text("Less scroll.\nMore life.", color = Color.White, fontSize = 32.sp, fontWeight = FontWeight.ExtraBold, lineHeight = 36.sp)
                    Spacer(Modifier.height(18.dp))
                    Button(onClick = { focusEnabled = !focusEnabled }, colors = ButtonDefaults.buttonColors(containerColor = Color(0xFFA6F0DE), contentColor = ink)) {
                        Text(if (focusEnabled) "End demo session" else "Start focus session")
                    }
                    Text(if (focusEnabled) "Demo mode is on; native enforcement is not connected yet." else "45-minute starter session", color = Color(0xFFDDE2FF), fontSize = 11.sp)
                }
            }
            Text("YOUR BOUNDARIES", color = Color(0xFF9BA1B4), fontSize = 10.sp, letterSpacing = 2.sp)
            RuleRow("Instagram web distractions", "Keep messaging and Stories as a design target", instagramEnabled) { instagramEnabled = it }
            RuleRow("YouTube Shorts", "Keep standard videos available", shortsEnabled) { shortsEnabled = it }
            Surface(color = surface.copy(alpha = .78f), shape = RoundedCornerShape(18.dp)) {
                Column(Modifier.padding(16.dp)) {
                    Text("Privacy first", color = ink, fontWeight = FontWeight.Bold)
                    Spacer(Modifier.height(4.dp))
                    Text("Local settings only. App-focus observation is optional and must be enabled by you in Android Settings.", color = Color(0xFF858BA0), fontSize = 12.sp)
                }
            }
            Spacer(Modifier.weight(1f))
            Text("Starter build · Enforcement adapters are still in development", color = Color(0xFF9BA1B4), fontSize = 10.sp)
        }
    }
}

@Composable
private fun RuleRow(title: String, subtitle: String, checked: Boolean, onChecked: (Boolean) -> Unit) {
    Surface(color = Color.White.copy(alpha = .82f), shape = RoundedCornerShape(18.dp), modifier = Modifier.fillMaxWidth()) {
        Row(Modifier.padding(horizontal = 16.dp, vertical = 14.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(title, color = Color(0xFF202542), fontWeight = FontWeight.SemiBold, fontSize = 14.sp)
                Text(subtitle, color = Color(0xFF9298AA), fontSize = 11.sp)
            }
            Switch(checked = checked, onCheckedChange = onChecked)
        }
    }
}
