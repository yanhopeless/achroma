using Microsoft.UI;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.Storage.Pickers;
using Windows.UI;
using WinRT.Interop;

namespace AchromaWinUI;

public sealed partial class MainWindow : Window
{
    private readonly AchromaSession _session = new();
    private readonly MicaBackdrop _mica = new();
    private readonly DispatcherQueueTimer _pollTimer;
    private bool _updatingNav;

    public MainWindow()
    {
        InitializeComponent();
        ExtendsContentIntoTitleBar = true;
        SetTitleBar(AppTitleBar);
        SystemBackdrop = _mica;

        _pollTimer = DispatcherQueue.CreateTimer();
        _pollTimer.Interval = TimeSpan.FromMilliseconds(150);
        _pollTimer.Tick += (_, _) =>
        {
            if (_session.Snapshot.LiveJobRunning)
            {
                _session.PollJob();
                Render();
            }
        };
        _pollTimer.Start();

        Closed += (_, _) =>
        {
            _pollTimer.Stop();
            _session.Dispose();
        };

        NavView.SelectedItem = NavDisplay;
        Render();
    }

    private void Dispatch(object cmd)
    {
        _session.Dispatch(cmd);
        Render();
    }

    private void OnNeutralToggleClick(object sender, RoutedEventArgs e)
        => Dispatch(new { type = "toggle_neutral_gray_lock" });

    private void OnLocaleClick(object sender, RoutedEventArgs e)
        => Dispatch(new { type = "toggle_locale" });

    private void OnNoticeClosed(InfoBar sender, InfoBarClosedEventArgs args)
        => Dispatch(new { type = "clear_notice" });

    private void OnNavSelectionChanged(NavigationView sender, NavigationViewSelectionChangedEventArgs args)
    {
        if (_updatingNav) return;
        if (args.IsSettingsSelected)
        {
            Dispatch(new { type = "navigate", route = "settings" });
        }
        else if (args.SelectedItem is NavigationViewItem item && item.Tag is string route)
        {
            Dispatch(new { type = "navigate", route });
        }
    }

