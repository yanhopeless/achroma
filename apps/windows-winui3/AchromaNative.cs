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

public sealed class DeployPlanDto
{
    [JsonPropertyName("backend_label")] public string BackendLabel { get; set; } = "";
    [JsonPropertyName("apply_command_preview")] public string ApplyCommandPreview { get; set; } = "";
    [JsonPropertyName("bypass_command_preview")] public string BypassCommandPreview { get; set; } = "";
    [JsonPropertyName("notes")] public string Notes { get; set; } = "";
}

public sealed class UiSnapshotDto
{
    [JsonPropertyName("route")] public string Route { get; set; } = "display";
    [JsonPropertyName("locale")] public string Locale { get; set; } = "zh-CN";
    [JsonPropertyName("neutral_gray_locked")] public bool NeutralGrayLocked { get; set; }
    [JsonPropertyName("effective_neutral_gray")] public bool EffectiveNeutralGray { get; set; }
    [JsonPropertyName("oled_panel_guard")] public bool OledPanelGuard { get; set; }
    [JsonPropertyName("cie_use_uv_1976")] public bool CieUseUv1976 { get; set; }
    [JsonPropertyName("vcgt_tray_guard_active")] public bool VcgtTrayGuardActive { get; set; }
    [JsonPropertyName("show_terminal_drawer")] public bool ShowTerminalDrawer { get; set; }
    [JsonPropertyName("live_job_running")] public bool LiveJobRunning { get; set; }
    [JsonPropertyName("notice")] public string? Notice { get; set; }
    [JsonPropertyName("preset")] public string Preset { get; set; } = "srgb_d65";
    [JsonPropertyName("dispcal_cli")] public string DispcalCli { get; set; } = "";
    [JsonPropertyName("primary_display")] public string PrimaryDisplay { get; set; } = "";
    [JsonPropertyName("connected_instrument")] public string? ConnectedInstrument { get; set; }
    [JsonPropertyName("argyll_status")] public string ArgyllStatus { get; set; } = "";
    [JsonPropertyName("argyll_ready")] public bool ArgyllReady { get; set; }
    [JsonPropertyName("argyll_manifest_summary")] public string ArgyllManifestSummary { get; set; } = "";
    [JsonPropertyName("srgb_coverage_pct")] public double SrgbCoveragePct { get; set; }
    [JsonPropertyName("p3_coverage_pct")] public double P3CoveragePct { get; set; }
    [JsonPropertyName("adobe_rgb_coverage_pct")] public double AdobeRgbCoveragePct { get; set; }
    [JsonPropertyName("verify_mean_de")] public double VerifyMeanDe { get; set; }
    [JsonPropertyName("verify_p95_de")] public double VerifyP95De { get; set; }
    [JsonPropertyName("verify_max_de")] public double VerifyMaxDe { get; set; }
    [JsonPropertyName("verify_worst_patch")] public string VerifyWorstPatch { get; set; } = "";
    [JsonPropertyName("verify_passed")] public bool VerifyPassed { get; set; }
    [JsonPropertyName("printer_project_name")] public string PrinterProjectName { get; set; } = "";
    [JsonPropertyName("printer_color_space")] public string PrinterColorSpace { get; set; } = "Rgb";
    [JsonPropertyName("printer_total_patches")] public uint PrinterTotalPatches { get; set; }
    [JsonPropertyName("printer_pages")] public uint PrinterPages { get; set; }
    [JsonPropertyName("printer_rows_per_page")] public uint PrinterRowsPerPage { get; set; }
    [JsonPropertyName("printer_completed_rows")] public uint PrinterCompletedRows { get; set; }
    [JsonPropertyName("printer_active_row_label")] public string PrinterActiveRowLabel { get; set; } = "A";
    [JsonPropertyName("printer_chartread_cli")] public string PrinterChartreadCli { get; set; } = "";
    [JsonPropertyName("scanner_target_cht")] public string ScannerTargetCht { get; set; } = "";
    [JsonPropertyName("scanner_image_label")] public string ScannerImageLabel { get; set; } = "";
    [JsonPropertyName("scanner_image_width")] public uint ScannerImageWidth { get; set; }
    [JsonPropertyName("scanner_image_height")] public uint ScannerImageHeight { get; set; }
    [JsonPropertyName("scanner_image_bpp")] public byte ScannerImageBpp { get; set; }
    [JsonPropertyName("scanner_corners_norm")] public float[][] ScannerCornersNorm { get; set; } = Array.Empty<float[]>();
    [JsonPropertyName("scanner_active_corner")] public int? ScannerActiveCorner { get; set; }
    [JsonPropertyName("spot_ambient_mode")] public bool SpotAmbientMode { get; set; }
    [JsonPropertyName("spot_xyz")] public double[] SpotXyz { get; set; } = Array.Empty<double>();
    [JsonPropertyName("spot_lab")] public double[] SpotLab { get; set; } = Array.Empty<double>();
    [JsonPropertyName("spot_cct_k")] public double SpotCctK { get; set; }
    [JsonPropertyName("spot_delta_e_ref")] public double? SpotDeltaERef { get; set; }
    [JsonPropertyName("profile_selected_label")] public string ProfileSelectedLabel { get; set; } = "";
    [JsonPropertyName("profile_class")] public string ProfileClass { get; set; } = "";
    [JsonPropertyName("profile_color_space")] public string ProfileColorSpace { get; set; } = "";
    [JsonPropertyName("profile_size_bytes")] public int ProfileSizeBytes { get; set; }
    [JsonPropertyName("profile_has_vcgt")] public bool ProfileHasVcgt { get; set; }
    [JsonPropertyName("profile_has_mhc2")] public bool ProfileHasMhc2 { get; set; }
    [JsonPropertyName("deploy_plan")] public DeployPlanDto DeployPlan { get; set; } = new();
    [JsonPropertyName("wireless_running")] public bool WirelessRunning { get; set; }
    [JsonPropertyName("wireless_lan_url")] public string WirelessLanUrl { get; set; } = "";
    [JsonPropertyName("wireless_sequence")] public ulong WirelessSequence { get; set; }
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

    public UiSnapshotDto PollJob()
    {
        var json = AchromaNative.TakeString(AchromaNative.achroma_poll_job_json(_handle));
        Snapshot = JsonSerializer.Deserialize<UiSnapshotDto>(json) ?? Snapshot;
        return Snapshot;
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
