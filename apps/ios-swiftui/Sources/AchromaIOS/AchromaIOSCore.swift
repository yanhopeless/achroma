import CoreGraphics
import Foundation
import SwiftUI
import UIKit
import UniformTypeIdentifiers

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
    case fillPolygon(points: [[Float]], color: Rgba8DTO)
    case strokePolyline(points: [[Float]], closed: Bool, width: Float, color: Rgba8DTO)
    case fillCircle(cx: Float, cy: Float, radius: Float, color: Rgba8DTO)
    case drawText(x: Float, y: Float, text: String, size: Float, color: Rgba8DTO, align: String)

    private enum CodingKeys: String, CodingKey {
        case FillRect, FillPolygon, StrokePolyline, FillCircle, DrawText
    }

    private struct RectPayload: Decodable {
        let x, y, w, h: Float
        let color: Rgba8DTO
    }
    private struct FillPolyPayload: Decodable {
        let points: [[Float]]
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
    private struct TextPayload: Decodable {
        let x, y: Float
        let text: String
        let size: Float
        let color: Rgba8DTO
        let align: String
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        if let p = try container.decodeIfPresent(RectPayload.self, forKey: .FillRect) {
            self = .fillRect(x: p.x, y: p.y, w: p.w, h: p.h, color: p.color)
        } else if let p = try container.decodeIfPresent(FillPolyPayload.self, forKey: .FillPolygon) {
            self = .fillPolygon(points: p.points, color: p.color)
        } else if let p = try container.decodeIfPresent(PolyPayload.self, forKey: .StrokePolyline) {
            self = .strokePolyline(points: p.points, closed: p.closed, width: p.width, color: p.color)
        } else if let p = try container.decodeIfPresent(CirclePayload.self, forKey: .FillCircle) {
            self = .fillCircle(cx: p.cx, cy: p.cy, radius: p.radius, color: p.color)
        } else if let p = try container.decodeIfPresent(TextPayload.self, forKey: .DrawText) {
            self = .drawText(x: p.x, y: p.y, text: p.text, size: p.size, color: p.color, align: p.align)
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

struct HistoryEntryDTO: Decodable, Identifiable {
    let id: String
    let timestamp_utc: String
    let display_name: String
    let white_point_cct_k: Double
    let luminance_nits: Double
    let mean_de2000: Double
    let p95_de2000: Double
    let max_de2000: Double
    let passed: Bool
}

struct UiSnapshotDTO: Decodable {
    let snapshot_version: UInt64
    let route: String
    let display_subtab: String
    let profiles_subtab: String
    let locale: String
    let theme_mode: String
    let chart_dark_mode: Bool
    let effective_neutral_gray: Bool
    let oled_panel_guard: Bool
    let cie_use_uv_1976: Bool
    let notice: String?
    let preset: String
    let display_quality: String
    let dispcal_cli: String
    let primary_display: String
    let connected_instrument: String?
    let uniformity_side: UInt8
    let uniformity_selected_row: UInt8
    let uniformity_selected_col: UInt8
    let uniformity_max_lum_delta_pct: Double
    let uniformity_max_de: Double
    let uniformity_passed: Bool
    let uniformity_status: String
    let lut_source_space: String
    let lut_grid_size: UInt8
    let lut_intent: String
    let config_data_dir: String
    let tuning_luminance_nits: Double
    let tuning_cct_k: Double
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
    let printer_paper_size: String
    let printer_instrument_code: String
    let printer_fwa: Bool
    let printer_illuminant: String
    let printer_total_patches: UInt32
    let printer_pages: UInt32
    let printer_rows_per_page: UInt32
    let printer_cols_per_row: UInt32
    let printer_completed_rows: UInt32
    let printer_active_row_label: String
    let scanner_target_kind: String
    let scanner_target_cht: String
    let scanner_inner_shrink: Float
    let scanner_zoom: Float
    let scanner_pan_u: Float
    let scanner_pan_v: Float
    let scanner_pan_mode: Bool
    let scanner_image_label: String
    let scanner_image_width: UInt32
    let scanner_image_height: UInt32
    let scanner_image_bpp: UInt8
    let scanner_clipped_pixels: UInt64
    let scanner_corners_norm: [[Float]]
    let scanner_active_corner: Int?
    let scanner_flagged_patches: [String]
    let spot_ambient_mode: Bool
    let spot_continuous_mode: Bool
    let spot_xyz: [Double]
    let spot_lab: [Double]
    let spot_xy: [Double]
    let spot_uv: [Double]
    let spot_cct_k: Double
    let spot_lux: Double
    let spot_cri_ra: Double
    let spot_cri_r9: Double
    let spot_swatch_rgb: [UInt8]
    let spot_ref_swatch_rgb: [UInt8]?
    let spot_recommended_nits: Float
    let spot_delta_e_ref: Double?
    let profile_selected_label: String
    let profile_compare_label: String?
    let profile_class: String
    let profile_color_space: String
    let profile_icc_version: String
    let profile_rendering_intent: String
    let profile_size_bytes: Int
    let profile_has_vcgt: Bool
    let profile_has_mhc2: Bool
    let profile_tags: [String]
    let history_entries: [HistoryEntryDTO]
    let wireless_running: Bool
    let wireless_lan_url: String
    let wireless_sequence: UInt64
    let wireless_receiver_url: String
    let wireless_receiver_active: Bool
    let wireless_receiver_r: Float
    let wireless_receiver_g: Float
    let wireless_receiver_b: Float
    let wireless_receiver_scale: Float
    let wireless_receiver_seq: UInt64
    let wireless_receiver_status: String
    let strings: [String: String]

    func t(_ key: String) -> String {
        strings[key] ?? key
    }

    static let fallback = UiSnapshotDTO(
        snapshot_version: 0,
        route: "spot",
        display_subtab: "calibrate",
        profiles_subtab: "inspector",
        locale: "zh-CN",
        theme_mode: "system",
        chart_dark_mode: false,
        effective_neutral_gray: false,
        oled_panel_guard: false,
        cie_use_uv_1976: false,
        notice: nil,
        preset: "srgb_d65",
        display_quality: "medium",
        dispcal_cli: "",
        primary_display: "iOS Display",
        connected_instrument: nil,
        uniformity_side: 3,
        uniformity_selected_row: 1,
        uniformity_selected_col: 1,
        uniformity_max_lum_delta_pct: 0,
        uniformity_max_de: 0,
        uniformity_passed: false,
        uniformity_status: "—",
        lut_source_space: "rec709",
        lut_grid_size: 33,
        lut_intent: "relative",
        config_data_dir: "",
        tuning_luminance_nits: 120,
        tuning_cct_k: 6500,
        srgb_coverage_pct: 100,
        p3_coverage_pct: 99,
        adobe_rgb_coverage_pct: 86,
        verify_mean_de: 0.4,
        verify_p95_de: 0.9,
        verify_max_de: 1.2,
        verify_worst_patch: "",
        verify_passed: false,
        printer_project_name: "PrinterJob",
        printer_color_space: "Rgb",
        printer_paper_size: "A4",
        printer_instrument_code: "i1",
        printer_fwa: false,
        printer_illuminant: "D50",
        printer_total_patches: 480,
        printer_pages: 1,
        printer_rows_per_page: 20,
        printer_cols_per_row: 24,
        printer_completed_rows: 0,
        printer_active_row_label: "A",
        scanner_target_kind: "It872Reflective",
        scanner_target_cht: "it8.cht",
        scanner_inner_shrink: 0.8,
        scanner_zoom: 1.0,
        scanner_pan_u: 0.5,
        scanner_pan_v: 0.5,
        scanner_pan_mode: false,
        scanner_image_label: "",
        scanner_image_width: 0,
        scanner_image_height: 0,
        scanner_image_bpp: 16,
        scanner_clipped_pixels: 0,
        scanner_corners_norm: [[0.06, 0.07], [0.94, 0.07], [0.94, 0.93], [0.06, 0.93]],
        scanner_active_corner: nil,
        scanner_flagged_patches: [],
        spot_ambient_mode: false,
        spot_continuous_mode: false,
        spot_xyz: [100, 120, 110],
        spot_lab: [90, 0, 0],
        spot_xy: [0.3127, 0.3290],
        spot_uv: [0.1978, 0.4683],
        spot_cct_k: 6500,
        spot_lux: 180,
        spot_cri_ra: 95,
        spot_cri_r9: 84,
        spot_swatch_rgb: [190, 190, 190],
        spot_ref_swatch_rgb: nil,
        spot_recommended_nits: 120,
        spot_delta_e_ref: nil,
        profile_selected_label: "Display P3",
        profile_compare_label: nil,
        profile_class: "Display",
        profile_color_space: "RGB",
        profile_icc_version: "4.3",
        profile_rendering_intent: "Perceptual",
        profile_size_bytes: 0,
        profile_has_vcgt: false,
        profile_has_mhc2: false,
        profile_tags: [],
        history_entries: [],
        wireless_running: false,
        wireless_lan_url: "",
        wireless_sequence: 0,
        wireless_receiver_url: "",
        wireless_receiver_active: false,
        wireless_receiver_r: 0.5,
        wireless_receiver_g: 0.5,
        wireless_receiver_b: 0.5,
        wireless_receiver_scale: 0.12,
        wireless_receiver_seq: 0,
        wireless_receiver_status: "",
        strings: [:]
    )
}

/// Generic export document for `.cube`, `.html`, `.csv`, and `.colproj` via native iOS Files sheet.
struct AchromaExportDocument: FileDocument {
    static var readableContentTypes: [UTType] { [.data, .plainText, .html, .commaSeparatedText, .zip] }
    var data: Data

    init(data: Data = Data()) {
        self.data = data
    }

    init(configuration: ReadConfiguration) throws {
        self.data = configuration.file.regularFileContents ?? Data()
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: data)
    }
}

@MainActor
final class AchromaIOSStore: ObservableObject {
    nonisolated(unsafe) private var handle: OpaquePointer?
    @Published var snapshot: UiSnapshotDTO
    nonisolated(unsafe) private var timer: Timer?
    private let pollQueue = DispatchQueue(label: "dev.achroma.ios.wireless", qos: .userInitiated)
    private var wirelessPollInFlight: Bool = false
    private var spotTickCount: Int = 0

    private var cachedScannerKey: String = ""
    private var cachedScannerImage: UIImage?
    private var cachedLoupeKey: String = ""
    private var cachedLoupeImage: UIImage?

    init() {
        let supportDir = FileManager.default
            .urls(for: .applicationSupportDirectory, in: .userDomainMask)
            .first?
            .appendingPathComponent("Achroma", isDirectory: true)
        if let dir = supportDir {
            try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        }
        let h: OpaquePointer? = if let path = supportDir?.path {
            path.withCString { achroma_create_with_data_dir($0) }
        } else {
            achroma_create()
        }
        self.handle = h
        self.snapshot = AchromaIOSStore.decodeSnapshot(from: achroma_snapshot_json(h)) ?? .fallback
        // Default handheld landing view is Spot & Spectral Meter (matching Android).
        self.send(["type": "navigate", "route": "spot"])

        self.timer = Timer.scheduledTimer(withTimeInterval: 0.18, repeats: true) { [weak self] _ in
            Task { @MainActor [weak self] in
                guard let self else { return }
                if self.snapshot.wireless_receiver_active {
                    self.pollWirelessInBackground()
                } else if self.snapshot.spot_continuous_mode && self.snapshot.route == "spot" {
                    self.spotTickCount += 1
                    if self.spotTickCount >= 6 {
                        self.spotTickCount = 0
                        self.send("spot_simulate_reading")
                    }
                }
            }
        }
    }

    deinit {
        timer?.invalidate()
        pollQueue.sync {}
        if let h = handle {
            achroma_destroy(h)
        }
    }

    private func pollWirelessInBackground() {
        guard !wirelessPollInFlight, let h = handle else { return }
        wirelessPollInFlight = true
        let expectedVer = snapshot.snapshot_version
        pollQueue.async { [weak self] in
            let cmd = "{\"type\":\"poll_wireless_receiver\"}"
            let raw = cmd.withCString { achroma_dispatch_json(h, $0) }
            let decoded = AchromaIOSStore.decodeSnapshot(from: raw)
            Task { @MainActor [weak self] in
                guard let self else { return }
                self.wirelessPollInFlight = false
                if let next = decoded, next.snapshot_version != expectedVer {
                    self.snapshot = next
                    UIApplication.shared.isIdleTimerDisabled = next.wireless_receiver_active
                }
            }
        }
    }

    func send(_ payload: [String: Any]) {
        guard let h = handle,
              let data = try? JSONSerialization.data(withJSONObject: payload),
              let json = String(data: data, encoding: .utf8)
        else { return }
        let out = json.withCString { achroma_dispatch_json(h, $0) }
        if let next = AchromaIOSStore.decodeSnapshot(from: out) {
            snapshot = next
            UIApplication.shared.isIdleTimerDisabled = next.wireless_receiver_active
        }
    }

    func send(_ type: String) {
        send(["type": type])
    }

    /// Generates an export file into temp storage using a Rust command, then returns its bytes for `.fileExporter`.
    func generateExportData(commandType: String, tempName: String) -> Data? {
        let tmp = FileManager.default.temporaryDirectory.appendingPathComponent(tempName)
        try? FileManager.default.removeItem(at: tmp)
        send(["type": commandType, "path": tmp.path])
        return try? Data(contentsOf: tmp)
    }

    /// Safely copies a security-scoped document picker URL into temporary storage for Rust FFI import.
    func stageImportedFile(url: URL, tempName: String) -> String? {
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        let dst = FileManager.default.temporaryDirectory.appendingPathComponent(tempName)
        try? FileManager.default.removeItem(at: dst)
        do {
            try FileManager.default.copyItem(at: url, to: dst)
            return dst.path
        } catch {
            return nil
        }
    }

    func fetchChart(_ kind: String, width: Float, height: Float) -> DrawListDTO {
        guard let h = handle else {
            return DrawListDTO(width: width, height: height, ops: [])
        }
        let raw = kind.withCString { achroma_chart_json(h, $0, width, height) }
        guard let raw else {
            return DrawListDTO(width: width, height: height, ops: [])
        }
        defer { achroma_free_string(raw) }
        let str = String(cString: raw)
        return (try? JSONDecoder().decode(DrawListDTO.self, from: Data(str.utf8)))
            ?? DrawListDTO(width: width, height: height, ops: [])
    }

    func fetchScannerImage(width: UInt32, height: UInt32) -> UIImage? {
        let key = "\(snapshot.snapshot_version)-\(width)x\(height)"
        if key == cachedScannerKey, let img = cachedScannerImage { return img }
        guard let h = handle else { return nil }
        var len: Int = 0
        guard let ptr = achroma_scanner_rgba(h, width, height, &len), len > 0 else { return nil }
        defer { achroma_free_bytes(ptr, len) }
        let data = Data(bytes: ptr, count: len)
        let img = makeUIImage(rgba: data, width: Int(width), height: Int(height))
        cachedScannerKey = key
        cachedScannerImage = img
        return img
    }

    func fetchLoupeImage(size: UInt32) -> UIImage? {
        let key = "\(snapshot.snapshot_version)-\(size)"
        if key == cachedLoupeKey, let img = cachedLoupeImage { return img }
        guard let h = handle else { return nil }
        var len: Int = 0
        guard let ptr = achroma_scanner_loupe_rgba(h, size, &len), len > 0 else { return nil }
        defer { achroma_free_bytes(ptr, len) }
        let data = Data(bytes: ptr, count: len)
        let img = makeUIImage(rgba: data, width: Int(size), height: Int(size))
        cachedLoupeKey = key
        cachedLoupeImage = img
        return img
    }

    private func makeUIImage(rgba: Data, width: Int, height: Int) -> UIImage? {
        guard let provider = CGDataProvider(data: rgba as CFData),
              let cg = CGImage(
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
        else { return nil }
        return UIImage(cgImage: cg)
    }

    nonisolated private static func decodeSnapshot(from raw: UnsafeMutablePointer<CChar>?) -> UiSnapshotDTO? {
        guard let raw else { return nil }
        defer { achroma_free_string(raw) }
        let str = String(cString: raw)
        return try? JSONDecoder().decode(UiSnapshotDTO.self, from: Data(str.utf8))
    }
}