    private async Task<string?> PickOpenFileAsync(params string[] exts)
    {
        var picker = new FileOpenPicker();
        InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(this));
        foreach (var ext in exts) picker.FileTypeFilter.Add(ext);
        var file = await picker.PickSingleFileAsync();
        return file?.Path;
    }

    private async Task<string?> PickSaveFileAsync(string defaultName, string label, string ext)
    {
        var picker = new FileSavePicker { SuggestedFileName = defaultName };
        InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(this));
        picker.FileTypeChoices.Add(label, new List<string> { ext });
        var file = await picker.PickSaveFileAsync();
        return file?.Path;
    }

    private void Render()
    {
        var s = _session.Snapshot;

        // System-native Windows 11 Mica while browsing; strict zero-chroma neutral gray while measuring.
        if (s.EffectiveNeutralGray)
        {
            RootGrid.RequestedTheme = ElementTheme.Dark;
            SystemBackdrop = null;
            RootGrid.Background = new SolidColorBrush(Color.FromArgb(0xFF, 0x1C, 0x1C, 0x1C));
        }
        else
        {
            RootGrid.RequestedTheme = ElementTheme.Default;
            SystemBackdrop = _mica;
            RootGrid.Background = null;
        }

        NeutralToggle.IsChecked = s.NeutralGrayLocked;
        NeutralToggle.Content = s.NeutralGrayLocked ? s.T("mode-neutral-gray") : s.T("mode-auto-native");
        LocaleButton.Content = s.T("locale-switch");

        _updatingNav = true;
        NavDisplay.Content = s.T("nav-display");
        NavPrinter.Content = s.T("nav-printer");
        NavScanner.Content = s.T("nav-scanner");
        NavSpot.Content = s.T("nav-spot");
        NavProfiles.Content = s.T("nav-profiles");
        NavInstruments.Content = s.T("nav-instruments");
        _updatingNav = false;

        WorkflowBreadcrumb.ItemsSource = s.Route == "display"
            ? new[] { s.T("display-section-device"), s.T("display-section-target"), s.T("display-section-verify") }
            : new[] { "Achroma", s.T($"nav-{s.Route}") };

        if (!string.IsNullOrEmpty(s.Notice))
        {
            NoticeBar.Message = s.Notice;
            NoticeBar.IsOpen = true;
        }
        else
        {
            NoticeBar.IsOpen = false;
        }

        ContentHost.Children.Clear();
        switch (s.Route)
        {
            case "printer": BuildPrinterPage(s); break;
            case "scanner": BuildScannerPage(s); break;
            case "spot": BuildSpotPage(s); break;
            case "profiles": BuildProfilesPage(s); break;
            case "instruments": BuildInstrumentsPage(s); break;
            case "settings": BuildSettingsPage(s); break;
            default: BuildDisplayPage(s); break;
        }
    }

    private Border MakeCard(string title, params UIElement[] children)
    {
        var panel = new StackPanel { Spacing = 10 };
        panel.Children.Add(new TextBlock { Text = title, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, FontSize = 15 });
        foreach (var child in children) panel.Children.Add(child);
        return new Border
        {
            Padding = new Thickness(16),
            CornerRadius = new CornerRadius(8),
            BorderThickness = new Thickness(1),
            BorderBrush = (Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"],
            Background = (Brush)Application.Current.Resources["CardBackgroundFillColorDefaultBrush"],
            Child = panel
        };
    }

    private Button MakeButton(string label, bool accent, Action onClick)
    {
        var btn = new Button { Content = label };
        if (accent) btn.Style = (Style)Application.Current.Resources["AccentButtonStyle"];
        btn.Click += (_, _) => onClick();
        return btn;
    }

    private void BuildDisplayPage(UiSnapshotDto s)
    {
        var oled = new ToggleSwitch
        {
            Header = s.OledPanelGuard ? s.T("display-oled-on") : s.T("display-oled-off"),
            IsOn = s.OledPanelGuard
        };
        oled.Toggled += (_, _) => { if (oled.IsOn != s.OledPanelGuard) Dispatch(new { type = "toggle_oled_guard" }); };

        var runBtn = MakeButton(s.LiveJobRunning ? "Stop dispcal" : "Run dispcal", !s.LiveJobRunning,
            () => Dispatch(new { type = s.LiveJobRunning ? "stop_live_job" : "start_live_dispcal" }));

        ContentHost.Children.Add(MakeCard(s.T("display-section-device"),
            new TextBlock { Text = $"{s.PrimaryDisplay} · {s.ConnectedInstrument ?? "No instrument attached"}" },
            oled,
            runBtn));

        var presets = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        foreach (var (id, key) in new[] { ("srgb_d65", "display-preset-srgb"), ("display_p3", "display-preset-p3"), ("soft_proof_d50", "display-preset-softproof"), ("native", "display-preset-native") })
        {
            presets.Children.Add(MakeButton(s.T(key), s.Preset == id, () => Dispatch(new { type = "apply_display_preset", preset = id })));
        }
        ContentHost.Children.Add(MakeCard(s.T("display-section-target"),
            presets,
            new TextBlock { Text = s.DispcalCli, FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 12, IsTextSelectionEnabled = true }));

        var charts = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 14 };
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("display_cie", 340, 210), 340, 210));
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("display_trc", 340, 210), 340, 210));
        ContentHost.Children.Add(MakeCard($"CIE / VCGT ({s.SrgbCoveragePct:F1}% sRGB · {s.P3CoveragePct:F1}% P3)", charts));

        var exports = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        exports.Children.Add(MakeButton(s.T("display-action-record-history"), false, () => Dispatch(new { type = "record_calibration_snapshot" })));
        exports.Children.Add(MakeButton(s.T("display-action-export-html"), false, async () =>
        {
            var path = await PickSaveFileAsync("achroma-report", "HTML Report", ".html");
            if (path is not null) Dispatch(new { type = "export_html_report", path });
        }));
        exports.Children.Add(MakeButton(s.T("display-action-export-csv"), false, async () =>
        {
            var path = await PickSaveFileAsync("achroma-history", "CSV", ".csv");
            if (path is not null) Dispatch(new { type = "export_history_csv", path });
        }));
        exports.Children.Add(MakeButton(s.T("display-action-terminal"), s.ShowTerminalDrawer, () => Dispatch(new { type = "toggle_terminal_drawer" })));

        ContentHost.Children.Add(MakeCard(s.T("display-section-verify"),
            new TextBlock { Text = $"Mean ΔE {s.VerifyMeanDe:F2} · P95 ΔE {s.VerifyP95De:F2} · Max ΔE {s.VerifyMaxDe:F2} ({s.VerifyWorstPatch})" },
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("delta_e_heatmap", 680, 100), 680, 100),
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("history_trend", 680, 120), 680, 120),
            exports));

        if (s.ShowTerminalDrawer)
        {
            var ptyKeys = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            ptyKeys.Children.Add(MakeButton("Space", false, () => Dispatch(new { type = "send_pty_key", key = "Space" })));
            ptyKeys.Children.Add(MakeButton("7", false, () => Dispatch(new { type = "send_pty_key", key = "7" })));
            ptyKeys.Children.Add(MakeButton("Esc", false, () => Dispatch(new { type = "send_pty_key", key = "Esc" })));
            ptyKeys.Children.Add(MakeButton("Replay i1Display", false, () => Dispatch(new { type = "replay_mock", family = "i1display" })));
            ContentHost.Children.Add(MakeCard("Raw ArgyllCMS PTY Console",
                new TextBlock { Text = string.Join("\n", s.RawPtyLog), FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 11 },
                ptyKeys));
        }
    }

    private void BuildPrinterPage(UiSnapshotDto s)
    {
        var io = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        io.Children.Add(MakeButton(s.T("printer-action-save-colproj"), false, async () =>
        {
            var p = await PickSaveFileAsync("printer_job", "Achroma Project", ".colproj");
            if (p is not null) Dispatch(new { type = "export_col_proj", path = p });
        }));
        io.Children.Add(MakeButton(s.T("printer-action-open-colproj"), false, async () =>
        {
            var p = await PickOpenFileAsync(".colproj", ".zip");
            if (p is not null) Dispatch(new { type = "import_col_proj", path = p });
        }));
        io.Children.Add(MakeButton(s.T("printer-action-export-tiff"), true, async () =>
        {
            var p = await PickSaveFileAsync("chart_untagged16", "16-bit TIFF", ".tif");
            if (p is not null) Dispatch(new { type = "export_untagged_chart_tiff", path = p });
        }));
        ContentHost.Children.Add(MakeCard(s.T("printer-section-chart"),
            new TextBlock { Text = $"{s.PrinterProjectName} · {s.PrinterColorSpace} · {s.PrinterTotalPatches} patches · {s.PrinterPages} pages" },
            io));

        var stripBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        stripBtns.Children.Add(MakeButton(s.T("printer-action-next-row"), true, () => Dispatch(new { type = "printer_simulate_strip_pass" })));
        stripBtns.Children.Add(MakeButton(s.T("printer-action-sim-speed-err"), false, () => Dispatch(new { type = "printer_simulate_strip_speed_error" })));
        stripBtns.Children.Add(MakeButton(s.T("printer-action-white-tile"), false, () => Dispatch(new { type = "printer_calibrate_white_tile" })));
        stripBtns.Children.Add(MakeButton("Run chartread", false, () => Dispatch(new { type = "start_live_chartread" })));
        ContentHost.Children.Add(MakeCard(s.T("printer-section-strips"),
            new TextBlock { Text = $"Active Row {s.PrinterActiveRowLabel} ({s.PrinterCompletedRows}/{s.PrinterRowsPerPage}) · {s.PrinterChartreadCli}" },
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("printer_strips", 680, 200), 680, 200),
            stripBtns));
    }

    private void BuildScannerPage(UiSnapshotDto s)
    {
        const int stageW = 560, stageH = 340;
        var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        row.Children.Add(MakeButton(s.T("scanner-action-import-tiff"), true, async () =>
        {
            var p = await PickOpenFileAsync(".tif", ".tiff");
            if (p is not null) Dispatch(new { type = "import_scanner_tiff", path = p });
        }));
        foreach (var (lbl, k) in new[] { ("IT8.7/2", "it8_7_2"), ("IT8.7/1", "it8_7_1"), ("ColorChecker 24", "cc24"), ("ColorChecker SG", "ccsg") })
        {
            row.Children.Add(MakeButton(lbl, false, () => Dispatch(new { type = "set_scanner_target", kind = k })));
        }
        row.Children.Add(MakeButton(s.T("scanner-action-reset-view"), false, () => Dispatch(new { type = "scanner_reset_view" })));

        var stage = new Grid { Width = stageW, Height = stageH };
        var bmp = DrawListRenderer.RgbaToBitmap(_session.FetchScannerRgba(stageW, stageH), stageW, stageH);
        if (bmp is not null) stage.Children.Add(new Image { Source = bmp, Width = stageW, Height = stageH });
        stage.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("scanner_overlay", stageW, stageH), stageW, stageH));
        stage.PointerPressed += (_, e) =>
        {
            var pt = e.GetCurrentPoint(stage).Position;
            var u = (float)Math.Clamp(pt.X / stageW, 0, 1);
            var v = (float)Math.Clamp(pt.Y / stageH, 0, 1);
            var best = 0;
            var bestD = float.MaxValue;
            for (var i = 0; i < s.ScannerCornersNorm.Length; i++)
            {
                var dx = s.ScannerCornersNorm[i][0] - u;
                var dy = s.ScannerCornersNorm[i][1] - v;
                var d = MathF.Sqrt(dx * dx + dy * dy);
                if (d < bestD) { bestD = d; best = i; }
            }
            Dispatch(new { type = "scanner_move_corner", index = best, u, v, dragging = false });
        };

        var loupePanel = new StackPanel { Spacing = 8 };
        var cRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6 };
        var names = new[] { "TL", "TR", "BR", "BL" };
        for (var i = 0; i < 4; i++)
        {
            var idx = i;
            cRow.Children.Add(MakeButton(names[i], s.ScannerActiveCorner == idx, () => Dispatch(new { type = "scanner_select_corner", index = idx })));
        }
        loupePanel.Children.Add(cRow);
        var loupeBmp = DrawListRenderer.RgbaToBitmap(_session.FetchLoupeRgba(148), 148, 148);
        if (loupeBmp is not null)
        {
            loupePanel.Children.Add(new TextBlock { Text = s.T("scanner-loupe-title"), FontSize = 12 });
            loupePanel.Children.Add(new Image { Source = loupeBmp, Width = 148, Height = 148 });
        }

        var split = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 16 };
        split.Children.Add(stage);
        split.Children.Add(loupePanel);

        ContentHost.Children.Add(MakeCard(s.T("scanner-section-target"),
            new TextBlock { Text = $"{s.ScannerImageLabel} · {s.ScannerImageWidth}×{s.ScannerImageHeight} {s.ScannerImageBpp}-bit · {s.ScannerTargetCht}" },
            row,
            split));
    }

    private void BuildSpotPage(UiSnapshotDto s)
    {
        var lum = s.SpotXyz.Length > 1 ? s.SpotXyz[1] : 0;
        var de = s.SpotDeltaERef.HasValue ? $"{s.SpotDeltaERef.Value:F2}" : "—";
        var btns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        btns.Children.Add(MakeButton(s.T("spot-action-measure"), true, () => Dispatch(new { type = "spot_simulate_reading" })));
        btns.Children.Add(MakeButton(s.T("spot-action-set-ref"), false, () => Dispatch(new { type = "spot_set_reference" })));
        btns.Children.Add(MakeButton(s.SpotAmbientMode ? s.T("spot-mode-ambient") : s.T("spot-mode-emissive"), false, () => Dispatch(new { type = "spot_toggle_ambient" })));
        btns.Children.Add(MakeButton("Run spotread", false, () => Dispatch(new { type = "start_live_spotread" })));

        ContentHost.Children.Add(MakeCard(s.T("spot-section-live"),
            new TextBlock { Text = $"{lum:F1} cd/m² · {s.SpotCctK:F0} K · ΔE2000 {de}", FontSize = 16 },
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("spot_spd", 680, 170), 680, 170),
            btns));
    }

    private void BuildProfilesPage(UiSnapshotDto s)
    {
        var btns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        btns.Children.Add(MakeButton(s.T("profiles-action-import"), true, async () =>
        {
            var p = await PickOpenFileAsync(".icc", ".icm");
            if (p is not null) Dispatch(new { type = "import_profile", path = p });
        }));
        btns.Children.Add(MakeButton(s.T("profiles-action-compare-p3"), false, () => Dispatch(new { type = "set_compare_builtin_p3" })));
        btns.Children.Add(MakeButton(s.T("profiles-action-compare-srgb"), false, () => Dispatch(new { type = "set_compare_builtin_srgb" })));
        btns.Children.Add(MakeButton(s.T("profiles-action-clear-compare"), false, () => Dispatch(new { type = "clear_compare_profile" })));

        var charts = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 14 };
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("profile_dual_cie", 340, 220), 340, 220));
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("profile_trc", 340, 220), 340, 220));

        ContentHost.Children.Add(MakeCard(s.T("profiles-section-inspector"),
            new TextBlock { Text = $"{s.ProfileSelectedLabel} · {s.ProfileClass}/{s.ProfileColorSpace} · {s.ProfileSizeBytes} B · VCGT {(s.ProfileHasVcgt ? "Yes" : "No")}" },
            btns,
            charts));

        ContentHost.Children.Add(MakeCard(s.T("profiles-section-deploy"),
            new TextBlock { Text = $"{s.DeployPlan.BackendLabel} · {s.DeployPlan.Notes}" },
            new TextBlock { Text = s.DeployPlan.ApplyCommandPreview, FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 12 },
            MakeButton(s.T("profiles-deploy-action"), true, () => Dispatch(new { type = "deploy_selected_profile" }))));
    }

    private void BuildInstrumentsPage(UiSnapshotDto s)
    {
        var rtBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        rtBtns.Children.Add(MakeButton("Download Official 3.5.0", !s.ArgyllReady, () => Dispatch(new { type = "download_official_argyll" })));
        rtBtns.Children.Add(MakeButton("Import .zip/.tgz", false, async () =>
        {
            var p = await PickOpenFileAsync(".zip", ".tgz", ".gz");
            if (p is not null) Dispatch(new { type = "import_argyll_archive", path = p });
        }));
        rtBtns.Children.Add(MakeButton(s.T("action-rescan"), false, () => Dispatch(new { type = "rescan_environment" })));
        ContentHost.Children.Add(MakeCard(s.T("instruments-section-runtime"),
            new TextBlock { Text = s.ArgyllStatus, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold },
            new TextBlock { Text = s.ArgyllManifestSummary, FontSize = 12 },
            rtBtns));

        var wBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        wBtns.Children.Add(MakeButton(s.WirelessRunning ? s.T("wireless-stop") : s.T("wireless-start"), !s.WirelessRunning,
            () => Dispatch(new { type = s.WirelessRunning ? "stop_wireless_server" : "start_wireless_server" })));
        if (s.WirelessRunning)
        {
            wBtns.Children.Add(MakeButton(s.T("wireless-patch-white"), false, () => Dispatch(new { type = "set_wireless_patch_color", r = 1.0f, g = 1.0f, b = 1.0f })));
            wBtns.Children.Add(MakeButton(s.T("wireless-patch-gray"), false, () => Dispatch(new { type = "set_wireless_patch_color", r = 0.5f, g = 0.5f, b = 0.5f })));
            wBtns.Children.Add(MakeButton(s.T("wireless-patch-red"), false, () => Dispatch(new { type = "set_wireless_patch_color", r = 1.0f, g = 0.0f, b = 0.0f })));
        }
        ContentHost.Children.Add(MakeCard(s.T("instruments-section-wireless"),
            new TextBlock { Text = s.WirelessRunning ? $"{s.WirelessLanUrl} · Seq #{s.WirelessSequence}" : s.T("wireless-stopped") },
            wBtns));
    }

    private void BuildSettingsPage(UiSnapshotDto s)
    {
        var vcgt = new ToggleSwitch { Header = "Windows Tray VCGT Guard", IsOn = s.VcgtTrayGuardActive };
        vcgt.Toggled += (_, _) => { if (vcgt.IsOn != s.VcgtTrayGuardActive) Dispatch(new { type = "toggle_vcgt_guard" }); };
        ContentHost.Children.Add(MakeCard(s.T("settings-title"), vcgt));
    }
}
