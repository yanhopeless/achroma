using System.Runtime.InteropServices;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace AchromaWinUI;

internal static partial class AchromaNative
{
    private const string Dll = "achroma_ffi";

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr achroma_create();

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
    internal static extern void achroma_destroy(IntPtr handle);

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr achroma_snapshot_json(IntPtr handle);

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr achroma_dispatch_json(
        IntPtr handle,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string cmdJson);

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr achroma_poll_job_json(IntPtr handle);

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr achroma_chart_json(
        IntPtr handle,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string chartKind,
        float width,
        float height);

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr achroma_scanner_rgba(
        IntPtr handle,
        uint width,
        uint height,
        out nuint outLen);

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
    internal static extern IntPtr achroma_scanner_loupe_rgba(
        IntPtr handle,
        uint size,
        out nuint outLen);

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
    internal static extern void achroma_free_string(IntPtr ptr);

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
    internal static extern void achroma_free_bytes(IntPtr ptr, nuint len);

    internal static string TakeString(IntPtr ptr)
    {
        if (ptr == IntPtr.Zero) return "{}";
        try
        {
            return Marshal.PtrToStringUTF8(ptr) ?? "{}";
        }
        finally
        {
            achroma_free_string(ptr);
        }
    }

    internal static byte[] TakeBytes(IntPtr ptr, nuint len)
    {
        if (ptr == IntPtr.Zero || len == 0) return Array.Empty<byte>();
        try
        {
            var buf = new byte[(int)len];
            Marshal.Copy(ptr, buf, 0, (int)len);
            return buf;
        }
        finally
        {
            achroma_free_bytes(ptr, len);
        }
    }
}

public sealed class DisplaySummaryDto
{
    [JsonPropertyName("index")] public byte Index { get; set; }
    [JsonPropertyName("connector")] public string Connector { get; set; } = "";
    [JsonPropertyName("model_name")] public string ModelName { get; set; } = "";
    [JsonPropertyName("active_icc")] public string? ActiveIcc { get; set; }
}

public sealed class UsbInstrumentDto
{
    [JsonPropertyName("vid")] public ushort Vid { get; set; }
    [JsonPropertyName("pid")] public ushort Pid { get; set; }
    [JsonPropertyName("vendor_name")] public string VendorName { get; set; } = "";
    [JsonPropertyName("device_path")] public string DevicePath { get; set; } = "";
    [JsonPropertyName("access")] public string Access { get; set; } = "";
    [JsonPropertyName("remediation_hint")] public string? RemediationHint { get; set; }
}

public sealed class HistoryEntryDto
{
    [JsonPropertyName("id")] public string Id { get; set; } = "";
    [JsonPropertyName("timestamp_utc")] public string TimestampUtc { get; set; } = "";
    [JsonPropertyName("display_name")] public string DisplayName { get; set; } = "";
    [JsonPropertyName("white_point_cct_k")] public double WhitePointCctK { get; set; }
    [JsonPropertyName("luminance_nits")] public double LuminanceNits { get; set; }
    [JsonPropertyName("mean_de2000")] public double MeanDe2000 { get; set; }
    [JsonPropertyName("p95_de2000")] public double P95De2000 { get; set; }
    [JsonPropertyName("max_de2000")] public double MaxDe2000 { get; set; }
    [JsonPropertyName("passed")] public bool Passed { get; set; }
}

public sealed class DeployPlanDto
{
    [JsonPropertyName("backend_label")] public string BackendLabel { get; set; } = "";
    [JsonPropertyName("apply_command_preview")] public string ApplyCommandPreview { get; set; } = "";
    [JsonPropertyName("bypass_command_preview")] public string BypassCommandPreview { get; set; } = "";
    [JsonPropertyName("notes")] public string Notes { get; set; } = "";
}

