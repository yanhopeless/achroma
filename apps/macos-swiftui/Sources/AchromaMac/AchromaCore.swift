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

struct DisplaySummaryDTO: Decodable, Identifiable {
    var id: String { "\(index)-\(connector)" }
    let index: UInt8
    let connector: String
    let model_name: String
    let active_icc: String?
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
    let snapshot_version: UInt64
    let route: String
    let display_subtab: String
    let profiles_subtab: String
    let locale: String
    let theme_mode: String
    let chart_dark_mode: Bool
    let neutral_gray_locked: Bool
    let effective_neutral_gray: Bool
    let oled_panel_guard: Bool
    let cie_use_uv_1976: Bool
    let vcgt_tray_guard_active: Bool
    let show_terminal_drawer: Bool
    let tuning_hud_open: Bool
    let live_job_running: Bool
    let live_job_label: String?
    let installing_argyll: Bool
    let active_prompt: String?
    let patch_progress_current: UInt32?
    let patch_progress_total: UInt32?
    let active_job_dir: String?
    let notice: String?
    // 1-Click Auto Calibration Wizard
    let auto_cal_stage: String
    let auto_cal_step_index: UInt8
    let skip_osd_tuning: Bool
    let auto_deploy_on_pass: Bool
    // Display targets
    let selected_display_index: Int
    let preset: String
    let display_white_point_k: UInt32?
    let display_white_x: Double?
    let display_white_y: Double?
    let display_luminance_nits: Float?
    let display_tone_curve: String
    let display_quality: String
    let display_mode_flag: String
    let display_patch_count: UInt32
    let display_colprof_algorithm: String
    let verification_standard: String
    let independent_verification: Bool
    let tuning_is_live: Bool
    let spot_is_live: Bool
    let scanner_is_demo: Bool
    let vcgt_guard_supported: Bool
    let display_ccss_path: String?
    let display_ccmx_summary: String?
    let dispcal_cli: String
    let primary_display: String
    let displays: [DisplaySummaryDTO]
    let connected_instrument: String?
    let argyll_status: String
    let argyll_ready: Bool
    let argyll_manifest_summary: String
    // Uniformity
    let uniformity_side: UInt8
    let uniformity_selected_row: UInt8
    let uniformity_selected_col: UInt8
    let uniformity_max_lum_delta_pct: Double
    let uniformity_max_de: Double
    let uniformity_passed: Bool
    let uniformity_status: String
    // 3D LUT (.cube)
    let lut_source_space: String
    let lut_grid_size: UInt8
    let lut_intent: String
    // Settings
    let config_custom_argyll_dir: String
    let config_custom_jobs_dir: String
    let config_wayland_dweb_port: UInt16
    let config_data_dir: String
    // Live tuning
    let tuning_luminance_nits: Double
    let tuning_cct_k: Double
    let tuning_delta_e: Double
    let tuning_r_pct: Double
    let tuning_g_pct: Double
    let tuning_b_pct: Double
    // Gamut & Verify
    let srgb_coverage_pct: Double
    let p3_coverage_pct: Double
    let adobe_rgb_coverage_pct: Double
    let verify_mean_de: Double
    let verify_p95_de: Double
    let verify_max_de: Double
    let verify_rms_de: Double
    let verify_gray_max_dc: Double
    let verify_worst_patch: String
    let verify_passed: Bool
    // Printer
    let printer_project_name: String
    let printer_color_space: String
    let printer_paper_size: String
    let printer_instrument_code: String
    let printer_fwa: Bool
    let printer_illuminant: String
    let printer_ink_limit: UInt32
    let printer_total_patches: UInt32
    let printer_pages: UInt32
    let printer_rows_per_page: UInt32
    let printer_cols_per_row: UInt32
    let printer_completed_rows: UInt32
    let printer_active_row_label: String
    let printer_failed_row: UInt32?
    let printer_targen_cli: String
    let printer_printtarg_cli: String
    let printer_chartread_cli: String
    let printer_colprof_cli: String
    let printer_status_note: String?
    // Scanner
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
    let scanner_clip_pct: Float
    let scanner_clipped_pixels: UInt64
    let scanner_corners_norm: [[Float]]
    let scanner_active_corner: Int?
    let scanner_flagged_patches: [String]
    let scanner_ref_path: String?
    // Spot & Spectral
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
    let spot_cli: String
    // Profiles
    let installed_profiles: [String]
    let profile_selected_label: String
    let profile_compare_label: String?
    let profile_class: String
    let profile_color_space: String
    let profile_icc_version: String
    let profile_rendering_intent: String
    let profile_luminance_nits: Double?
    let profile_size_bytes: Int
    let profile_has_vcgt: Bool
    let profile_has_mhc2: Bool
    let profile_cct_k: Double?
    let profile_srgb_pct: Double?
    let profile_p3_pct: Double?
    let profile_adobe_pct: Double?
    let profile_rec2020_pct: Double?
    let profile_tags: [String]
    let deploy_plan: DeployPlanDTO
    let history_entries: [HistoryEntryDTO]
    let wireless_running: Bool
    let wireless_lan_url: String
    let wireless_sequence: UInt64
    let wireless_window_scale: Float
    let usb_instruments: [UsbInstrumentDTO]
    let raw_pty_log: [String]
    let strings: [String: String]

