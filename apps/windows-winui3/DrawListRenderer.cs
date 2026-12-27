using System.Runtime.InteropServices.WindowsRuntime;
using System.Text.Json;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Imaging;
using Microsoft.UI.Xaml.Shapes;
using Windows.Foundation;
using Windows.UI;

namespace AchromaWinUI;

internal static class DrawListRenderer
{
    public static Canvas BuildChartCanvas(string drawListJson, double width, double height)
    {
        var canvas = new Canvas { Width = width, Height = height };
        using var doc = JsonDocument.Parse(drawListJson);
        if (!doc.RootElement.TryGetProperty("ops", out var ops)) return canvas;

        var srcW = doc.RootElement.TryGetProperty("width", out var wProp) ? wProp.GetDouble() : width;
        var srcH = doc.RootElement.TryGetProperty("height", out var hProp) ? hProp.GetDouble() : height;
        var sx = width / Math.Max(srcW, 1.0);
        var sy = height / Math.Max(srcH, 1.0);
        var scaleMin = Math.Min(sx, sy);

        foreach (var op in ops.EnumerateArray())
        {
            if (op.TryGetProperty("FillRect", out var rect))
            {
                var r = new Rectangle
                {
                    Width = Math.Max(rect.GetProperty("w").GetDouble() * sx, 0.5),
                    Height = Math.Max(rect.GetProperty("h").GetDouble() * sy, 0.5),
                    Fill = new SolidColorBrush(ReadColor(rect.GetProperty("color")))
                };
                Canvas.SetLeft(r, rect.GetProperty("x").GetDouble() * sx);
                Canvas.SetTop(r, rect.GetProperty("y").GetDouble() * sy);
                canvas.Children.Add(r);
            }
            else if (op.TryGetProperty("FillPolygon", out var fillPoly))
            {
                var pts = new PointCollection();
                foreach (var pt in fillPoly.GetProperty("points").EnumerateArray())
                {
                    pts.Add(new Point(pt[0].GetDouble() * sx, pt[1].GetDouble() * sy));
                }
                if (pts.Count >= 3)
                {
                    var poly = new Polygon
                    {
                        Points = pts,
                        Fill = new SolidColorBrush(ReadColor(fillPoly.GetProperty("color")))
                    };
                    canvas.Children.Add(poly);
                }
            }
            else if (op.TryGetProperty("StrokePolyline", out var poly))
            {
                var pts = new PointCollection();
                foreach (var pt in poly.GetProperty("points").EnumerateArray())
                {
                    pts.Add(new Point(pt[0].GetDouble() * sx, pt[1].GetDouble() * sy));
                }
                if (poly.GetProperty("closed").GetBoolean() && pts.Count > 1)
                {
                    pts.Add(pts[0]);
                }
                var line = new Polyline
                {
                    Points = pts,
                    Stroke = new SolidColorBrush(ReadColor(poly.GetProperty("color"))),
                    StrokeThickness = poly.GetProperty("width").GetDouble(),
                    StrokeLineJoin = PenLineJoin.Round
                };
                canvas.Children.Add(line);
            }
            else if (op.TryGetProperty("FillCircle", out var circle))
            {
                var rad = circle.GetProperty("radius").GetDouble();
                var el = new Ellipse
                {
                    Width = rad * 2,
                    Height = rad * 2,
                    Fill = new SolidColorBrush(ReadColor(circle.GetProperty("color")))
                };
                Canvas.SetLeft(el, circle.GetProperty("cx").GetDouble() * sx - rad);
                Canvas.SetTop(el, circle.GetProperty("cy").GetDouble() * sy - rad);
                canvas.Children.Add(el);
            }
            else if (op.TryGetProperty("DrawText", out var txt))
            {
                var fontSize = Math.Max(8.0, txt.GetProperty("size").GetDouble() * scaleMin);
                var tb = new TextBlock
                {
                    Text = txt.GetProperty("text").GetString() ?? "",
                    FontSize = fontSize,
                    FontWeight = FontWeights.Medium,
                    Foreground = new SolidColorBrush(ReadColor(txt.GetProperty("color"))),
                    IsHitTestVisible = false
                };
                tb.Measure(new Size(double.PositiveInfinity, double.PositiveInfinity));
                var align = txt.GetProperty("align").GetString() ?? "left";
                var x = txt.GetProperty("x").GetDouble() * sx;
                var y = txt.GetProperty("y").GetDouble() * sy;
                var left = align switch
                {
                    "center" => x - tb.DesiredSize.Width * 0.5,
                    "right" => x - tb.DesiredSize.Width,
                    _ => x
                };
                Canvas.SetLeft(tb, left);
                Canvas.SetTop(tb, y - tb.DesiredSize.Height * 0.85);
                canvas.Children.Add(tb);
            }
        }
        return canvas;
    }

    public static WriteableBitmap? RgbaToBitmap(byte[] rgba, int width, int height)
    {
        if (rgba.Length < width * height * 4) return null;
        var bgra = new byte[width * height * 4];
        for (var i = 0; i < bgra.Length; i += 4)
        {
            bgra[i] = rgba[i + 2];     // B
            bgra[i + 1] = rgba[i + 1]; // G
            bgra[i + 2] = rgba[i];     // R
            bgra[i + 3] = rgba[i + 3]; // A
        }
        var bmp = new WriteableBitmap(width, height);
        using var stream = bmp.PixelBuffer.AsStream();
        stream.Write(bgra, 0, bgra.Length);
        bmp.Invalidate();
        return bmp;
    }

    private static Color ReadColor(JsonElement c) => Color.FromArgb(
        c.GetProperty("a").GetByte(),
        c.GetProperty("r").GetByte(),
        c.GetProperty("g").GetByte(),
        c.GetProperty("b").GetByte());
}
