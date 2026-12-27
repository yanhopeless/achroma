import SwiftUI

/// Hardware-accelerated SwiftUI Canvas drawing Rust `achroma-charts` `DrawList` primitives.
struct DrawListCanvas: View {
    let drawList: DrawListDTO

    var body: some View {
        Canvas { context, size in
            let sx = size.width / CGFloat(max(drawList.width, 1))
            let sy = size.height / CGFloat(max(drawList.height, 1))
            for op in drawList.ops {
                switch op {
                case let .fillRect(x, y, w, h, color):
                    let rect = CGRect(
                        x: CGFloat(x) * sx,
                        y: CGFloat(y) * sy,
                        width: CGFloat(w) * sx,
                        height: CGFloat(h) * sy
                    )
                    context.fill(Path(rect), with: .color(color.swiftUIColor))
                case let .strokePolyline(points, closed, width, color):
                    guard points.count >= 2 else { continue }
                    var path = Path()
                    path.move(to: CGPoint(x: CGFloat(points[0][0]) * sx, y: CGFloat(points[0][1]) * sy))
                    for pt in points.dropFirst() where pt.count >= 2 {
                        path.addLine(to: CGPoint(x: CGFloat(pt[0]) * sx, y: CGFloat(pt[1]) * sy))
                    }
                    if closed { path.closeSubpath() }
                    context.stroke(
                        path,
                        with: .color(color.swiftUIColor),
                        style: StrokeStyle(lineWidth: CGFloat(width), lineCap: .round, lineJoin: .round)
                    )
                case let .fillCircle(cx, cy, radius, color):
                    let r = CGFloat(radius)
                    let rect = CGRect(
                        x: CGFloat(cx) * sx - r,
                        y: CGFloat(cy) * sy - r,
                        width: r * 2,
                        height: r * 2
                    )
                    context.fill(Path(ellipseIn: rect), with: .color(color.swiftUIColor))
                }
            }
        }
        .clipShape(RoundedRectangle(cornerRadius: 8))
    }
}
