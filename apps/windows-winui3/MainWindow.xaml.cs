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
    private string _lastRoute = "";
    private int? _draggingCorner;

    public MainWindow()
    {
        InitializeComponent();
        ExtendsContentIntoTitleBar = true;
        SetTitleBar(TitleDragRegion);
        SystemBackdrop = _mica;

        _pollTimer = DispatcherQueue.CreateTimer();
        _pollTimer.Interval = TimeSpan.FromMilliseconds(150);
        _pollTimer.Tick += (_, _) =>
        {
            if ((_session.Snapshot.LiveJobRunning || _session.Snapshot.InstallingArgyll) && _session.PollJob())
            {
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

    private async Task<string?> PickFolderAsync()
    {
        var picker = new FolderPicker();
        InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(this));
        picker.FileTypeFilter.Add("*");
        var folder = await picker.PickSingleFolderAsync();
        return folder?.Path;
    }

    private async Task<string?> PickSaveFileAsync(string defaultName, string label, string ext)
    {
        var picker = new FileSavePicker { SuggestedFileName = defaultName };
        InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(this));
        picker.FileTypeChoices.Add(label, new List<string> { ext });
        var file = await picker.PickSaveFileAsync();
        return file?.Path;
    }

    private async Task ShowTuningHudAsync(UiSnapshotDto s)
    {
        var body = new StackPanel { Spacing = 10, MinWidth = 380 };
        body.Children.Add(new TextBlock
        {
            Text = $"{s.T("hud-luminance")}: {s.TuningLuminanceNits:F1} cd/m²  ·  {s.T("hud-cct")}: {s.TuningCctK:F0} K  ·  {s.T("hud-de")}: {s.TuningDeltaE:F2}",
            FontWeight = Microsoft.UI.Text.FontWeights.SemiBold
        });
        foreach (var (ch, pct) in new[] { ("R", s.TuningRPct), ("G", s.TuningGPct), ("B", s.TuningBPct) })
        {
            body.Children.Add(new TextBlock { Text = $"{ch}: {pct:+0.0;-0.0;0.0}%" });
            body.Children.Add(new ProgressBar { Minimum = -5, Maximum = 5, Value = Math.Clamp(pct, -5, 5) });
        }
        var ptyRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        ptyRow.Children.Add(MakeButton(s.T("pty-key-space"), true, () => Dispatch(new { type = "send_pty_key", key = "Space" })));
        ptyRow.Children.Add(MakeButton(s.T("pty-key-continue"), false, () => Dispatch(new { type = "send_pty_key", key = "7" })));
        ptyRow.Children.Add(MakeButton(s.T("pty-key-esc"), false, () => Dispatch(new { type = "send_pty_key", key = "Esc" })));
        body.Children.Add(ptyRow);

        var dlg = new ContentDialog
        {
            Title = s.T("hud-title"),
            Content = body,
            CloseButtonText = s.T("action-close"),
            XamlRoot = RootGrid.XamlRoot,
            RequestedTheme = ElementTheme.Dark
        };
        await dlg.ShowAsync();
    }

    private void Render()
    {
        var s = _session.Snapshot;

        // Preserve vertical scroll offset unless switching routes
        var routeChanged = _lastRoute != s.Route;
        var savedOffset = routeChanged ? 0.0 : MainScroller.VerticalOffset;
        _lastRoute = s.Route;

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

        if (savedOffset > 0.0)
        {
            DispatcherQueue.TryEnqueue(() => MainScroller.ChangeView(null, savedOffset, null, true));
        }
    }

    private Border MakeCard(UiSnapshotDto s, string title, params UIElement[] children)
    {
        var panel = new StackPanel { Spacing = 10 };
        panel.Children.Add(new TextBlock { Text = title, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, FontSize = 15 });
        foreach (var child in children) panel.Children.Add(child);

        var bg = s.EffectiveNeutralGray
            ? new SolidColorBrush(Color.FromArgb(0xFF, 0x26, 0x26, 0x26))
            : (Brush)Application.Current.Resources["CardBackgroundFillColorDefaultBrush"];
        var stroke = s.EffectiveNeutralGray
            ? new SolidColorBrush(Color.FromArgb(0xFF, 0x3D, 0x3D, 0x3D))
            : (Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"];

        return new Border
        {
            Padding = new Thickness(16),
            CornerRadius = new CornerRadius(8),
            BorderThickness = new Thickness(1),
            BorderBrush = stroke,
            Background = bg,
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

    private Button MakeAsyncButton(string label, bool accent, Func<Task> onClick)
    {
        var btn = new Button { Content = label };
        if (accent) btn.Style = (Style)Application.Current.Resources["AccentButtonStyle"];
        btn.Click += async (_, _) =>
        {
            try { await onClick(); }
            catch (Exception ex)
            {
                NoticeBar.Message = ex.Message;
                NoticeBar.IsOpen = true;
            }
        };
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

        var topRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
        if (s.Displays.Count > 1)
        {
            var combo = new ComboBox { Header = s.T("display-select-monitor"), MinWidth = 220 };
            foreach (var d in s.Displays) combo.Items.Add($"{d.ModelName} ({d.Connector})");
            combo.SelectedIndex = Math.Clamp(s.SelectedDisplayIndex, 0, s.Displays.Count - 1);
            combo.SelectionChanged += (_, _) =>
            {
                if (combo.SelectedIndex >= 0 && combo.SelectedIndex != s.SelectedDisplayIndex)
                    Dispatch(new { type = "select_display", index = combo.SelectedIndex });
            };
            topRow.Children.Add(combo);
        }
        topRow.Children.Add(MakeAsyncButton(s.T("display-action-hud"), false, () => ShowTuningHudAsync(s)));

        ContentHost.Children.Add(MakeCard(s, s.T("display-section-device"),
            new TextBlock { Text = $"{s.PrimaryDisplay} · {s.ConnectedInstrument ?? s.T("status-no-instrument")}" },
            topRow,
            oled));

        // Closed-loop 4-step pipeline
        var pipeRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        pipeRow.Children.Add(MakeButton(s.T("display-step-dispcal"), !s.LiveJobRunning, () => Dispatch(new { type = "start_live_dispcal" })));
        pipeRow.Children.Add(MakeButton(s.T("display-step-dispread"), false, () => Dispatch(new { type = "start_live_dispread" })));
        pipeRow.Children.Add(MakeButton(s.T("display-step-colprof"), false, () => Dispatch(new { type = "start_live_display_colprof" })));
        pipeRow.Children.Add(MakeButton(s.T("display-step-profcheck"), false, () => Dispatch(new { type = "start_live_display_profcheck" })));
        if (s.LiveJobRunning)
        {
            pipeRow.Children.Add(MakeButton(s.T("display-step-stop"), false, () => Dispatch(new { type = "stop_live_job" })));
        }
        var pipeStatus = s.ActivePrompt
            ?? (s.PatchProgressCurrent.HasValue && s.PatchProgressTotal.HasValue
                ? $"Patch {s.PatchProgressCurrent}/{s.PatchProgressTotal}"
                : s.ActiveJobDir ?? s.DispcalCli);
        ContentHost.Children.Add(MakeCard(s, s.T("display-section-pipeline"),
            pipeRow,
            new TextBlock { Text = pipeStatus, FontSize = 12, IsTextSelectionEnabled = true }));

        // Presets + custom white point / luminance / curve / quality + CCSS/CCMX
        var presets = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        foreach (var (id, key) in new[] { ("srgb_d65", "display-preset-srgb"), ("display_p3", "display-preset-p3"), ("soft_proof_d50", "display-preset-softproof"), ("native", "display-preset-native") })
        {
            presets.Children.Add(MakeButton(s.T(key), s.Preset == id, () => Dispatch(new { type = "apply_display_preset", preset = id })));
        }
        var customRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        foreach (var (lbl, k) in new (string, uint?)[] { ("5000K", 5000u), ("5800K", 5800u), ("6500K", 6500u), ("Native", null) })
        {
            customRow.Children.Add(MakeButton(lbl, s.DisplayWhitePointK == k, () => Dispatch(new { type = "set_display_white_point", kelvin = k })));
        }
        foreach (var (lbl, nits) in new (string, float?)[] { ("90", 90f), ("120", 120f), ("160", 160f), ("Native", null) })
        {
            var act = (s.DisplayLuminanceNits.HasValue && nits.HasValue && MathF.Abs(s.DisplayLuminanceNits.Value - nits.Value) < 1f)
                || (!s.DisplayLuminanceNits.HasValue && !nits.HasValue);
            customRow.Children.Add(MakeButton(nits.HasValue ? $"{lbl} nits" : lbl, act, () => Dispatch(new { type = "set_display_luminance", nits })));
        }
        var curveRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        foreach (var (lbl, code) in new[] { ("2.2", "gamma22"), ("sRGB", "srgb"), ("L*", "lstar"), ("BT.1886", "bt1886"), ("Native", "native") })
        {
            curveRow.Children.Add(MakeButton(lbl, s.DisplayToneCurve == code, () => Dispatch(new { type = "set_display_tone_curve", curve = code })));
        }
        foreach (var (key, code) in new[] { ("display-quality-low", "low"), ("display-quality-medium", "medium"), ("display-quality-high", "high") })
        {
            curveRow.Children.Add(MakeButton(s.T(key), s.DisplayQuality == code, () => Dispatch(new { type = "set_display_quality", quality = code })));
        }
        var ccssRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        ccssRow.Children.Add(MakeAsyncButton(s.T("display-ccss-import"), false, async () =>
        {
            var p = await PickOpenFileAsync(".ccss", ".ccmx");
            if (p is not null) Dispatch(new { type = "import_display_ccss", path = p });
        }));
        ccssRow.Children.Add(MakeButton(s.T("display-ccmx-wizard"), false, () => Dispatch(new { type = "generate_ccmx_wizard" })));
        if (s.DisplayCcssPath is not null)
        {
            ccssRow.Children.Add(MakeButton(s.T("display-ccss-clear"), false, () => Dispatch(new { type = "clear_display_ccss" })));
        }
        ContentHost.Children.Add(MakeCard(s, s.T("display-section-target"),
            presets,
            customRow,
            curveRow,
            ccssRow,
            new TextBlock { Text = s.DisplayCcmxSummary ?? s.DisplayCcssPath ?? s.DispcalCli, FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 12, IsTextSelectionEnabled = true }));

        var charts = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 14 };
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("display_cie", 340, 210), 340, 210));
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("display_trc", 340, 210), 340, 210));
        ContentHost.Children.Add(MakeCard(s, $"CIE / VCGT ({s.SrgbCoveragePct:F1}% sRGB · {s.P3CoveragePct:F1}% P3 · {s.AdobeRgbCoveragePct:F1}% Adobe RGB)", charts));

        var exports = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        exports.Children.Add(MakeButton(s.T("display-action-record-history"), false, () => Dispatch(new { type = "record_calibration_snapshot" })));
        exports.Children.Add(MakeAsyncButton(s.T("display-action-export-html"), false, async () =>
        {
            var path = await PickSaveFileAsync("achroma-report", "HTML Report", ".html");
            if (path is not null) Dispatch(new { type = "export_html_report", path });
        }));
        exports.Children.Add(MakeAsyncButton(s.T("display-action-export-csv"), false, async () =>
        {
            var path = await PickSaveFileAsync("achroma-history", "CSV", ".csv");
            if (path is not null) Dispatch(new { type = "export_history_csv", path });
        }));
        exports.Children.Add(MakeButton(s.CieUseUv1976 ? "CIE 1976 u'v'" : "CIE 1931 xy", false, () => Dispatch(new { type = "toggle_cie_mode" })));
        exports.Children.Add(MakeButton(s.T("display-action-terminal"), s.ShowTerminalDrawer, () => Dispatch(new { type = "toggle_terminal_drawer" })));

        ContentHost.Children.Add(MakeCard(s, s.T("display-section-verify"),
            new TextBlock { Text = $"ΔE2000 {s.VerifyMeanDe:F2} · P95 {s.VerifyP95De:F2} · Max {s.VerifyMaxDe:F2} ({s.VerifyWorstPatch}) · {(s.VerifyPassed ? s.T("verify-pass") : s.T("verify-fail"))}" },
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("delta_e_heatmap", 680, 100), 680, 100),
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("history_trend", 680, 120), 680, 120),
            exports));

        if (s.HistoryEntries.Count > 0)
        {
            var histPanel = new StackPanel { Spacing = 4 };
            foreach (var h in s.HistoryEntries.AsEnumerable().Reverse().Take(6))
            {
                histPanel.Children.Add(new TextBlock
                {
                    Text = $"{h.TimestampUtc} · {h.WhitePointCctK:F0} K · {h.LuminanceNits:F1} cd/m² · ΔE {h.MeanDe2000:F2} / {h.MaxDe2000:F2}",
                    FontSize = 12
                });
            }
            ContentHost.Children.Add(MakeCard(s, s.T("display-section-history"), histPanel));
        }

        if (s.ShowTerminalDrawer)
        {
            var ptyKeys = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            ptyKeys.Children.Add(MakeButton(s.T("pty-key-space"), false, () => Dispatch(new { type = "send_pty_key", key = "Space" })));
            ptyKeys.Children.Add(MakeButton(s.T("pty-key-continue"), false, () => Dispatch(new { type = "send_pty_key", key = "7" })));
            ptyKeys.Children.Add(MakeButton(s.T("pty-key-esc"), false, () => Dispatch(new { type = "send_pty_key", key = "Esc" })));
            ptyKeys.Children.Add(MakeButton(s.T("pty-replay-i1d"), false, () => Dispatch(new { type = "replay_mock", family = "i1display" })));
            ptyKeys.Children.Add(MakeButton(s.T("pty-replay-i1p"), false, () => Dispatch(new { type = "replay_mock", family = "i1pro" })));
            ptyKeys.Children.Add(MakeButton(s.T("pty-replay-spyder"), false, () => Dispatch(new { type = "replay_mock", family = "spyder" })));
            ptyKeys.Children.Add(MakeButton(s.T("pty-replay-munki"), false, () => Dispatch(new { type = "replay_mock", family = "colormunki" })));
            ContentHost.Children.Add(MakeCard(s, s.T("display-section-terminal"),
                new TextBlock { Text = string.Join("\n", s.RawPtyLog), FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 11, IsTextSelectionEnabled = true },
                ptyKeys));
        }
    }

    private void BuildPrinterPage(UiSnapshotDto s)
    {
        var nameBox = new TextBox { Text = s.PrinterProjectName, MinWidth = 300 };
        var nameRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        nameRow.Children.Add(nameBox);
        nameRow.Children.Add(MakeButton("OK", false, () => Dispatch(new { type = "set_printer_project_name", name = nameBox.Text })));

        var optRow1 = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        foreach (var (lbl, sp) in new[] { ("RGB", "rgb"), ("CMYK", "cmyk"), ("Grayscale", "gray") })
        {
            optRow1.Children.Add(MakeButton(lbl, s.PrinterColorSpace.Equals(sp, StringComparison.OrdinalIgnoreCase),
                () => Dispatch(new { type = "set_printer_color_space", space = sp })));
        }
        foreach (var paper in new[] { "A4", "Letter", "A3" })
        {
            optRow1.Children.Add(MakeButton(paper, s.PrinterPaperSize == paper,
                () => Dispatch(new { type = "set_printer_paper_size", paper })));
        }
        foreach (var (lbl, inst) in new[] { ("i1Pro", "i1"), ("ColorMunki", "CM"), ("SpyderPrint", "SP") })
        {
            optRow1.Children.Add(MakeButton(lbl, s.PrinterInstrumentCode == inst,
                () => Dispatch(new { type = "set_printer_instrument", instrument = inst })));
        }

        var optRow2 = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        foreach (var n in new uint[] { 210, 480, 960 })
        {
            optRow2.Children.Add(MakeButton($"{n}", s.PrinterTotalPatches == n,
                () => Dispatch(new { type = "set_printer_patch_count", count = n })));
        }
        foreach (var illum in new[] { "D50", "D65" })
        {
            optRow2.Children.Add(MakeButton(illum, s.PrinterIlluminant == illum,
                () => Dispatch(new { type = "set_printer_illuminant", illuminant = illum })));
        }
        var fwaToggle = new ToggleSwitch { Header = s.T("printer-fwa-toggle"), IsOn = s.PrinterFwa };
        fwaToggle.Toggled += (_, _) => { if (fwaToggle.IsOn != s.PrinterFwa) Dispatch(new { type = "set_printer_fwa", enabled = fwaToggle.IsOn }); };

        var io = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        io.Children.Add(MakeAsyncButton(s.T("printer-action-save-proj"), false, async () =>
        {
            var p = await PickSaveFileAsync(s.PrinterProjectName, "Achroma Project", ".colproj");
            if (p is not null) Dispatch(new { type = "export_col_proj", path = p });
        }));
        io.Children.Add(MakeAsyncButton(s.T("printer-action-open-proj"), false, async () =>
        {
            var p = await PickOpenFileAsync(".colproj", ".zip");
            if (p is not null) Dispatch(new { type = "import_col_proj", path = p });
        }));
        io.Children.Add(MakeAsyncButton(s.T("printer-action-export-tiff"), true, async () =>
        {
            var p = await PickSaveFileAsync("chart_untagged16", "16-bit TIFF", ".tif");
            if (p is not null) Dispatch(new { type = "export_untagged_chart_tiff", path = p });
        }));
        ContentHost.Children.Add(MakeCard(s, s.T("printer-section-chart"),
            nameRow,
            new TextBlock { Text = $"{s.PrinterPaperSize} · {s.PrinterColorSpace} · {s.PrinterTotalPatches} patches · {s.PrinterPages}p ({s.PrinterRowsPerPage}×{s.PrinterColsPerRow})" },
            optRow1,
            optRow2,
            fwaToggle,
            io));

        var pipe = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        pipe.Children.Add(MakeButton(s.T("printer-step-targen"), false, () => Dispatch(new { type = "start_live_printer_targen" })));
        pipe.Children.Add(MakeButton(s.T("printer-step-printtarg"), false, () => Dispatch(new { type = "start_live_printer_printtarg" })));
        pipe.Children.Add(MakeButton(s.T("printer-step-chartread"), false, () => Dispatch(new { type = "start_live_chartread" })));
        pipe.Children.Add(MakeButton(s.T("printer-step-colprof"), false, () => Dispatch(new { type = "start_live_printer_colprof" })));
        ContentHost.Children.Add(MakeCard(s, s.T("printer-section-pipeline"),
            pipe,
            new TextBlock { Text = $"{s.PrinterTargenCli}\n{s.PrinterPrinttargCli}\n{s.PrinterColprofCli}", FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 11 }));

        var stripBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        stripBtns.Children.Add(MakeButton(s.T("printer-action-scan-ok"), true, () => Dispatch(new { type = "printer_simulate_strip_pass" })));
        stripBtns.Children.Add(MakeButton(s.T("printer-action-scan-err"), false, () => Dispatch(new { type = "printer_simulate_strip_speed_error" })));
        stripBtns.Children.Add(MakeButton(s.T("printer-action-white-tile"), false, () => Dispatch(new { type = "printer_calibrate_white_tile" })));
        ContentHost.Children.Add(MakeCard(s, s.T("printer-section-workbench"),
            new TextBlock { Text = $"Row {s.PrinterActiveRowLabel} ({s.PrinterCompletedRows}/{s.PrinterRowsPerPage}) · {s.PrinterStatusNote ?? s.PrinterChartreadCli}" },
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("printer_strips", 680, 200), 680, 200),
            stripBtns));
    }

    private void BuildScannerPage(UiSnapshotDto s)
    {
        const int stageW = 560, stageH = 340;
        var row1 = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        row1.Children.Add(MakeAsyncButton(s.T("scanner-action-import-tiff"), true, async () =>
        {
            var p = await PickOpenFileAsync(".tif", ".tiff");
            if (p is not null) Dispatch(new { type = "import_scanner_tiff", path = p });
        }));
        row1.Children.Add(MakeAsyncButton(s.T("scanner-action-import-ref"), false, async () =>
        {
            var p = await PickOpenFileAsync(".txt", ".cie", ".it8");
            if (p is not null) Dispatch(new { type = "set_scanner_ref_path", path = p });
        }));
        foreach (var (lbl, k) in new[] { ("IT8.7/2", "it8_7_2"), ("IT8.7/1", "it8_7_1"), ("ColorChecker 24", "cc24"), ("ColorChecker SG", "ccsg") })
        {
            row1.Children.Add(MakeButton(lbl, false, () => Dispatch(new { type = "set_scanner_target", kind = k })));
        }

        var row2 = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        row2.Children.Add(MakeButton(s.T("scanner-zoom-in"), false, () => Dispatch(new { type = "scanner_zoom_by", factor = 1.25f })));
        row2.Children.Add(MakeButton(s.T("scanner-zoom-out"), false, () => Dispatch(new { type = "scanner_zoom_by", factor = 0.8f })));
        row2.Children.Add(MakeButton(s.T("scanner-margin-down"), false, () => Dispatch(new { type = "adjust_scanner_shrink", delta = -0.05f })));
        row2.Children.Add(MakeButton(s.T("scanner-margin-up"), false, () => Dispatch(new { type = "adjust_scanner_shrink", delta = 0.05f })));
        row2.Children.Add(MakeButton(s.T("scanner-action-reset-view"), false, () => Dispatch(new { type = "scanner_reset_view" })));
        row2.Children.Add(MakeButton(s.T("scanner-step-scanin"), false, () => Dispatch(new { type = "start_live_scanner_scanin" })));
        row2.Children.Add(MakeButton(s.T("scanner-step-colprof"), false, () => Dispatch(new { type = "start_live_scanner_colprof" })));

        var stage = new Grid { Width = stageW, Height = stageH };
        var bmp = DrawListRenderer.RgbaToBitmap(_session.FetchScannerRgba(stageW, stageH), stageW, stageH);
        if (bmp is not null) stage.Children.Add(new Image { Source = bmp, Width = stageW, Height = stageH });
        stage.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("scanner_overlay", stageW, stageH), stageW, stageH));

        (float u, float v) MapPt(Windows.Foundation.Point pt)
        {
            var span = MathF.Max(0.15f, MathF.Min(1.0f, 1.0f / MathF.Max(1.0f, s.ScannerZoom)));
            var u0 = 0.5f - span * 0.5f;
            var v0 = 0.5f - span * 0.5f;
            var u = Math.Clamp(u0 + (float)(pt.X / stageW) * span, 0f, 1f);
            var v = Math.Clamp(v0 + (float)(pt.Y / stageH) * span, 0f, 1f);
            return (u, v);
        }

        stage.PointerPressed += (_, e) =>
        {
            var (u, v) = MapPt(e.GetCurrentPoint(stage).Position);
            var best = 0;
            var bestD = float.MaxValue;
            for (var i = 0; i < s.ScannerCornersNorm.Length; i++)
            {
                var dx = s.ScannerCornersNorm[i][0] - u;
                var dy = s.ScannerCornersNorm[i][1] - v;
                var d = MathF.Sqrt(dx * dx + dy * dy);
                if (d < bestD) { bestD = d; best = i; }
            }
            _draggingCorner = best;
            stage.CapturePointer(e.Pointer);
            Dispatch(new { type = "scanner_move_corner", index = best, u, v, dragging = true });
        };
        stage.PointerMoved += (_, e) =>
        {
            if (_draggingCorner is int idx && e.GetCurrentPoint(stage).Properties.IsLeftButtonPressed)
            {
                var (u, v) = MapPt(e.GetCurrentPoint(stage).Position);
                Dispatch(new { type = "scanner_move_corner", index = idx, u, v, dragging = true });
            }
        };
        stage.PointerReleased += (_, e) =>
        {
            if (_draggingCorner.HasValue)
            {
                _draggingCorner = null;
                stage.ReleasePointerCapture(e.Pointer);
                Dispatch(new { type = "scanner_end_drag" });
            }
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
            loupePanel.Children.Add(new TextBlock { Text = s.T("scanner-loupe-label"), FontSize = 12 });
            loupePanel.Children.Add(new Image { Source = loupeBmp, Width = 148, Height = 148 });
        }

        var split = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 16 };
        split.Children.Add(stage);
        split.Children.Add(loupePanel);

        var outlierText = s.ScannerFlaggedPatches.Count > 0 ? string.Join(", ", s.ScannerFlaggedPatches) : "0";
        ContentHost.Children.Add(MakeCard(s, s.T("scanner-section-target"),
            new TextBlock { Text = $"{s.ScannerImageLabel} · {s.ScannerImageWidth}×{s.ScannerImageHeight} {s.ScannerImageBpp}-bit · {s.ScannerTargetCht} · Zoom {s.ScannerZoom * 100:F0}% · Margin {s.ScannerInnerShrink * 100:F0}% · Outliers: {outlierText}" },
            row1,
            row2,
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
        btns.Children.Add(MakeButton(s.T("spot-action-run-live"), false, () => Dispatch(new { type = "start_live_spotread" })));

        ContentHost.Children.Add(MakeCard(s, s.T("spot-section-live"),
            new TextBlock { Text = $"{lum:F1} cd/m² · {s.SpotCctK:F0} K · {s.SpotLux:F0} lx · ΔE2000 {de}", FontSize = 16 },
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("spot_spd", 680, 170), 680, 170),
            btns));
    }

    private void BuildProfilesPage(UiSnapshotDto s)
    {
        var btns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        btns.Children.Add(MakeAsyncButton(s.T("profiles-action-import"), true, async () =>
        {
            var p = await PickOpenFileAsync(".icc", ".icm");
            if (p is not null) Dispatch(new { type = "import_profile", path = p });
        }));
        btns.Children.Add(MakeAsyncButton(s.T("profiles-action-import-compare"), false, async () =>
        {
            var p = await PickOpenFileAsync(".icc", ".icm");
            if (p is not null) Dispatch(new { type = "import_compare_profile", path = p });
        }));
        btns.Children.Add(MakeButton(s.T("profiles-action-compare-p3"), false, () => Dispatch(new { type = "set_compare_builtin_p3" })));
        btns.Children.Add(MakeButton(s.T("profiles-action-compare-srgb"), false, () => Dispatch(new { type = "set_compare_builtin_srgb" })));
        btns.Children.Add(MakeButton(s.T("profiles-action-clear-compare"), false, () => Dispatch(new { type = "clear_compare_profile" })));

        var charts = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 14 };
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("profile_dual_cie", 340, 220), 340, 220));
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("profile_trc", 340, 220), 340, 220));

        ContentHost.Children.Add(MakeCard(s, s.T("profiles-section-inspector"),
            new TextBlock { Text = $"{s.ProfileSelectedLabel} · {s.ProfileClass}/{s.ProfileColorSpace} · {s.ProfileSizeBytes} B · VCGT {(s.ProfileHasVcgt ? "Yes" : "No")} · MHC2 {(s.ProfileHasMhc2 ? "Yes" : "No")}" },
            btns,
            charts));

        if (s.InstalledProfiles.Count > 0)
        {
            var list = new StackPanel { Spacing = 4 };
            foreach (var p in s.InstalledProfiles.Take(10))
            {
                var path = p;
                var name = System.IO.Path.GetFileName(path);
                var r = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
                r.Children.Add(new TextBlock { Text = name, VerticalAlignment = VerticalAlignment.Center, MinWidth = 260 });
                r.Children.Add(MakeButton(s.T("profiles-section-inspector"), name == s.ProfileSelectedLabel,
                    () => Dispatch(new { type = "select_system_profile", path })));
                list.Children.Add(r);
            }
            ContentHost.Children.Add(MakeCard(s, s.T("profiles-section-dirs"), list));
        }

        ContentHost.Children.Add(MakeCard(s, s.T("profiles-section-deploy"),
            new TextBlock { Text = $"{s.DeployPlan.BackendLabel} · {s.DeployPlan.Notes}" },
            new TextBlock { Text = s.DeployPlan.ApplyCommandPreview, FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 12, IsTextSelectionEnabled = true },
            MakeButton(s.T("profiles-deploy-action"), true, () => Dispatch(new { type = "deploy_selected_profile" }))));
    }

    private void BuildInstrumentsPage(UiSnapshotDto s)
    {
        var rtBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        rtBtns.Children.Add(MakeButton(s.T("instruments-action-download"), !s.ArgyllReady, () => Dispatch(new { type = "download_official_argyll" })));
        rtBtns.Children.Add(MakeAsyncButton(s.T("instruments-action-import-archive"), false, async () =>
        {
            var p = await PickOpenFileAsync(".zip", ".tgz", ".gz");
            if (p is not null) Dispatch(new { type = "import_argyll_archive", path = p });
        }));
        rtBtns.Children.Add(MakeButton(s.T("action-rescan"), false, () => Dispatch(new { type = "rescan_environment" })));
        ContentHost.Children.Add(MakeCard(s, s.T("instruments-section-runtime"),
            new TextBlock { Text = s.ArgyllStatus, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold },
            new TextBlock { Text = s.InstallingArgyll ? s.T("status-downloading") : s.ArgyllManifestSummary, FontSize = 12 },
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
        var wContent = new List<UIElement>
        {
            new TextBlock { Text = s.WirelessRunning ? $"{s.WirelessLanUrl} · Seq #{s.WirelessSequence}" : s.T("wireless-stopped") },
            wBtns
        };
        if (s.WirelessRunning)
        {
            wContent.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("wireless_qr", 168, 168), 168, 168));
        }
        ContentHost.Children.Add(MakeCard(s, s.T("instruments-section-wireless"), wContent.ToArray()));

        var usbPanel = new StackPanel { Spacing = 6 };
        if (s.UsbInstruments.Count == 0)
        {
            usbPanel.Children.Add(new TextBlock { Text = s.T("instruments-usb-empty") });
        }
        else
        {
            foreach (var u in s.UsbInstruments)
            {
                usbPanel.Children.Add(new TextBlock
                {
                    Text = $"{u.VendorName} ({u.Vid:X4}:{u.Pid:X4}) · {u.Access} · {u.RemediationHint ?? u.DevicePath}"
                });
            }
        }
        ContentHost.Children.Add(MakeCard(s, s.T("instruments-section-usb"), usbPanel));
    }

    private void BuildSettingsPage(UiSnapshotDto s)
    {
        var ng = new ToggleSwitch { Header = s.T("mode-neutral-gray"), IsOn = s.NeutralGrayLocked };
        ng.Toggled += (_, _) => { if (ng.IsOn != s.NeutralGrayLocked) Dispatch(new { type = "toggle_neutral_gray_lock" }); };

        var oled = new ToggleSwitch { Header = s.OledPanelGuard ? s.T("display-oled-on") : s.T("display-oled-off"), IsOn = s.OledPanelGuard };
        oled.Toggled += (_, _) => { if (oled.IsOn != s.OledPanelGuard) Dispatch(new { type = "toggle_oled_guard" }); };

        var vcgt = new ToggleSwitch { Header = s.T("settings-vcgt-guard"), IsOn = s.VcgtTrayGuardActive };
        vcgt.Toggled += (_, _) => { if (vcgt.IsOn != s.VcgtTrayGuardActive) Dispatch(new { type = "toggle_vcgt_guard" }); };

        ContentHost.Children.Add(MakeCard(s, s.T("settings-section-general"),
            ng,
            oled,
            vcgt,
            new TextBlock { Text = s.ConfigDataDir, FontSize = 11 }));

        var argyllBox = new TextBox { Header = s.T("settings-argyll-path"), Text = s.ConfigCustomArgyllDir, MinWidth = 380 };
        var argyllRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        argyllRow.Children.Add(argyllBox);
        argyllRow.Children.Add(MakeAsyncButton(s.T("action-browse"), false, async () =>
        {
            var dir = await PickFolderAsync();
            if (dir is not null) Dispatch(new { type = "set_custom_argyll_dir", path = dir });
        }));
        argyllRow.Children.Add(MakeButton("OK", false, () => Dispatch(new { type = "set_custom_argyll_dir", path = argyllBox.Text })));

        var jobsBox = new TextBox { Header = s.T("settings-jobs-path"), Text = s.ConfigCustomJobsDir, MinWidth = 380 };
        var jobsRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        jobsRow.Children.Add(jobsBox);
        jobsRow.Children.Add(MakeAsyncButton(s.T("action-browse"), false, async () =>
        {
            var dir = await PickFolderAsync();
            if (dir is not null) Dispatch(new { type = "set_custom_jobs_dir", path = dir });
        }));
        jobsRow.Children.Add(MakeButton("OK", false, () => Dispatch(new { type = "set_custom_jobs_dir", path = jobsBox.Text })));

        var actionsRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        actionsRow.Children.Add(MakeButton(s.T("settings-tab-targets"), true, () => Dispatch(new { type = "save_default_targets" })));
        actionsRow.Children.Add(MakeButton(s.T("action-reset-defaults"), false, () => Dispatch(new { type = "reset_config_to_defaults" })));

        ContentHost.Children.Add(MakeCard(s, s.T("settings-tab-runtime"), argyllRow, jobsRow, actionsRow));

        ContentHost.Children.Add(MakeCard(s, s.T("app-version"),
            new TextBlock { Text = s.T("settings-about-body"), TextWrapping = TextWrapping.Wrap }));
    }
}
