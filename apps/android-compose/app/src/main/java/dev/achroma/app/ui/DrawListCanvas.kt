package dev.achroma.app.ui

import android.graphics.Bitmap
import android.graphics.Paint
import android.graphics.Typeface
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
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
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.unit.dp
import org.json.JSONObject
import java.nio.ByteBuffer
import kotlin.math.min

private sealed interface ParsedOp {
    data class FillRect(val x: Float, val y: Float, val w: Float, val h: Float, val color: Color) : ParsedOp
    data class FillPolygon(val pts: List<Pair<Float, Float>>, val color: Color) : ParsedOp
    data class Polyline(val pts: List<Pair<Float, Float>>, val closed: Boolean, val width: Float, val color: Color) : ParsedOp
    data class Circle(val cx: Float, val cy: Float, val radius: Float, val color: Color) : ParsedOp
    data class DrawText(
        val x: Float,
        val y: Float,
        val text: String,
        val size: Float,
        val color: Color,
        val align: String
    ) : ParsedOp
}

private data class ParsedDrawList(val width: Float, val height: Float, val ops: List<ParsedOp>)

private fun parseDrawList(json: String): ParsedDrawList {
    val root = runCatching { JSONObject(json) }.getOrNull() ?: return ParsedDrawList(1f, 1f, emptyList())
    val srcW = root.optDouble("width", 1.0).toFloat().coerceAtLeast(1f)
    val srcH = root.optDouble("height", 1.0).toFloat().coerceAtLeast(1f)
    val arr = root.optJSONArray("ops") ?: return ParsedDrawList(srcW, srcH, emptyList())
    val out = ArrayList<ParsedOp>(arr.length())
    for (i in 0 until arr.length()) {
        val op = arr.optJSONObject(i) ?: continue
        op.optJSONObject("FillRect")?.let { r ->
            out.add(
                ParsedOp.FillRect(
                    r.getDouble("x").toFloat(),
                    r.getDouble("y").toFloat(),
                    r.getDouble("w").toFloat(),
                    r.getDouble("h").toFloat(),
                    readColor(r.getJSONObject("color"))
                )
            )
        }
        op.optJSONObject("FillPolygon")?.let { p ->
            val ptsArr = p.getJSONArray("points")
            if (ptsArr.length() >= 3) {
                val pts = ArrayList<Pair<Float, Float>>(ptsArr.length())
                for (j in 0 until ptsArr.length()) {
                    val pt = ptsArr.getJSONArray(j)
                    pts.add(pt.getDouble(0).toFloat() to pt.getDouble(1).toFloat())
                }
                out.add(ParsedOp.FillPolygon(pts, readColor(p.getJSONObject("color"))))
            }
        }
        op.optJSONObject("StrokePolyline")?.let { p ->
            val ptsArr = p.getJSONArray("points")
            if (ptsArr.length() >= 2) {
                val pts = ArrayList<Pair<Float, Float>>(ptsArr.length())
                for (j in 0 until ptsArr.length()) {
                    val pt = ptsArr.getJSONArray(j)
                    pts.add(pt.getDouble(0).toFloat() to pt.getDouble(1).toFloat())
                }
                out.add(
                    ParsedOp.Polyline(
                        pts,
                        p.optBoolean("closed"),
                        p.getDouble("width").toFloat(),
                        readColor(p.getJSONObject("color"))
                    )
                )
            }
        }
        op.optJSONObject("FillCircle")?.let { c ->
            out.add(
                ParsedOp.Circle(
                    c.getDouble("cx").toFloat(),
                    c.getDouble("cy").toFloat(),
                    c.getDouble("radius").toFloat(),
                    readColor(c.getJSONObject("color"))
                )
            )
        }
        op.optJSONObject("DrawText")?.let { t ->
            out.add(
                ParsedOp.DrawText(
                    t.getDouble("x").toFloat(),
                    t.getDouble("y").toFloat(),
                    t.optString("text", ""),
                    t.optDouble("size", 10.0).toFloat(),
                    readColor(t.getJSONObject("color")),
                    t.optString("align", "left")
                )
            )
        }
    }
    return ParsedDrawList(srcW, srcH, out)
}

@Composable
fun DrawListCanvas(drawListJson: String, modifier: Modifier = Modifier) {
    val parsed = remember(drawListJson) { parseDrawList(drawListJson) }
    val textPaint = remember {
        Paint(Paint.ANTI_ALIAS_FLAG).apply {
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.NORMAL)
        }
    }
    Canvas(modifier = modifier.clip(RoundedCornerShape(12.dp))) {
        val sx = size.width / parsed.width
        val sy = size.height / parsed.height
        val scaleMin = min(sx, sy)

        for (op in parsed.ops) {
            when (op) {
                is ParsedOp.FillRect -> drawRect(
                    color = op.color,
                    topLeft = Offset(op.x * sx, op.y * sy),
                    size = Size(op.w * sx, op.h * sy)
                )
                is ParsedOp.FillPolygon -> {
                    val path = Path()
                    path.moveTo(op.pts[0].first * sx, op.pts[0].second * sy)
                    for (j in 1 until op.pts.size) {
                        path.lineTo(op.pts[j].first * sx, op.pts[j].second * sy)
                    }
                    path.close()
                    drawPath(path = path, color = op.color)
                }
                is ParsedOp.Polyline -> {
                    val path = Path()
                    path.moveTo(op.pts[0].first * sx, op.pts[0].second * sy)
                    for (j in 1 until op.pts.size) {
                        path.lineTo(op.pts[j].first * sx, op.pts[j].second * sy)
                    }
                    if (op.closed) path.close()
                    drawPath(
                        path = path,
                        color = op.color,
                        style = Stroke(width = (op.width * scaleMin).coerceAtLeast(1f), cap = StrokeCap.Round, join = StrokeJoin.Round)
                    )
                }
                is ParsedOp.Circle -> drawCircle(
                    color = op.color,
                    radius = (op.radius * scaleMin).coerceAtLeast(1.5f),
                    center = Offset(op.cx * sx, op.cy * sy)
                )
                is ParsedOp.DrawText -> {
                    textPaint.color = op.color.toArgb()
                    textPaint.textSize = (op.size * scaleMin).coerceIn(11f, 36f)
                    textPaint.textAlign = when (op.align) {
                        "center" -> Paint.Align.CENTER
                        "right" -> Paint.Align.RIGHT
                        else -> Paint.Align.LEFT
                    }
                    drawContext.canvas.nativeCanvas.drawText(op.text, op.x * sx, op.y * sy, textPaint)
                }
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