public sealed class UiSnapshotDto
{
    [JsonPropertyName("snapshot_version")] public ulong SnapshotVersion { get; set; }
    [JsonPropertyName("route")] public string Route { get; set; } = "display";
    [JsonPropertyName("display_subtab")] public string DisplaySubtab { get; set; } = "calibrate";
    [JsonPropertyName("profiles_subtab")] public string ProfilesSubtab { get; set; } = "inspector";
    [JsonPropertyName("locale")] public string Locale { get; set; } = "zh-CN";
    [JsonPropertyName("theme_mode")] public string ThemeMode { get; set; } = "system";
    [JsonPropertyName("chart_dark_mode")] public bool ChartDarkMode { get; set; }
    [JsonPropertyName("neutral_gray_locked")] public bool NeutralGrayLocked { get; set; }
    [JsonPropertyName("effective_neutral_gray")] public bool EffectiveNeutralGray { get; set; }
    [JsonPropertyName("oled_panel_guard")] public bool OledPanelGuard { get; set; }
    [JsonPropertyName("cie_use_uv_1976")] public bool CieUseUv1976 { get; set; }
    [JsonPropertyName("vcgt_tray_guard_active")] public bool VcgtTrayGuardActive { get; set; }
    [JsonPropertyName("show_terminal_drawer")] public bool ShowTerminalDrawer { get; set; }
    [JsonPropertyName("live_job_running")] public bool LiveJobRunning { get; set; }
    [JsonPropertyName("live_job_label")] public string? LiveJobLabel { get; set; }
    [JsonPropertyName("installing_argyll")] public bool InstallingArgyll { get; set; }
    [JsonPropertyName("active_prompt")] public string? ActivePrompt { get; set; }
    [JsonPropertyName("patch_progress_current")] public uint? PatchProgressCurrent { get; set; }
    [JsonPropertyName("patch_progress_total")] public uint? PatchProgressTotal { get; set; }
    [JsonPropertyName("active_job_dir")] public string? ActiveJobDir { get; set; }
    [JsonPropertyName("notice")] public string? Notice { get; set; }
    // Auto Calibration Wizard
    [JsonPropertyName("auto_cal_stage")] public string AutoCalStage { get; set; } = "idle";
    [JsonPropertyName("auto_cal_step_index")] public byte AutoCalStepIndex { get; set; }
    [JsonPropertyName("skip_osd_tuning")] public bool SkipOsdTuning { get; set; }
    [JsonPropertyName("auto_deploy_on_pass")] public bool AutoDeployOnPass { get; set; }
    // Display Targets
    [JsonPropertyName("selected_display_index")] public int SelectedDisplayIndex { get; set; }
    [JsonPropertyName("preset")] public string Preset { get; set; } = "srgb_d65";
    [JsonPropertyName("display_white_point_k")] public uint? DisplayWhitePointK { get; set; }
    [JsonPropertyName("display_white_x")] public double? DisplayWhiteX { get; set; }
    [JsonPropertyName("display_white_y")] public double? DisplayWhiteY { get; set; }
    [JsonPropertyName("display_luminance_nits")] public float? DisplayLuminanceNits { get; set; }
    [JsonPropertyName("display_tone_curve")] public string DisplayToneCurve { get; set; } = "gamma22";
    [JsonPropertyName("display_quality")] public string DisplayQuality { get; set; } = "medium";
    [JsonPropertyName("display_mode_flag")] public string DisplayModeFlag { get; set; } = "";
    [JsonPropertyName("display_patch_count")] public uint DisplayPatchCount { get; set; } = 128;
    [JsonPropertyName("display_colprof_algorithm")] public string DisplayColprofAlgorithm { get; set; } = "curves_matrix";
    [JsonPropertyName("verification_standard")] public string VerificationStandard { get; set; } = "iso12646";
    [JsonPropertyName("independent_verification")] public bool IndependentVerification { get; set; }
    [JsonPropertyName("tuning_is_live")] public bool TuningIsLive { get; set; }
    [JsonPropertyName("spot_is_live")] public bool SpotIsLive { get; set; }
    [JsonPropertyName("scanner_is_demo")] public bool ScannerIsDemo { get; set; } = true;
    [JsonPropertyName("vcgt_guard_supported")] public bool VcgtGuardSupported { get; set; }
    [JsonPropertyName("display_ccss_path")] public string? DisplayCcssPath { get; set; }
    [JsonPropertyName("display_ccmx_summary")] public string? DisplayCcmxSummary { get; set; }
    [JsonPropertyName("dispcal_cli")] public string DispcalCli { get; set; } = "";
    [JsonPropertyName("primary_display")] public string PrimaryDisplay { get; set; } = "";
    [JsonPropertyName("displays")] public List<DisplaySummaryDto> Displays { get; set; } = new();
    [JsonPropertyName("connected_instrument")] public string? ConnectedInstrument { get; set; }
    [JsonPropertyName("argyll_status")] public string ArgyllStatus { get; set; } = "";
    [JsonPropertyName("argyll_ready")] public bool ArgyllReady { get; set; }
    [JsonPropertyName("argyll_manifest_summary")] public string ArgyllManifestSummary { get; set; } = "";
    // Uniformity
    [JsonPropertyName("uniformity_side")] public byte UniformitySide { get; set; } = 3;
    [JsonPropertyName("uniformity_selected_row")] public byte UniformitySelectedRow { get; set; } = 1;
    [JsonPropertyName("uniformity_selected_col")] public byte UniformitySelectedCol { get; set; } = 1;
    [JsonPropertyName("uniformity_max_lum_delta_pct")] public double UniformityMaxLumDeltaPct { get; set; }
    [JsonPropertyName("uniformity_max_de")] public double UniformityMaxDe { get; set; }
    [JsonPropertyName("uniformity_passed")] public bool UniformityPassed { get; set; }
    [JsonPropertyName("uniformity_status")] public string UniformityStatus { get; set; } = "—";
    // 3D LUT (.cube)
    [JsonPropertyName("lut_source_space")] public string LutSourceSpace { get; set; } = "rec709";
    [JsonPropertyName("lut_grid_size")] public byte LutGridSize { get; set; } = 33;
    [JsonPropertyName("lut_intent")] public string LutIntent { get; set; } = "relative";
    // Config
    [JsonPropertyName("config_custom_argyll_dir")] public string ConfigCustomArgyllDir { get; set; } = "";
    [JsonPropertyName("config_custom_jobs_dir")] public string ConfigCustomJobsDir { get; set; } = "";
    [JsonPropertyName("config_data_dir")] public string ConfigDataDir { get; set; } = "";
    // Live Tuning
    [JsonPropertyName("tuning_luminance_nits")] public double TuningLuminanceNits { get; set; }
    [JsonPropertyName("tuning_cct_k")] public double TuningCctK { get; set; }
    [JsonPropertyName("tuning_delta_e")] public double TuningDeltaE { get; set; }
    [JsonPropertyName("tuning_r_pct")] public double TuningRPct { get; set; }
    [JsonPropertyName("tuning_g_pct")] public double TuningGPct { get; set; }
    [JsonPropertyName("tuning_b_pct")] public double TuningBPct { get; set; }
    // Gamut & Verify
    [JsonPropertyName("srgb_coverage_pct")] public double SrgbCoveragePct { get; set; }
    [JsonPropertyName("p3_coverage_pct")] public double P3CoveragePct { get; set; }
    [JsonPropertyName("adobe_rgb_coverage_pct")] public double AdobeRgbCoveragePct { get; set; }
    [JsonPropertyName("verify_mean_de")] public double VerifyMeanDe { get; set; }
    [JsonPropertyName("verify_p95_de")] public double VerifyP95De { get; set; }
    [JsonPropertyName("verify_max_de")] public double VerifyMaxDe { get; set; }
    [JsonPropertyName("verify_rms_de")] public double VerifyRmsDe { get; set; }
    [JsonPropertyName("verify_gray_max_dc")] public double VerifyGrayMaxDc { get; set; }
    [JsonPropertyName("verify_worst_patch")] public string VerifyWorstPatch { get; set; } = "";
    [JsonPropertyName("verify_passed")] public bool VerifyPassed { get; set; }
    // Printer
    [JsonPropertyName("printer_project_name")] public string PrinterProjectName { get; set; } = "";
    [JsonPropertyName("printer_color_space")] public string PrinterColorSpace { get; set; } = "Rgb";
    [JsonPropertyName("printer_paper_size")] public string PrinterPaperSize { get; set; } = "A4";
    [JsonPropertyName("printer_instrument_code")] public string PrinterInstrumentCode { get; set; } = "i1";
    [JsonPropertyName("printer_fwa")] public bool PrinterFwa { get; set; }
    [JsonPropertyName("printer_illuminant")] public string PrinterIlluminant { get; set; } = "D50";
    [JsonPropertyName("printer_ink_limit")] public uint PrinterInkLimit { get; set; } = 280;
    [JsonPropertyName("printer_total_patches")] public uint PrinterTotalPatches { get; set; }
    [JsonPropertyName("printer_pages")] public uint PrinterPages { get; set; }
    [JsonPropertyName("printer_rows_per_page")] public uint PrinterRowsPerPage { get; set; }
    [JsonPropertyName("printer_cols_per_row")] public uint PrinterColsPerRow { get; set; }
    [JsonPropertyName("printer_completed_rows")] public uint PrinterCompletedRows { get; set; }
    [JsonPropertyName("printer_active_row_label")] public string PrinterActiveRowLabel { get; set; } = "A";
    [JsonPropertyName("printer_targen_cli")] public string PrinterTargenCli { get; set; } = "";
    [JsonPropertyName("printer_printtarg_cli")] public string PrinterPrinttargCli { get; set; } = "";
    [JsonPropertyName("printer_chartread_cli")] public string PrinterChartreadCli { get; set; } = "";
    [JsonPropertyName("printer_colprof_cli")] public string PrinterColprofCli { get; set; } = "";
    [JsonPropertyName("printer_status_note")] public string? PrinterStatusNote { get; set; }
    // Scanner
    [JsonPropertyName("scanner_target_kind")] public string ScannerTargetKind { get; set; } = "It872Reflective";
    [JsonPropertyName("scanner_target_cht")] public string ScannerTargetCht { get; set; } = "";
    [JsonPropertyName("scanner_inner_shrink")] public float ScannerInnerShrink { get; set; } = 0.8f;
    [JsonPropertyName("scanner_zoom")] public float ScannerZoom { get; set; } = 1.0f;
    [JsonPropertyName("scanner_pan_u")] public float ScannerPanU { get; set; } = 0.5f;
    [JsonPropertyName("scanner_pan_v")] public float ScannerPanV { get; set; } = 0.5f;
    [JsonPropertyName("scanner_pan_mode")] public bool ScannerPanMode { get; set; }
    [JsonPropertyName("scanner_image_label")] public string ScannerImageLabel { get; set; } = "";
    [JsonPropertyName("scanner_image_width")] public uint ScannerImageWidth { get; set; }
    [JsonPropertyName("scanner_image_height")] public uint ScannerImageHeight { get; set; }
    [JsonPropertyName("scanner_image_bpp")] public byte ScannerImageBpp { get; set; }
    [JsonPropertyName("scanner_clip_pct")] public float ScannerClipPct { get; set; }
    [JsonPropertyName("scanner_clipped_pixels")] public ulong ScannerClippedPixels { get; set; }
    [JsonPropertyName("scanner_corners_norm")] public float[][] ScannerCornersNorm { get; set; } = Array.Empty<float[]>();
    [JsonPropertyName("scanner_active_corner")] public int? ScannerActiveCorner { get; set; }
    [JsonPropertyName("scanner_flagged_patches")] public List<string> ScannerFlaggedPatches { get; set; } = new();
    [JsonPropertyName("scanner_ref_path")] public string? ScannerRefPath { get; set; }
    // Spot
    [JsonPropertyName("spot_ambient_mode")] public bool SpotAmbientMode { get; set; }
    [JsonPropertyName("spot_continuous_mode")] public bool SpotContinuousMode { get; set; }
    [JsonPropertyName("spot_xyz")] public double[] SpotXyz { get; set; } = Array.Empty<double>();
    [JsonPropertyName("spot_lab")] public double[] SpotLab { get; set; } = Array.Empty<double>();
    [JsonPropertyName("spot_xy")] public double[] SpotXy { get; set; } = Array.Empty<double>();
    [JsonPropertyName("spot_uv")] public double[] SpotUv { get; set; } = Array.Empty<double>();
    [JsonPropertyName("spot_cct_k")] public double SpotCctK { get; set; }
    [JsonPropertyName("spot_lux")] public double SpotLux { get; set; }
    [JsonPropertyName("spot_cri_ra")] public double SpotCriRa { get; set; }
    [JsonPropertyName("spot_cri_r9")] public double SpotCriR9 { get; set; }
    [JsonPropertyName("spot_swatch_rgb")] public byte[] SpotSwatchRgb { get; set; } = new byte[] { 190, 190, 190 };
    [JsonPropertyName("spot_ref_swatch_rgb")] public byte[]? SpotRefSwatchRgb { get; set; }
    [JsonPropertyName("spot_recommended_nits")] public float SpotRecommendedNits { get; set; } = 120f;
    [JsonPropertyName("spot_delta_e_ref")] public double? SpotDeltaERef { get; set; }
    // Profiles
    [JsonPropertyName("installed_profiles")] public List<string> InstalledProfiles { get; set; } = new();
    [JsonPropertyName("profile_selected_label")] public string ProfileSelectedLabel { get; set; } = "";
    [JsonPropertyName("profile_compare_label")] public string? ProfileCompareLabel { get; set; }
    [JsonPropertyName("profile_class")] public string ProfileClass { get; set; } = "";
    [JsonPropertyName("profile_color_space")] public string ProfileColorSpace { get; set; } = "";
    [JsonPropertyName("profile_icc_version")] public string ProfileIccVersion { get; set; } = "4.3";
    [JsonPropertyName("profile_rendering_intent")] public string ProfileRenderingIntent { get; set; } = "Perceptual";
    [JsonPropertyName("profile_luminance_nits")] public double? ProfileLuminanceNits { get; set; }
    [JsonPropertyName("profile_size_bytes")] public int ProfileSizeBytes { get; set; }
    [JsonPropertyName("profile_has_vcgt")] public bool ProfileHasVcgt { get; set; }
    [JsonPropertyName("profile_has_mhc2")] public bool ProfileHasMhc2 { get; set; }
    [JsonPropertyName("profile_cct_k")] public double? ProfileCctK { get; set; }
    [JsonPropertyName("profile_srgb_pct")] public double? ProfileSrgbPct { get; set; }
    [JsonPropertyName("profile_p3_pct")] public double? ProfileP3Pct { get; set; }
    [JsonPropertyName("profile_adobe_pct")] public double? ProfileAdobePct { get; set; }
    [JsonPropertyName("profile_rec2020_pct")] public double? ProfileRec2020Pct { get; set; }
    [JsonPropertyName("profile_tags")] public List<string> ProfileTags { get; set; } = new();
    [JsonPropertyName("deploy_plan")] public DeployPlanDto DeployPlan { get; set; } = new();
    [JsonPropertyName("history_entries")] public List<HistoryEntryDto> HistoryEntries { get; set; } = new();
    [JsonPropertyName("wireless_running")] public bool WirelessRunning { get; set; }
    [JsonPropertyName("wireless_lan_url")] public string WirelessLanUrl { get; set; } = "";
    [JsonPropertyName("wireless_sequence")] public ulong WirelessSequence { get; set; }
    [JsonPropertyName("usb_instruments")] public List<UsbInstrumentDto> UsbInstruments { get; set; } = new();
    [JsonPropertyName("raw_pty_log")] public List<string> RawPtyLog { get; set; } = new();
    [JsonPropertyName("strings")] public Dictionary<string, string> Strings { get; set; } = new();

