import AppKit
import CAchromaFFI
import CoreGraphics
import Foundation
import SwiftUI

struct Rgba8DTO: Decodable {
    let r: UInt8
    let g: UInt8
    let b: UInt8
    let a: UInt8

    var swiftUIColor: Color {
        Color(
            .sRGB,
            red: Double(r) / 255.0,
            green: Double(g) / 255.0,
            blue: Double(b) / 255.0,
            opacity: Double(a) / 255.0
        )
    }
}

enum DrawOpDTO: Decodable {
    case fillRect(x: Float, y: Float, w: Float, h: Float, color: Rgba8DTO)
    case strokePolyline(points: [[Float]], closed: Bool, width: Float, color: Rgba8DTO)
    case fillCircle(cx: Float, cy: Float, radius: Float, color: Rgba8DTO)

    private enum CodingKeys: String, CodingKey {
        case FillRect, StrokePolyline, FillCircle
    }

    private struct RectPayload: Decodable {
        let x, y, w, h: Float
        let color: Rgba8DTO
    }
    private struct PolyPayload: Decodable {
        let points: [[Float]]
        let closed: Bool
        let width: Float
        let color: Rgba8DTO
    }
    private struct CirclePayload: Decodable {
        let cx, cy, radius: Float
        let color: Rgba8DTO
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        if let p = try container.decodeIfPresent(RectPayload.self, forKey: .FillRect) {
            self = .fillRect(x: p.x, y: p.y, w: p.w, h: p.h, color: p.color)
        } else if let p = try container.decodeIfPresent(PolyPayload.self, forKey: .StrokePolyline) {
            self = .strokePolyline(points: p.points, closed: p.closed, width: p.width, color: p.color)
        } else if let p = try container.decodeIfPresent(CirclePayload.self, forKey: .FillCircle) {
            self = .fillCircle(cx: p.cx, cy: p.cy, radius: p.radius, color: p.color)
        } else {
            self = .fillRect(x: 0, y: 0, w: 0, h: 0, color: Rgba8DTO(r: 0, g: 0, b: 0, a: 0))
        }
    }
}

struct DrawListDTO: Decodable {
    let width: Float
    let height: Float
    let ops: [DrawOpDTO]
}

struct DeployPlanDTO: Decodable {
    let backend_label: String
    let apply_command_preview: String
    let bypass_command_preview: String
    let notes: String
}

struct UsbInstrumentDTO: Decodable, Identifiable {
    var id: String { "\(vid)-\(pid)-\(device_path)" }
    let vid: UInt16
    let pid: UInt16
    let vendor_name: String
    let device_path: String
    let access: String
    let remediation_hint: String?
}

struct UiSnapshotDTO: Decodable {
    let route: String
    let locale: String
    let neutral_gray_locked: Bool
    let effective_neutral_gray: Bool
    let oled_panel_guard: Bool
    let cie_use_uv_1976: Bool
    let vcgt_tray_guard_active: Bool
    let show_terminal_drawer: Bool
    let tuning_hud_open: Bool
    let live_job_running: Bool
    let live_job_label: String?
    let notice: String?
    let preset: String
    let dispcal_cli: String
    let primary_display: String
    let connected_instrument: String?
    let argyll_status: String
    let argyll_ready: Bool
    let argyll_manifest_summary: String
    let tuning_luminance_nits: Double
    let tuning_cct_k: Double
    let tuning_delta_e: Double
    let tuning_r_pct: Double
    let tuning_g_pct: Double
    let tuning_b_pct: Double
    let srgb_coverage_pct: Double
    let p3_coverage_pct: Double
    let adobe_rgb_coverage_pct: Double
    let verify_mean_de: Double
    let verify_p95_de: Double
    let verify_max_de: Double
    let verify_worst_patch: String
    let verify_passed: Bool
    let printer_project_name: String
    let printer_color_space: String
    let printer_total_patches: UInt32
    let printer_pages: UInt32
    let printer_rows_per_page: UInt32
    let printer_cols_per_row: UInt32
    let printer_completed_rows: UInt32
    let printer_active_row_label: String
    let printer_chartread_cli: String
    let scanner_target_cht: String
    let scanner_image_label: String
    let scanner_image_width: UInt32
    let scanner_image_height: UInt32
    let scanner_image_bpp: UInt8
    let scanner_clip_pct: Float
    let scanner_corners_norm: [[Float]]
    let scanner_active_corner: Int?
    let spot_ambient_mode: Bool
    let spot_xyz: [Double]
    let spot_lab: [Double]
    let spot_cct_k: Double
    let spot_delta_e_ref: Double?
    let spot_cli: String
    let profile_selected_label: String
    let profile_compare_label: String?
    let profile_class: String
    let profile_color_space: String
    let profile_size_bytes: Int
    let profile_has_vcgt: Bool
    let profile_has_mhc2: Bool
    let profile_srgb_pct: Double?
    let profile_p3_pct: Double?
    let deploy_plan: DeployPlanDTO
    let wireless_running: Bool
    let wireless_lan_url: String
    let wireless_sequence: UInt64
    let wireless_window_scale: Float
    let wireless_qr_svg: String?
    let usb_instruments: [UsbInstrumentDTO]
    let raw_pty_log: [String]
    let strings: [String: String]