    func t(_ key: String) -> String {
        strings[key] ?? key
    }

    static let fallback = UiSnapshotDTO(
        snapshot_version: 0,
        route: "display",
        display_subtab: "calibrate",
        profiles_subtab: "inspector",
        locale: "zh-CN",
        theme_mode: "system",
        chart_dark_mode: false,
        neutral_gray_locked: false,
        effective_neutral_gray: false,
        oled_panel_guard: false,
        cie_use_uv_1976: false,
        vcgt_tray_guard_active: false,
        show_terminal_drawer: false,
        tuning_hud_open: false,
        live_job_running: false,
        live_job_label: nil,
        installing_argyll: false,
        active_prompt: nil,
        patch_progress_current: nil,
        patch_progress_total: nil,
        active_job_dir: nil,
        notice: "FFI snapshot fallback",
        auto_cal_stage: "idle",
        auto_cal_step_index: 0,
        skip_osd_tuning: false,
        auto_deploy_on_pass: false,
        selected_display_index: 0,
        preset: "srgb_d65",
        display_white_point_k: 6500,
        display_white_x: nil,
        display_white_y: nil,
        display_luminance_nits: 120,
        display_tone_curve: "gamma22",
        display_quality: "medium",
        display_mode_flag: "",
        display_patch_count: 128,
        display_colprof_algorithm: "curves_matrix",
        verification_standard: "iso12646",
        independent_verification: false,
        tuning_is_live: false,
        spot_is_live: false,
        scanner_is_demo: true,
        vcgt_guard_supported: false,
        display_ccss_path: nil,
        display_ccmx_summary: nil,
        dispcal_cli: "",
        primary_display: "Display",
        displays: [],
        connected_instrument: nil,
        argyll_status: "",
        argyll_ready: false,
        argyll_manifest_summary: "",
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
        config_custom_argyll_dir: "",
        config_custom_jobs_dir: "",
        config_wayland_dweb_port: 8088,
        config_data_dir: "",
        tuning_luminance_nits: 120,
        tuning_cct_k: 6500,
        tuning_delta_e: 0,
        tuning_r_pct: 0,
        tuning_g_pct: 0,
        tuning_b_pct: 0,
        srgb_coverage_pct: 100,
        p3_coverage_pct: 95,
        adobe_rgb_coverage_pct: 85,
        verify_mean_de: 0,
        verify_p95_de: 0,
        verify_max_de: 0,
        verify_rms_de: 0,
        verify_gray_max_dc: 0,
        verify_worst_patch: "",
        verify_passed: false,
        printer_project_name: "",
        printer_color_space: "Rgb",
        printer_paper_size: "A4",
        printer_instrument_code: "i1",
        printer_fwa: false,
        printer_illuminant: "D50",
        printer_ink_limit: 280,
        printer_total_patches: 480,
        printer_pages: 1,
        printer_rows_per_page: 20,
        printer_cols_per_row: 24,
        printer_completed_rows: 0,
        printer_active_row_label: "A",
        printer_failed_row: nil,
        printer_targen_cli: "",
        printer_printtarg_cli: "",
        printer_chartread_cli: "",
        printer_colprof_cli: "",
        printer_status_note: nil,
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
        scanner_clip_pct: 0,
        scanner_clipped_pixels: 0,
        scanner_corners_norm: [[0.06, 0.07], [0.94, 0.07], [0.94, 0.93], [0.06, 0.93]],
        scanner_active_corner: nil,
        scanner_flagged_patches: [],
        scanner_ref_path: nil,
        spot_ambient_mode: false,
        spot_continuous_mode: false,
        spot_xyz: [0, 0, 0],
        spot_lab: [0, 0, 0],
        spot_xy: [0.3127, 0.3290],
        spot_uv: [0.1978, 0.4683],
        spot_cct_k: 6500,
        spot_lux: 0,
        spot_cri_ra: 95,
        spot_cri_r9: 82,
        spot_swatch_rgb: [190, 190, 190],
        spot_ref_swatch_rgb: nil,
        spot_recommended_nits: 120,
        spot_delta_e_ref: nil,
        spot_cli: "",
        installed_profiles: [],
        profile_selected_label: "",
        profile_compare_label: nil,
        profile_class: "",
        profile_color_space: "",
        profile_icc_version: "4.3",
        profile_rendering_intent: "Perceptual",
        profile_luminance_nits: nil,
        profile_size_bytes: 0,
        profile_has_vcgt: false,
        profile_has_mhc2: false,
        profile_cct_k: nil,
        profile_srgb_pct: nil,
        profile_p3_pct: nil,
        profile_adobe_pct: nil,
        profile_rec2020_pct: nil,
        profile_tags: [],
        deploy_plan: DeployPlanDTO(backend_label: "", apply_command_preview: "", bypass_command_preview: "", notes: ""),
        history_entries: [],
        wireless_running: false,
        wireless_lan_url: "",
        wireless_sequence: 0,
        wireless_window_scale: 0.1,
        usb_instruments: [],
        raw_pty_log: [],
        strings: [:]
    )
}