    public string T(string key) => Strings.TryGetValue(key, out var val) ? val : key;
}

public sealed class AchromaSession : IDisposable
{
    private IntPtr _handle;
    public UiSnapshotDto Snapshot { get; private set; }

    public AchromaSession()
    {
        _handle = AchromaNative.achroma_create();
        var json = AchromaNative.TakeString(AchromaNative.achroma_snapshot_json(_handle));
        Snapshot = JsonSerializer.Deserialize<UiSnapshotDto>(json) ?? new UiSnapshotDto();
    }

    public UiSnapshotDto Dispatch(object command)
    {
        var payload = JsonSerializer.Serialize(command);
        var json = AchromaNative.TakeString(AchromaNative.achroma_dispatch_json(_handle, payload));
        Snapshot = JsonSerializer.Deserialize<UiSnapshotDto>(json) ?? Snapshot;
        return Snapshot;
    }

    /// <summary>Returns true only when snapshot_version advanced (avoids redundant UI rebuilds).</summary>
    public bool PollJob()
    {
        var prev = Snapshot.SnapshotVersion;
        var json = AchromaNative.TakeString(AchromaNative.achroma_poll_job_json(_handle));
        var next = JsonSerializer.Deserialize<UiSnapshotDto>(json);
        if (next is not null && next.SnapshotVersion != prev)
        {
            Snapshot = next;
            return true;
        }
        return false;
    }

    public string FetchChartJson(string kind, float width, float height)
        => AchromaNative.TakeString(AchromaNative.achroma_chart_json(_handle, kind, width, height));

    public byte[] FetchScannerRgba(uint width, uint height)
        => AchromaNative.TakeBytes(AchromaNative.achroma_scanner_rgba(_handle, width, height, out var len), len);

    public byte[] FetchLoupeRgba(uint size)
        => AchromaNative.TakeBytes(AchromaNative.achroma_scanner_loupe_rgba(_handle, size, out var len), len);

    public void Dispose()
    {
        if (_handle != IntPtr.Zero)
        {
            AchromaNative.achroma_destroy(_handle);
            _handle = IntPtr.Zero;
        }
    }
}