    func t(_ key: String) -> String {
        strings[key] ?? key
    }
}

@MainActor
final class AchromaStore: ObservableObject {
    nonisolated(unsafe) private var handle: OpaquePointer?
    @Published var snapshot: UiSnapshotDTO
    @Published var showInspector: Bool = true
    nonisolated(unsafe) private var pollTimer: Timer?

    init() {
        let h = achroma_create()
        self.handle = h
        self.snapshot = AchromaStore.decodeSnapshot(from: achroma_snapshot_json(h))
        self.pollTimer = Timer.scheduledTimer(withTimeInterval: 0.15, repeats: true) { [weak self] _ in
            Task { @MainActor [weak self] in
                guard let self, self.snapshot.live_job_running, let ptr = self.handle else { return }
                self.snapshot = AchromaStore.decodeSnapshot(from: achroma_poll_job_json(ptr))
            }
        }
    }

    deinit {
        pollTimer?.invalidate()
        if let h = handle {
            achroma_destroy(h)
        }
    }

    func send(_ payload: [String: Any]) {
        guard let h = handle,
              let data = try? JSONSerialization.data(withJSONObject: payload),
              let json = String(data: data, encoding: .utf8)
        else { return }
        let out = json.withCString { cstr in
            achroma_dispatch_json(h, cstr)
        }
        snapshot = AchromaStore.decodeSnapshot(from: out)
    }

    func send(_ type: String) {
        send(["type": type])
    }

    func fetchChart(_ kind: String, width: Float, height: Float) -> DrawListDTO {
        guard let h = handle else {
            return DrawListDTO(width: width, height: height, ops: [])
        }
        let raw = kind.withCString { cstr in
            achroma_chart_json(h, cstr, width, height)
        }
        guard let raw else {
            return DrawListDTO(width: width, height: height, ops: [])
        }
        defer { achroma_free_string(raw) }
        let str = String(cString: raw)
        return (try? JSONDecoder().decode(DrawListDTO.self, from: Data(str.utf8)))
            ?? DrawListDTO(width: width, height: height, ops: [])
    }

    func fetchScannerImage(width: UInt32, height: UInt32) -> CGImage? {
        guard let h = handle else { return nil }
        var len: Int = 0
        guard let ptr = achroma_scanner_rgba(h, width, height, &len), len > 0 else { return nil }
        defer { achroma_free_bytes(ptr, len) }
        let data = Data(bytes: ptr, count: len)
        return makeCGImage(rgba: data, width: Int(width), height: Int(height))
    }

    func fetchLoupeImage(size: UInt32) -> CGImage? {
        guard let h = handle else { return nil }
        var len: Int = 0
        guard let ptr = achroma_scanner_loupe_rgba(h, size, &len), len > 0 else { return nil }
        defer { achroma_free_bytes(ptr, len) }
        let data = Data(bytes: ptr, count: len)
        return makeCGImage(rgba: data, width: Int(size), height: Int(size))
    }

    private func makeCGImage(rgba: Data, width: Int, height: Int) -> CGImage? {
        guard let provider = CGDataProvider(data: rgba as CFData) else { return nil }
        return CGImage(
            width: width,
            height: height,
            bitsPerComponent: 8,
            bitsPerPixel: 32,
            bytesPerRow: width * 4,
            space: CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
            provider: provider,
            decode: nil,
            shouldInterpolate: true,
            intent: .defaultIntent
        )
    }

    private static func decodeSnapshot(from raw: UnsafeMutablePointer<CChar>?) -> UiSnapshotDTO {
        guard let raw else { fatalError("achroma_ffi returned null snapshot") }
        defer { achroma_free_string(raw) }
        let str = String(cString: raw)
        do {
            return try JSONDecoder().decode(UiSnapshotDTO.self, from: Data(str.utf8))
        } catch {
            fatalError("Failed to decode UiSnapshotDTO: \(error)")
        }
    }
}
