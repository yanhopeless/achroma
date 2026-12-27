using Microsoft.UI;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.Storage.Pickers;
using Windows.UI;
using WinRT.Interop;

namespace AchromaWinUI;

public sealed partial class MainWindow : Window
{
    private static readonly string[] ThemeSlugs = new[] { "system", "light", "dark", "neutral_gray" };

    private readonly AchromaSession _session = new();
    private readonly MicaBackdrop _mica = new();
    private readonly DispatcherQueueTimer _pollTimer;
    private bool _updatingNav;
    private bool _updatingTheme;
    private string _lastRoute = "";
    private int? _draggingCorner;
    private Point? _lastPanPoint;
    private int _spotTickCount;

    public MainWindow()
    {
        InitializeComponent();
        ExtendsContentIntoTitleBar = true;
        SetTitleBar(TitleDragRegion);
        SystemBackdrop = _mica;

        RootGrid.ActualThemeChanged += (_, _) => SyncSystemThemeToRust();
        RootGrid.Loaded += (_, _) => SyncSystemThemeToRust();

        _pollTimer = DispatcherQueue.CreateTimer();
        _pollTimer.Interval = TimeSpan.FromMilliseconds(150);
        _pollTimer.Tick += (_, _) =>
        {
            if ((_session.Snapshot.LiveJobRunning || _session.Snapshot.InstallingArgyll) && _session.PollJob())
            {
                Render();
            }
            else if (_session.Snapshot.SpotContinuousMode && _session.Snapshot.Route == "spot" && !_session.Snapshot.LiveJobRunning)
            {
                _spotTickCount++;
                if (_spotTickCount >= 7)
                {
                    _spotTickCount = 0;
                    Dispatch(new { type = "spot_simulate_reading" });
                }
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

    private void SyncSystemThemeToRust()
    {
        if (_session.Snapshot.ThemeMode != "system") return;
        var isDark = RootGrid.ActualTheme == ElementTheme.Dark;
        if (_session.Snapshot.ChartDarkMode != isDark)
        {
            Dispatch(new { type = "set_system_dark_mode", dark = isDark });
        }
    }

    private void Dispatch(object cmd)
    {
        _session.Dispatch(cmd);
        Render();
    }

    private void OnThemeComboChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_updatingTheme) return;
        var idx = ThemeCombo.SelectedIndex;
        if (idx >= 0 && idx < ThemeSlugs.Length)
        {
            Dispatch(new { type = "set_theme_mode", mode = ThemeSlugs[idx] });
        }
    }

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
            FontWeight = FontWeights.SemiBold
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

        var routeChanged = _lastRoute != s.Route;
        var savedOffset = routeChanged ? 0.0 : MainScroller.VerticalOffset;
        _lastRoute = s.Route;

        switch (s.ThemeMode)
        {
            case "light":
                RootGrid.RequestedTheme = ElementTheme.Light;
                SystemBackdrop = _mica;
                RootGrid.Background = null;
                break;
            case "dark":
                RootGrid.RequestedTheme = ElementTheme.Dark;
                SystemBackdrop = _mica;
                RootGrid.Background = null;
                break;
            case "neutral_gray":
                RootGrid.RequestedTheme = ElementTheme.Dark;
                SystemBackdrop = null;
                RootGrid.Background = new SolidColorBrush(Color.FromArgb(0xFF, 0x1C, 0x1C, 0x1C));
                break;
            default:
                RootGrid.RequestedTheme = ElementTheme.Default;
                SystemBackdrop = _mica;
                RootGrid.Background = null;
                break;
        }

        _updatingTheme = true;
        ThemeCombo.Items.Clear();
        ThemeCombo.Items.Add(s.T("theme-system"));
        ThemeCombo.Items.Add(s.T("theme-light"));
        ThemeCombo.Items.Add(s.T("theme-dark"));
        ThemeCombo.Items.Add(s.T("theme-neutral-gray"));
        var themeIdx = Array.IndexOf(ThemeSlugs, s.ThemeMode);
        ThemeCombo.SelectedIndex = themeIdx >= 0 ? themeIdx : 0;
        _updatingTheme = false;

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

    private Border MakeKpiTile(UiSnapshotDto s, string label, string value)
    {
        var bg = s.EffectiveNeutralGray
            ? new SolidColorBrush(Color.FromArgb(0xFF, 0x26, 0x26, 0x26))
            : (Brush)Application.Current.Resources["CardBackgroundFillColorDefaultBrush"];
        var stroke = s.EffectiveNeutralGray
            ? new SolidColorBrush(Color.FromArgb(0xFF, 0x3D, 0x3D, 0x3D))
            : (Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"];
        var sp = new StackPanel { Spacing = 4 };
        sp.Children.Add(new TextBlock { Text = label, FontSize = 11, Opacity = 0.72 });
        sp.Children.Add(new TextBlock { Text = value, FontSize = 16, FontWeight = FontWeights.SemiBold });
        return new Border
        {
            Padding = new Thickness(12, 10, 12, 10),
            CornerRadius = new CornerRadius(8),
            BorderThickness = new Thickness(1),
            BorderBrush = stroke,
            Background = bg,
            MinWidth = 175,
            Child = sp
        };
    }

    private Border MakeCard(UiSnapshotDto s, string title, params UIElement[] children)
    {
        var panel = new StackPanel { Spacing = 10 };
        panel.Children.Add(new TextBlock { Text = title, FontWeight = FontWeights.SemiBold, FontSize = 15 });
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
        // Top KPI Strip
        var kpis = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
        kpis.Children.Add(MakeKpiTile(s, s.T("hud-luminance"), $"{s.TuningLuminanceNits:F1} cd/m²"));
        kpis.Children.Add(MakeKpiTile(s, s.T("hud-cct"), $"{s.TuningCctK:F0} K"));
        kpis.Children.Add(MakeKpiTile(s, "ΔE2000", $"{s.VerifyMeanDe:F2} · {(s.VerifyPassed ? s.T("verify-pass") : s.T("verify-fail"))}"));
        kpis.Children.Add(MakeKpiTile(s, "Gamut", $"{s.SrgbCoveragePct:F0}% sRGB · {s.P3CoveragePct:F0}% P3"));
        ContentHost.Children.Add(kpis);

        // Sub-Tab bar: Calibrate & Verify | Uniformity Test
        var subTabs = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        subTabs.Children.Add(MakeButton(s.T("display-subtab-calibrate"), s.DisplaySubtab != "uniformity",
            () => Dispatch(new { type = "set_display_subtab", tab = "calibrate" })));
        subTabs.Children.Add(MakeButton(s.T("display-subtab-uniformity"), s.DisplaySubtab == "uniformity",
            () => Dispatch(new { type = "set_display_subtab", tab = "uniformity" })));
        ContentHost.Children.Add(subTabs);

        if (s.DisplaySubtab == "uniformity")
        {
            BuildDisplayUniformitySection(s);
            return;
        }

        // Device card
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

        // 1-Click Auto Closed-Loop Calibration Wizard
        var wizRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        wizRow.Children.Add(MakeButton(s.T("display-wizard-start"), !s.LiveJobRunning,
            () => Dispatch(new { type = "start_auto_calibration" })));
        if (s.AutoCalStage == "waiting_osd")
        {
            wizRow.Children.Add(MakeButton(s.T("display-wizard-osd-done"), true,
                () => Dispatch(new { type = "confirm_osd_tuning_done" })));
        }
        if (s.AutoCalStage != "idle" && s.AutoCalStage != "completed")
        {
            wizRow.Children.Add(MakeButton(s.T("display-wizard-cancel"), false,
                () => Dispatch(new { type = "cancel_auto_calibration" })));
        }
        var skipOsd = new ToggleSwitch { Header = s.T("display-wizard-skip-osd"), IsOn = s.SkipOsdTuning };
        skipOsd.Toggled += (_, _) => { if (skipOsd.IsOn != s.SkipOsdTuning) Dispatch(new { type = "set_skip_osd_tuning", skip = skipOsd.IsOn }); };
        var autoDep = new ToggleSwitch { Header = s.T("display-wizard-auto-deploy"), IsOn = s.AutoDeployOnPass };
        autoDep.Toggled += (_, _) => { if (autoDep.IsOn != s.AutoDeployOnPass) Dispatch(new { type = "set_auto_deploy_on_pass", enabled = autoDep.IsOn }); };
        var wizOpts = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 20 };
        wizOpts.Children.Add(skipOsd);
        wizOpts.Children.Add(autoDep);

        ContentHost.Children.Add(MakeCard(s, s.T("display-section-wizard"),
            new ProgressBar { Minimum = 0, Maximum = 5, Value = s.AutoCalStepIndex },
            new TextBlock { Text = $"Step {s.AutoCalStepIndex}/5 · {s.AutoCalStage}", FontSize = 12, Opacity = 0.78 },
            wizRow,
            wizOpts));

        // Targets card: native ComboBox + exact numeric inputs
        var presetCombo = new ComboBox { Header = "Preset", MinWidth = 200 };
        var presetIds = new[] { "srgb_d65", "display_p3", "soft_proof_d50", "native" };
        presetCombo.Items.Add(s.T("display-preset-srgb"));
        presetCombo.Items.Add(s.T("display-preset-p3"));
        presetCombo.Items.Add(s.T("display-preset-softproof"));
        presetCombo.Items.Add(s.T("display-preset-native"));
        presetCombo.SelectedIndex = Math.Max(0, Array.IndexOf(presetIds, s.Preset));
        presetCombo.SelectionChanged += (_, _) =>
        {
            if (presetCombo.SelectedIndex >= 0 && presetIds[presetCombo.SelectedIndex] != s.Preset)
                Dispatch(new { type = "apply_display_preset", preset = presetIds[presetCombo.SelectedIndex] });
        };

        var kelvinBox = new TextBox { Header = s.T("display-target-wp"), Text = s.DisplayWhitePointK?.ToString() ?? "6500", Width = 110 };
        var nitsBox = new TextBox { Header = s.T("display-target-lum"), Text = s.DisplayLuminanceNits.HasValue ? $"{s.DisplayLuminanceNits.Value:F0}" : "120", Width = 110 };
        var xBox = new TextBox { Header = "CIE x", Text = s.DisplayWhiteX?.ToString("F4") ?? "0.3127", Width = 92 };
        var yBox = new TextBox { Header = "CIE y", Text = s.DisplayWhiteY?.ToString("F4") ?? "0.3290", Width = 92 };

        var targetRow1 = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
        targetRow1.Children.Add(presetCombo);
        targetRow1.Children.Add(kelvinBox);
        targetRow1.Children.Add(MakeButton("Apply K", false, () =>
        {
            if (uint.TryParse(kelvinBox.Text, out var k)) Dispatch(new { type = "set_display_white_point", kelvin = (uint?)k });
        }));
        targetRow1.Children.Add(nitsBox);
        targetRow1.Children.Add(MakeButton("Apply cd/m²", false, () =>
        {
            if (float.TryParse(nitsBox.Text, out var n)) Dispatch(new { type = "set_display_luminance", nits = (float?)n });
        }));

        var curveCombo = new ComboBox { Header = s.T("display-target-curve"), MinWidth = 140 };
        var curveIds = new[] { "gamma22", "srgb", "lstar", "bt1886", "native" };
        curveCombo.Items.Add("Gamma 2.2");
        curveCombo.Items.Add("sRGB");
        curveCombo.Items.Add("L*");
        curveCombo.Items.Add("BT.1886");
        curveCombo.Items.Add("Native");
        var cIdx = Array.IndexOf(curveIds, s.DisplayToneCurve);
        curveCombo.SelectedIndex = cIdx >= 0 ? cIdx : 0;
        curveCombo.SelectionChanged += (_, _) =>
        {
            if (curveCombo.SelectedIndex >= 0 && curveIds[curveCombo.SelectedIndex] != s.DisplayToneCurve)
                Dispatch(new { type = "set_display_tone_curve", curve = curveIds[curveCombo.SelectedIndex] });
        };

        var gammaBox = new TextBox { Header = s.T("display-target-gamma"), Text = "2.2", Width = 86 };
        var qualCombo = new ComboBox { Header = s.T("display-target-quality"), MinWidth = 130 };
        var qualIds = new[] { "low", "medium", "high" };
        qualCombo.Items.Add(s.T("display-quality-low"));
        qualCombo.Items.Add(s.T("display-quality-medium"));
        qualCombo.Items.Add(s.T("display-quality-high"));
        qualCombo.SelectedIndex = Math.Max(0, Array.IndexOf(qualIds, s.DisplayQuality));
        qualCombo.SelectionChanged += (_, _) =>
        {
            if (qualCombo.SelectedIndex >= 0 && qualIds[qualCombo.SelectedIndex] != s.DisplayQuality)
                Dispatch(new { type = "set_display_quality", quality = qualIds[qualCombo.SelectedIndex] });
        };

        var targetRow2 = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
        targetRow2.Children.Add(xBox);
        targetRow2.Children.Add(yBox);
        targetRow2.Children.Add(MakeButton("Apply xy", false, () =>
        {
            if (double.TryParse(xBox.Text, out var x) && double.TryParse(yBox.Text, out var y))
                Dispatch(new { type = "set_display_white_xy", x = (double?)x, y = (double?)y });
        }));
        targetRow2.Children.Add(curveCombo);
        targetRow2.Children.Add(gammaBox);
        targetRow2.Children.Add(MakeButton("γ", false, () =>
        {
            if (float.TryParse(gammaBox.Text, out var g)) Dispatch(new { type = "set_display_custom_gamma", gamma = g });
        }));
        targetRow2.Children.Add(qualCombo);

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
            targetRow1,
            targetRow2,
            ccssRow,
            new TextBlock { Text = s.DisplayCcmxSummary ?? s.DisplayCcssPath ?? s.DispcalCli, FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 12, IsTextSelectionEnabled = true }));

