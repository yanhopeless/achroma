package dev.achroma.app.ui

import android.graphics.Bitmap
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.dp
import org.json.JSONObject
import java.nio.ByteBuffer

@Composable
fun DrawListCanvas(drawListJson: String, modifier: Modifier = Modifier) {
    Canvas(modifier = modifier.clip(RoundedCornerShape(12.dp))) {
        val root = runCatching { JSONObject(drawListJson) }.getOrNull() ?: return@Canvas
        val ops = root.optJSONArray("ops") ?: return@Canvas
        val srcW = root.optDouble("width", size.width.toDouble()).toFloat().coerceAtLeast(1f)
        val srcH = root.optDouble("height", size.height.toDouble()).toFloat().coerceAtLeast(1f)
        val sx = size.width / srcW
        val sy = size.height / srcH

        for (i in 0 until ops.length()) {
            val op = ops.optJSONObject(i) ?: continue
            op.optJSONObject("FillRect")?.let { r ->
                drawRect(
                    color = readColor(r.getJSONObject("color")),
                    topLeft = Offset(r.getDouble("x").toFloat() * sx, r.getDouble("y").toFloat() * sy),
                    size = Size(r.getDouble("w").toFloat() * sx, r.getDouble("h").toFloat() * sy)
                )
            }
            op.optJSONObject("StrokePolyline")?.let { p ->
                val pts = p.getJSONArray("points")
                if (pts.length() >= 2) {
                    val path = Path()
                    val p0 = pts.getJSONArray(0)
                    path.moveTo(p0.getDouble(0).toFloat() * sx, p0.getDouble(1).toFloat() * sy)
                    for (j in 1 until pts.length()) {
                        val pt = pts.getJSONArray(j)
                        path.lineTo(pt.getDouble(0).toFloat() * sx, pt.getDouble(1).toFloat() * sy)
                    }
                    if (p.optBoolean("closed")) path.close()
                    drawPath(
                        path = path,
                        color = readColor(p.getJSONObject("color")),
                        style = Stroke(
                            width = p.getDouble("width").toFloat(),
                            cap = StrokeCap.Round,
                            join = StrokeJoin.Round
                        )
                    )
                }
            }
            op.optJSONObject("FillCircle")?.let { c ->
                drawCircle(
                    color = readColor(c.getJSONObject("color")),
                    radius = c.getDouble("radius").toFloat(),
                    center = Offset(c.getDouble("cx").toFloat() * sx, c.getDouble("cy").toFloat() * sy)
                )
            }
        }
    }
}

private fun readColor(c: JSONObject): Color = Color(
    red = c.optInt("r", 255),
    green = c.optInt("g", 255),
    blue = c.optInt("b", 255),
    alpha = c.optInt("a", 255)
)

fun rgbaToImageBitmap(rgba: ByteArray, width: Int, height: Int): ImageBitmap? {
    if (rgba.size < width * height * 4) return null
    val bmp = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
    bmp.copyPixelsFromBuffer(ByteBuffer.wrap(rgba))
    return bmp.asImageBitmap()
}