@MainActor
final class AchromaStore: ObservableObject {
    nonisolated(unsafe) private var handle: OpaquePointer?
    @Published var snapshot: UiSnapshotDTO
    @Published var showInspector: Bool = true
    @Published var showTuningHud: Bool = false
    nonisolated(unsafe) private var pollTimer: Timer?
    private var spotTickCounter: Int = 0

    private var cachedScannerKey: String = ""
    private var cachedScannerImage: CGImage?
    private var cachedLoupeKey: String = ""
    private var cachedLoupeImage: CGImage?

    init() {
        let h = achroma_create()
        self.handle = h
        self.snapshot = AchromaStore.decodeSnapshot(from: achroma_snapshot_json(h)) ?? .fallback
        self.pollTimer = Timer.scheduledTimer(withTimeInterval: 0.15, repeats: true) { [weak self] _ in
            Task { @MainActor [weak self] in
                guard let self, let ptr = self.handle else { return }
                if self.snapshot.live_job_running || self.snapshot.installing_argyll {
                    if let next = AchromaStore.decodeSnapshot(from: achroma_poll_job_json(ptr)),
                       next.snapshot_version != self.snapshot.snapshot_version {
                        let enteringOsd = self.snapshot.auto_cal_stage != "osd_confirm"
                            && next.auto_cal_stage == "osd_confirm"
                        self.snapshot = next
                        if enteringOsd {
                            self.showTuningHud = true
                        }
                    }
                    if self.snapshot.spot_continuous_mode
                        && self.snapshot.route == "spot"
                        && self.snapshot.live_job_label == "spotread" {
                        self.spotTickCounter += 1
                        if self.spotTickCounter >= 7 {
                            self.spotTickCounter = 0
                            self.send(["type": "send_pty_key", "key": "Space"])
                        }
                    }
                } else if self.snapshot.spot_continuous_mode && self.snapshot.route == "spot" {
                    self.spotTickCounter += 1
                    if self.spotTickCounter >= 7 {
                        self.spotTickCounter = 0
                        self.send("spot_simulate_reading")
                    }
                }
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
        if let next = AchromaStore.decodeSnapshot(from: out) {
            let enteringOsd = snapshot.auto_cal_stage != "osd_confirm"
                && next.auto_cal_stage == "osd_confirm"
            snapshot = next
            if enteringOsd {
                showTuningHud = true
            }
        }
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
        let key = "\(snapshot.snapshot_version)-\(width)x\(height)"
        if key == cachedScannerKey, let img = cachedScannerImage {
            return img
        }
        guard let h = handle else { return nil }
        var len: Int = 0
        guard let ptr = achroma_scanner_rgba(h, width, height, &len), len > 0 else { return nil }
        defer { achroma_free_bytes(ptr, len) }
        let data = Data(bytes: ptr, count: len)
        let img = makeCGImage(rgba: data, width: Int(width), height: Int(height))
        cachedScannerKey = key
        cachedScannerImage = img
        return img
    }

    func fetchLoupeImage(size: UInt32) -> CGImage? {
        let key = "\(snapshot.snapshot_version)-\(size)"
        if key == cachedLoupeKey, let img = cachedLoupeImage {
            return img
        }
        guard let h = handle else { return nil }
        var len: Int = 0
        guard let ptr = achroma_scanner_loupe_rgba(h, size, &len), len > 0 else { return nil }
        defer { achroma_free_bytes(ptr, len) }
        let data = Data(bytes: ptr, count: len)
        let img = makeCGImage(rgba: data, width: Int(size), height: Int(size))
        cachedLoupeKey = key
        cachedLoupeImage = img
        return img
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

    private static func decodeSnapshot(from raw: UnsafeMutablePointer<CChar>?) -> UiSnapshotDTO? {
        guard let raw else { return nil }
        defer { achroma_free_string(raw) }
        let str = String(cString: raw)
        return try? JSONDecoder().decode(UiSnapshotDTO.self, from: Data(str.utf8))
    }
}