        // Manual 4-step pipeline
        var pipeRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        pipeRow.Children.Add(MakeButton(s.T("display-step-dispcal"), false, () => Dispatch(new { type = "start_live_dispcal" })));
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

        // Charts
        var charts = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 14 };
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("display_cie", 360, 220), 360, 220));
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("display_trc", 360, 220), 360, 220));
        ContentHost.Children.Add(MakeCard(s, $"CIE / VCGT ({s.SrgbCoveragePct:F1}% sRGB · {s.P3CoveragePct:F1}% P3 · {s.AdobeRgbCoveragePct:F1}% Adobe RGB)", charts));

        // Verification & History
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
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("delta_e_heatmap", 720, 108), 720, 108),
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("history_trend", 720, 130), 720, 130),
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

    private void BuildDisplayUniformitySection(UiSnapshotDto s)
    {
        var gridBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        gridBtns.Children.Add(MakeButton(s.T("uniformity-grid-9"), s.UniformitySide == 3,
            () => Dispatch(new { type = "set_uniformity_grid_size", side = (byte)3 })));
        gridBtns.Children.Add(MakeButton(s.T("uniformity-grid-25"), s.UniformitySide == 5,
            () => Dispatch(new { type = "set_uniformity_grid_size", side = (byte)5 })));

        const double uW = 620, uH = 340;
        var canvas = DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("display_uniformity", (float)uW, (float)uH), uW, uH);
        canvas.Background = new SolidColorBrush(Colors.Transparent);
        canvas.PointerPressed += (_, e) =>
        {
            var pt = e.GetCurrentPoint(canvas).Position;
            var side = Math.Max((int)s.UniformitySide, 3);
            var col = (byte)Math.Clamp((int)((pt.X / uW) * side), 0, side - 1);
            var row = (byte)Math.Clamp((int)((pt.Y / uH) * side), 0, side - 1);
            Dispatch(new { type = "uniformity_select_cell", row, col });
        };

        var actRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        actRow.Children.Add(MakeButton($"{s.T("uniformity-measure-cell")} ({s.UniformitySelectedRow + 1},{s.UniformitySelectedCol + 1})", true,
            () => Dispatch(new { type = "uniformity_measure_cell" })));
        actRow.Children.Add(MakeButton(s.T("uniformity-measure-demo"), false,
            () => Dispatch(new { type = "uniformity_populate_demo" })));
        actRow.Children.Add(MakeButton(s.T("uniformity-reset"), false,
            () => Dispatch(new { type = "uniformity_reset" })));

        ContentHost.Children.Add(MakeCard(s, s.T("uniformity-title"),
            gridBtns,
            new TextBlock { Text = $"Max ΔLum {s.UniformityMaxLumDeltaPct:F1}% · Max ΔE {s.UniformityMaxDe:F2} · {(s.UniformityPassed ? s.T("verify-pass") : s.T("verify-fail"))} — {s.T("uniformity-criterion")}" },
            canvas,
            actRow));
    }

    private void BuildPrinterPage(UiSnapshotDto s)
    {
        var kpis = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
        kpis.Children.Add(MakeKpiTile(s, s.T("printer-paper-size"), $"{s.PrinterPaperSize} · {s.PrinterPages}p"));
        kpis.Children.Add(MakeKpiTile(s, "Patches", $"{s.PrinterTotalPatches} ({s.PrinterRowsPerPage}×{s.PrinterColsPerRow})"));
        kpis.Children.Add(MakeKpiTile(s, "Active Row", $"Row {s.PrinterActiveRowLabel}"));
        kpis.Children.Add(MakeKpiTile(s, "Progress", $"{s.PrinterCompletedRows}/{s.PrinterRowsPerPage}"));
        ContentHost.Children.Add(kpis);

        var nameBox = new TextBox { Text = s.PrinterProjectName, MinWidth = 300 };
        var nameRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        nameRow.Children.Add(nameBox);
        nameRow.Children.Add(MakeButton("OK", false, () => Dispatch(new { type = "set_printer_project_name", name = nameBox.Text })));

        var spaceCombo = new ComboBox { Header = "Color Space", MinWidth = 130 };
        var spaces = new[] { "rgb", "cmyk", "gray" };
        spaceCombo.Items.Add("RGB"); spaceCombo.Items.Add("CMYK"); spaceCombo.Items.Add("Grayscale");
        spaceCombo.SelectedIndex = s.PrinterColorSpace.StartsWith("C", StringComparison.OrdinalIgnoreCase) ? 1
            : s.PrinterColorSpace.StartsWith("G", StringComparison.OrdinalIgnoreCase) ? 2 : 0;
        spaceCombo.SelectionChanged += (_, _) =>
        {
            if (spaceCombo.SelectedIndex >= 0)
                Dispatch(new { type = "set_printer_color_space", space = spaces[spaceCombo.SelectedIndex] });
        };

        var paperCombo = new ComboBox { Header = s.T("printer-paper-size"), MinWidth = 110 };
        var papers = new[] { "A4", "Letter", "A3" };
        foreach (var p in papers) paperCombo.Items.Add(p);
        paperCombo.SelectedIndex = Math.Max(0, Array.IndexOf(papers, s.PrinterPaperSize));
        paperCombo.SelectionChanged += (_, _) =>
        {
            if (paperCombo.SelectedIndex >= 0 && papers[paperCombo.SelectedIndex] != s.PrinterPaperSize)
                Dispatch(new { type = "set_printer_paper_size", paper = papers[paperCombo.SelectedIndex] });
        };

        var instCombo = new ComboBox { Header = "Instrument", MinWidth = 140 };
        var insts = new[] { "i1", "CM", "SP" };
        instCombo.Items.Add("i1Pro"); instCombo.Items.Add("ColorMunki"); instCombo.Items.Add("SpyderPrint");
        instCombo.SelectedIndex = Math.Max(0, Array.IndexOf(insts, s.PrinterInstrumentCode));
        instCombo.SelectionChanged += (_, _) =>
        {
            if (instCombo.SelectedIndex >= 0 && insts[instCombo.SelectedIndex] != s.PrinterInstrumentCode)
                Dispatch(new { type = "set_printer_instrument", instrument = insts[instCombo.SelectedIndex] });
        };

        var patchCombo = new ComboBox { Header = "Patches", MinWidth = 110 };
        var counts = new uint[] { 210, 480, 960 };
        foreach (var c in counts) patchCombo.Items.Add(c.ToString());
        patchCombo.SelectedIndex = Math.Max(0, Array.IndexOf(counts, s.PrinterTotalPatches));
        patchCombo.SelectionChanged += (_, _) =>
        {
            if (patchCombo.SelectedIndex >= 0 && counts[patchCombo.SelectedIndex] != s.PrinterTotalPatches)
                Dispatch(new { type = "set_printer_patch_count", count = counts[patchCombo.SelectedIndex] });
        };

        var illumCombo = new ComboBox { Header = "Illuminant", MinWidth = 100 };
        var illums = new[] { "D50", "D65" };
        foreach (var ill in illums) illumCombo.Items.Add(ill);
        illumCombo.SelectedIndex = Math.Max(0, Array.IndexOf(illums, s.PrinterIlluminant));
        illumCombo.SelectionChanged += (_, _) =>
        {
            if (illumCombo.SelectedIndex >= 0 && illums[illumCombo.SelectedIndex] != s.PrinterIlluminant)
                Dispatch(new { type = "set_printer_illuminant", illuminant = illums[illumCombo.SelectedIndex] });
        };

        var optRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
        optRow.Children.Add(spaceCombo);
        optRow.Children.Add(paperCombo);
        optRow.Children.Add(instCombo);
        optRow.Children.Add(patchCombo);
        optRow.Children.Add(illumCombo);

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

        ContentHost.Children.Add(MakeCard(s, s.T("printer-section-chart"), nameRow, optRow, fwaToggle, io));

        var pipe = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        pipe.Children.Add(MakeButton(s.T("printer-step-targen"), false, () => Dispatch(new { type = "start_live_printer_targen" })));
        pipe.Children.Add(MakeButton(s.T("printer-step-printtarg"), false, () => Dispatch(new { type = "start_live_printer_printtarg" })));
        pipe.Children.Add(MakeButton(s.T("printer-step-chartread"), false, () => Dispatch(new { type = "start_live_chartread" })));
        pipe.Children.Add(MakeButton(s.T("printer-step-colprof"), false, () => Dispatch(new { type = "start_live_printer_colprof" })));
        ContentHost.Children.Add(MakeCard(s, s.T("printer-section-pipeline"),
            pipe,
            new TextBlock { Text = $"{s.PrinterTargenCli}\n{s.PrinterPrinttargCli}\n{s.PrinterColprofCli}", FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 11 }));

        const double gridW = 720, gridH = 220;
        var stripCanvas = DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("printer_strips", (float)gridW, (float)gridH), gridW, gridH);
        stripCanvas.Background = new SolidColorBrush(Colors.Transparent);
        stripCanvas.PointerPressed += (_, e) =>
        {
            var pt = e.GetCurrentPoint(stripCanvas).Position;
            var rows = Math.Max((int)s.PrinterRowsPerPage, 1);
            var frac = Math.Clamp((pt.Y - 10.0) / (gridH - 20.0), 0.0, 0.999);
            var rowIdx = (uint)(frac * rows);
            Dispatch(new { type = "printer_select_row_for_rescan", row = rowIdx });
        };

        var stripBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        stripBtns.Children.Add(MakeButton(s.T("printer-action-scan-ok"), true, () => Dispatch(new { type = "printer_simulate_strip_pass" })));
        stripBtns.Children.Add(MakeButton(s.T("printer-action-scan-err"), false, () => Dispatch(new { type = "printer_simulate_strip_speed_error" })));
        stripBtns.Children.Add(MakeButton(s.T("printer-action-white-tile"), false, () => Dispatch(new { type = "printer_calibrate_white_tile" })));
        ContentHost.Children.Add(MakeCard(s, s.T("printer-section-workbench"),
            new TextBlock { Text = s.T("printer-rescan-row-hint"), FontSize = 12, Opacity = 0.78 },
            stripCanvas,
            stripBtns));
    }

    private void BuildScannerPage(UiSnapshotDto s)
    {
        const int stageW = 560, stageH = 340;
        var targetCombo = new ComboBox { MinWidth = 170 };
        var targetIds = new[] { "it8_7_2", "it8_7_1", "cc24", "ccsg" };
        targetCombo.Items.Add("IT8.7/2"); targetCombo.Items.Add("IT8.7/1"); targetCombo.Items.Add("ColorChecker 24"); targetCombo.Items.Add("ColorChecker SG");
        targetCombo.SelectedIndex = s.ScannerTargetKind switch
        {
            "It871Transmissive" => 1,
            "ColorChecker24" => 2,
            "ColorCheckerSg" => 3,
            _ => 0
        };
        targetCombo.SelectionChanged += (_, _) =>
        {
            if (targetCombo.SelectedIndex >= 0)
                Dispatch(new { type = "set_scanner_target", kind = targetIds[targetCombo.SelectedIndex] });
        };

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
        row1.Children.Add(targetCombo);

        var row2 = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        row2.Children.Add(MakeButton(s.T("scanner-mode-corners"), !s.ScannerPanMode,
            () => Dispatch(new { type = "scanner_set_pan_mode", pan_mode = false })));
        row2.Children.Add(MakeButton(s.T("scanner-mode-pan"), s.ScannerPanMode,
            () => Dispatch(new { type = "scanner_set_pan_mode", pan_mode = true })));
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

        (float u, float v) MapPt(Point pt)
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
            var pt = e.GetCurrentPoint(stage).Position;
            stage.CapturePointer(e.Pointer);
            if (s.ScannerPanMode)
            {
                _lastPanPoint = pt;
            }
            else
            {
                var (u, v) = MapPt(pt);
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
                Dispatch(new { type = "scanner_move_corner", index = best, u, v, dragging = true });
            }
        };
        stage.PointerMoved += (_, e) =>
        {
            if (!e.GetCurrentPoint(stage).Properties.IsLeftButtonPressed) return;
            var pt = e.GetCurrentPoint(stage).Position;
            if (s.ScannerPanMode && _lastPanPoint is Point prev)
            {
                var span = MathF.Max(0.15f, MathF.Min(1.0f, 1.0f / MathF.Max(1.0f, s.ScannerZoom)));
                var du = (float)(-((pt.X - prev.X) / stageW) * span);
                var dv = (float)(-((pt.Y - prev.Y) / stageH) * span);
                _lastPanPoint = pt;
                Dispatch(new { type = "scanner_pan_by", du, dv });
            }
            else if (_draggingCorner is int idx)
            {
                var (u, v) = MapPt(pt);
                Dispatch(new { type = "scanner_move_corner", index = idx, u, v, dragging = true });
            }
        };
        stage.PointerReleased += (_, e) =>
        {
            stage.ReleasePointerCapture(e.Pointer);
            _lastPanPoint = null;
            if (_draggingCorner.HasValue)
            {
                _draggingCorner = null;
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
            loupePanel.Children.Add(new TextBlock { Text = s.T("scanner-loupe-label"), FontSize = 12, Foreground = new SolidColorBrush(Colors.WhiteSmoke) });
            loupePanel.Children.Add(new Image { Source = loupeBmp, Width = 148, Height = 148 });
        }

        var split = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 16 };
        split.Children.Add(stage);
        split.Children.Add(loupePanel);

        // Localized neutral surround ONLY for optical 16-bit target stage
        var neutralStageFrame = new Border
        {
            Padding = new Thickness(14),
            CornerRadius = new CornerRadius(10),
            Background = new SolidColorBrush(Color.FromArgb(0xFF, 0x1C, 0x1C, 0x1C)),
            RequestedTheme = ElementTheme.Dark,
            Child = split
        };

        var outlierText = s.ScannerFlaggedPatches.Count > 0 ? string.Join(", ", s.ScannerFlaggedPatches) : "0";
        ContentHost.Children.Add(MakeCard(s, s.T("scanner-section-target"),
            new TextBlock { Text = $"{s.ScannerImageLabel} · {s.ScannerImageWidth}×{s.ScannerImageHeight} {s.ScannerImageBpp}-bit · {s.ScannerTargetCht} · Zoom {s.ScannerZoom * 100:F0}% · Margin {s.ScannerInnerShrink * 100:F0}% · Outliers: {outlierText}" },
            row1,
            row2,
            neutralStageFrame));
    }

    private static Color ByteRgb(byte[]? rgb) =>
        rgb is not null && rgb.Length >= 3
            ? Color.FromArgb(0xFF, rgb[0], rgb[1], rgb[2])
            : Color.FromArgb(0xFF, 0x40, 0x40, 0x40);

    private void BuildSpotPage(UiSnapshotDto s)
    {
        var lum = s.SpotXyz.Length > 1 ? s.SpotXyz[1] : 0;
        var de = s.SpotDeltaERef.HasValue ? $"{s.SpotDeltaERef.Value:F2}" : "—";

        var kpis = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
        kpis.Children.Add(MakeKpiTile(s, s.T("spot-luminance"), $"{lum:F1} cd/m²"));
        kpis.Children.Add(MakeKpiTile(s, s.T("spot-cct"), $"{s.SpotCctK:F0} K"));
        kpis.Children.Add(MakeKpiTile(s, s.T("spot-de"), de));
        kpis.Children.Add(MakeKpiTile(s, s.T("spot-cri"), $"Ra {s.SpotCriRa:F1} · R9 {s.SpotCriR9:F0}"));
        ContentHost.Children.Add(kpis);

        // Localized neutral swatch comparison frame (#1C1C1C)
        var measuredTile = new Border
        {
            Width = 112, Height = 82, CornerRadius = new CornerRadius(6, 0, 0, 6),
            Background = new SolidColorBrush(ByteRgb(s.SpotSwatchRgb)),
            Child = new TextBlock
            {
                Text = s.T("spot-swatch-measured"), FontSize = 11, Margin = new Thickness(6),
                VerticalAlignment = VerticalAlignment.Bottom, Foreground = new SolidColorBrush(Colors.White)
            }
        };
        var refTile = new Border
        {
            Width = 112, Height = 82, CornerRadius = new CornerRadius(0, 6, 6, 0),
            Background = new SolidColorBrush(ByteRgb(s.SpotRefSwatchRgb)),
            Child = new TextBlock
            {
                Text = s.T("spot-swatch-reference"), FontSize = 11, Margin = new Thickness(6),
                VerticalAlignment = VerticalAlignment.Bottom, Foreground = new SolidColorBrush(Colors.White)
            }
        };
        var swatchPair = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 2 };
        swatchPair.Children.Add(measuredTile);
        swatchPair.Children.Add(refTile);

        var xyStr = s.SpotXy.Length >= 2 ? $"{s.SpotXy[0]:F4}, {s.SpotXy[1]:F4}" : "—";
        var uvStr = s.SpotUv.Length >= 2 ? $"{s.SpotUv[0]:F4}, {s.SpotUv[1]:F4}" : "—";
        var labStr = s.SpotLab.Length >= 3 ? $"L*a*b* {s.SpotLab[0]:F2}, {s.SpotLab[1]:+0.00;-0.00;0.00}, {s.SpotLab[2]:+0.00;-0.00;0.00}" : "";

        var adviceRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
        adviceRow.Children.Add(new TextBlock
        {
            Text = $"{s.T("spot-ambient-advice")}: {s.SpotRecommendedNits:F0} cd/m²",
            VerticalAlignment = VerticalAlignment.Center, Foreground = new SolidColorBrush(Colors.WhiteSmoke)
        });
        adviceRow.Children.Add(MakeButton(s.T("spot-apply-recommended"), true,
            () => Dispatch(new { type = "apply_recommended_luminance" })));

        var swatchInfo = new StackPanel { Spacing = 6, VerticalAlignment = VerticalAlignment.Center };
        swatchInfo.Children.Add(new TextBlock { Text = $"CIE 1931 xy: {xyStr}   ·   CIE 1976 u'v': {uvStr}", Foreground = new SolidColorBrush(Colors.White) });
        swatchInfo.Children.Add(new TextBlock { Text = $"{labStr}   ·   {s.SpotLux:F0} lx", FontSize = 12, Foreground = new SolidColorBrush(Colors.LightGray) });
        swatchInfo.Children.Add(adviceRow);

        var swatchInner = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 16 };
        swatchInner.Children.Add(swatchPair);
        swatchInner.Children.Add(swatchInfo);
        ContentHost.Children.Add(new Border
        {
            Padding = new Thickness(14),
            CornerRadius = new CornerRadius(10),
            Background = new SolidColorBrush(Color.FromArgb(0xFF, 0x1C, 0x1C, 0x1C)),
            RequestedTheme = ElementTheme.Dark,
            Child = swatchInner
        });

        var btns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        btns.Children.Add(MakeButton(s.T("spot-action-measure"), true, () => Dispatch(new { type = "spot_simulate_reading" })));
        btns.Children.Add(MakeButton(s.T("spot-action-set-ref"), false, () => Dispatch(new { type = "spot_set_reference" })));
        btns.Children.Add(MakeButton(s.SpotAmbientMode ? s.T("spot-mode-ambient") : s.T("spot-mode-emissive"), false, () => Dispatch(new { type = "spot_toggle_ambient" })));
        btns.Children.Add(MakeButton(s.T("spot-continuous"), s.SpotContinuousMode, () => Dispatch(new { type = "spot_toggle_continuous" })));
        btns.Children.Add(MakeButton(s.T("spot-action-run-live"), false, () => Dispatch(new { type = "start_live_spotread" })));

        ContentHost.Children.Add(MakeCard(s, s.T("spot-section-live"),
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("spot_spd", 720, 196), 720, 196),
            btns));
    }

    private void BuildProfilesPage(UiSnapshotDto s)
    {
        var subTabs = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        subTabs.Children.Add(MakeButton(s.T("profiles-subtab-inspector"), s.ProfilesSubtab != "lut3d",
            () => Dispatch(new { type = "set_profiles_subtab", tab = "inspector" })));
        subTabs.Children.Add(MakeButton(s.T("profiles-subtab-lut3d"), s.ProfilesSubtab == "lut3d",
            () => Dispatch(new { type = "set_profiles_subtab", tab = "lut3d" })));
        ContentHost.Children.Add(subTabs);

        if (s.ProfilesSubtab == "lut3d")
        {
            var srcCombo = new ComboBox { Header = s.T("profiles-lut-source"), MinWidth = 170 };
            var srcIds = new[] { "rec709", "srgb", "display_p3", "rec2020" };
            srcCombo.Items.Add("Rec.709"); srcCombo.Items.Add("sRGB"); srcCombo.Items.Add("Display P3"); srcCombo.Items.Add("Rec.2020");
            srcCombo.SelectedIndex = Math.Max(0, Array.IndexOf(srcIds, s.LutSourceSpace));
            srcCombo.SelectionChanged += (_, _) =>
            {
                if (srcCombo.SelectedIndex >= 0 && srcIds[srcCombo.SelectedIndex] != s.LutSourceSpace)
                    Dispatch(new { type = "set_lut_source_space", space = srcIds[srcCombo.SelectedIndex] });
            };

            var gridCombo = new ComboBox { Header = s.T("profiles-lut-grid"), MinWidth = 140 };
            var gridVals = new byte[] { 17, 33, 65 };
            foreach (var g in gridVals) gridCombo.Items.Add($"{g}×{g}×{g}");
            gridCombo.SelectedIndex = Math.Max(0, Array.IndexOf(gridVals, s.LutGridSize));
            gridCombo.SelectionChanged += (_, _) =>
            {
                if (gridCombo.SelectedIndex >= 0 && gridVals[gridCombo.SelectedIndex] != s.LutGridSize)
                    Dispatch(new { type = "set_lut_grid_size", size = gridVals[gridCombo.SelectedIndex] });
            };

            var intentCombo = new ComboBox { Header = s.T("profiles-lut-intent"), MinWidth = 150 };
            var intentIds = new[] { "perceptual", "relative", "absolute" };
            intentCombo.Items.Add("Perceptual"); intentCombo.Items.Add("Relative"); intentCombo.Items.Add("Absolute");
            intentCombo.SelectedIndex = Math.Max(0, Array.IndexOf(intentIds, s.LutIntent));
            intentCombo.SelectionChanged += (_, _) =>
            {
                if (intentCombo.SelectedIndex >= 0 && intentIds[intentCombo.SelectedIndex] != s.LutIntent)
                    Dispatch(new { type = "set_lut_intent", intent = intentIds[intentCombo.SelectedIndex] });
            };

            var lutRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
            lutRow.Children.Add(srcCombo);
            lutRow.Children.Add(gridCombo);
            lutRow.Children.Add(intentCombo);

            ContentHost.Children.Add(MakeCard(s, s.T("profiles-section-lut3d"),
                new TextBlock { Text = s.T("profiles-lut-note"), FontSize = 12, Opacity = 0.78, TextWrapping = TextWrapping.Wrap },
                lutRow,
                MakeAsyncButton(s.T("profiles-lut-export"), true, async () =>
                {
                    var p = await PickSaveFileAsync($"{s.LutSourceSpace}_{s.LutGridSize}cube", "3D LUT (.cube)", ".cube");
                    if (p is not null) Dispatch(new { type = "export_cube_lut", path = p });
                })));
            return;
        }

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
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("profile_dual_cie", 360, 220), 360, 220));
        charts.Children.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("profile_trc", 360, 220), 360, 220));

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
            new TextBlock { Text = s.ArgyllStatus, FontWeight = FontWeights.SemiBold },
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
        var themePicker = new ComboBox { Header = s.T("theme-label"), MinWidth = 220 };
        themePicker.Items.Add(s.T("theme-system"));
        themePicker.Items.Add(s.T("theme-light"));
        themePicker.Items.Add(s.T("theme-dark"));
        themePicker.Items.Add(s.T("theme-neutral-gray"));
        var tIdx = Array.IndexOf(ThemeSlugs, s.ThemeMode);
        themePicker.SelectedIndex = tIdx >= 0 ? tIdx : 0;
        themePicker.SelectionChanged += (_, _) =>
        {
            if (themePicker.SelectedIndex >= 0 && ThemeSlugs[themePicker.SelectedIndex] != s.ThemeMode)
                Dispatch(new { type = "set_theme_mode", mode = ThemeSlugs[themePicker.SelectedIndex] });
        };

        var oled = new ToggleSwitch { Header = s.OledPanelGuard ? s.T("display-oled-on") : s.T("display-oled-off"), IsOn = s.OledPanelGuard };
        oled.Toggled += (_, _) => { if (oled.IsOn != s.OledPanelGuard) Dispatch(new { type = "toggle_oled_guard" }); };

        var skipOsd = new ToggleSwitch { Header = s.T("display-wizard-skip-osd"), IsOn = s.SkipOsdTuning };
        skipOsd.Toggled += (_, _) => { if (skipOsd.IsOn != s.SkipOsdTuning) Dispatch(new { type = "set_skip_osd_tuning", skip = skipOsd.IsOn }); };

        var autoDep = new ToggleSwitch { Header = s.T("display-wizard-auto-deploy"), IsOn = s.AutoDeployOnPass };
        autoDep.Toggled += (_, _) => { if (autoDep.IsOn != s.AutoDeployOnPass) Dispatch(new { type = "set_auto_deploy_on_pass", enabled = autoDep.IsOn }); };

        var vcgt = new ToggleSwitch { Header = s.T("settings-vcgt-guard"), IsOn = s.VcgtTrayGuardActive };
        vcgt.Toggled += (_, _) => { if (vcgt.IsOn != s.VcgtTrayGuardActive) Dispatch(new { type = "toggle_vcgt_guard" }); };

        ContentHost.Children.Add(MakeCard(s, s.T("settings-section-general"),
            themePicker,
            oled,
            skipOsd,
            autoDep,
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
