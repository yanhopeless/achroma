using Microsoft.UI;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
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
    private string _lastPageKey = "";
    private string _lastLocale = "";
    private int? _draggingCorner;
    private Point? _lastPanPoint;
    private int _spotTickCount;
    private string _profileFilter = "";
    private bool _hudOpen;
    private TextBlock? _hudSummaryText;
    private TextBlock? _hudGuidanceText;
    private TextBlock? _hudRLabel;
    private TextBlock? _hudGLabel;
    private TextBlock? _hudBLabel;
    private ProgressBar? _hudRBar;
    private ProgressBar? _hudGBar;
    private ProgressBar? _hudBBar;
    private Button? _hudOsdDoneBtn;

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
            if (_session.Snapshot.LiveJobRunning || _session.Snapshot.InstallingArgyll)
            {
                var wasOsd = _session.Snapshot.AutoCalStage == "osd_confirm";
                if (_session.PollJob())
                {
                    var s = _session.Snapshot;
                    if (_hudOpen) UpdateHudWidgets(s);
                    Render();
                    if (!wasOsd && s.AutoCalStage == "osd_confirm" && !_hudOpen)
                    {
                        _ = ShowTuningHudAsync(s);
                    }
                }
                if (_session.Snapshot.SpotContinuousMode
                    && _session.Snapshot.Route == "spot"
                    && _session.Snapshot.LiveJobLabel == "spotread")
                {
                    _spotTickCount++;
                    if (_spotTickCount >= 7)
                    {
                        _spotTickCount = 0;
                        Dispatch(new { type = "send_pty_key", key = "Space" });
                    }
                }
            }
            else if (_session.Snapshot.SpotContinuousMode && _session.Snapshot.Route == "spot")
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
        var wasOsd = _session.Snapshot.AutoCalStage == "osd_confirm";
        _session.Dispatch(cmd);
        if (_hudOpen) UpdateHudWidgets(_session.Snapshot);
        Render();
        if (!wasOsd && _session.Snapshot.AutoCalStage == "osd_confirm" && !_hudOpen)
        {
            _ = ShowTuningHudAsync(_session.Snapshot);
        }
    }

    private void OnRescanAccelerator(KeyboardAccelerator sender, KeyboardAcceleratorInvokedEventArgs args)
    {
        Dispatch(new { type = "rescan_environment" });
        args.Handled = true;
    }

    private void OnHudAccelerator(KeyboardAccelerator sender, KeyboardAcceleratorInvokedEventArgs args)
    {
        if (!_hudOpen) _ = ShowTuningHudAsync(_session.Snapshot);
        args.Handled = true;
    }

    private void OnEscapeAccelerator(KeyboardAccelerator sender, KeyboardAcceleratorInvokedEventArgs args)
    {
        if (_session.Snapshot.LiveJobRunning)
        {
            Dispatch(new { type = "send_pty_key", key = "Esc" });
            args.Handled = true;
        }
    }

    private void OnThemeComboChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_updatingTheme) return;
        var idx = ThemeCombo.SelectedIndex;
        if (idx >= 0 && idx < ThemeSlugs.Length && ThemeSlugs[idx] != _session.Snapshot.ThemeMode)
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

    private void UpdateHudWidgets(UiSnapshotDto s)
    {
        var badge = s.TuningIsLive ? s.T("badge-live-data") : s.T("badge-sample-data");
        if (_hudSummaryText is not null)
        {
            _hudSummaryText.Text = $"{s.T("hud-luminance")}: {s.TuningLuminanceNits:F1} cd/m²  ·  {s.T("hud-cct")}: {s.TuningCctK:F0} K  ·  {s.T("hud-de")}: {s.TuningDeltaE:F2}  ({badge})";
        }
        if (_hudGuidanceText is not null)
        {
            var targetK = (double)(s.DisplayWhitePointK ?? 6500);
            _hudGuidanceText.Text = !s.TuningIsLive
                ? s.T("hud-waiting-live")
                : s.TuningDeltaE <= 1.0
                    ? s.T("hud-hint-ok")
                    : s.TuningCctK > targetK + 80.0
                        ? s.T("hud-hint-cool")
                        : s.TuningCctK < targetK - 80.0
                            ? s.T("hud-hint-warm")
                            : s.T("hud-hint-ok");
        }
        if (_hudRLabel is not null) _hudRLabel.Text = $"R: {s.TuningRPct:+0.0;-0.0;0.0}%";
        if (_hudGLabel is not null) _hudGLabel.Text = $"G: {s.TuningGPct:+0.0;-0.0;0.0}%";
        if (_hudBLabel is not null) _hudBLabel.Text = $"B: {s.TuningBPct:+0.0;-0.0;0.0}%";
        if (_hudRBar is not null) _hudRBar.Value = Math.Clamp(s.TuningRPct, -5, 5);
        if (_hudGBar is not null) _hudGBar.Value = Math.Clamp(s.TuningGPct, -5, 5);
        if (_hudBBar is not null) _hudBBar.Value = Math.Clamp(s.TuningBPct, -5, 5);
        if (_hudOsdDoneBtn is not null)
        {
            _hudOsdDoneBtn.Visibility = s.AutoCalStage == "osd_confirm" ? Visibility.Visible : Visibility.Collapsed;
        }
    }

    private async Task ShowTuningHudAsync(UiSnapshotDto s)
    {
        if (_hudOpen) return;
        _hudOpen = true;
        try
        {
            var body = new StackPanel { Spacing = 10, MinWidth = 440 };
            _hudSummaryText = new TextBlock { FontWeight = FontWeights.SemiBold, TextWrapping = TextWrapping.Wrap };
            _hudGuidanceText = new TextBlock { FontSize = 12, Opacity = 0.85, TextWrapping = TextWrapping.Wrap };
            _hudRLabel = new TextBlock();
            _hudGLabel = new TextBlock();
            _hudBLabel = new TextBlock();
            _hudRBar = new ProgressBar { Minimum = -5, Maximum = 5 };
            _hudGBar = new ProgressBar { Minimum = -5, Maximum = 5 };
            _hudBBar = new ProgressBar { Minimum = -5, Maximum = 5 };

            body.Children.Add(_hudSummaryText);
            body.Children.Add(_hudGuidanceText);
            body.Children.Add(_hudRLabel);
            body.Children.Add(_hudRBar);
            body.Children.Add(_hudGLabel);
            body.Children.Add(_hudGBar);
            body.Children.Add(_hudBLabel);
            body.Children.Add(_hudBBar);

            var osdRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6 };
            osdRow.Children.Add(MakeButton(s.T("hud-osd-black"), false, () => Dispatch(new { type = "send_pty_key", key = "1\n" })));
            osdRow.Children.Add(MakeButton(s.T("hud-osd-white-point"), false, () => Dispatch(new { type = "send_pty_key", key = "2\n" })));
            osdRow.Children.Add(MakeButton(s.T("hud-osd-white-level"), false, () => Dispatch(new { type = "send_pty_key", key = "3\n" })));
            osdRow.Children.Add(MakeButton(s.T("hud-osd-check-all"), false, () => Dispatch(new { type = "send_pty_key", key = "6\n" })));
            body.Children.Add(osdRow);

            var ptyRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            ptyRow.Children.Add(MakeButton(s.T("pty-key-space"), true, () => Dispatch(new { type = "send_pty_key", key = "Space" })));
            ptyRow.Children.Add(MakeButton(s.T("pty-key-continue"), false, () => Dispatch(new { type = "send_pty_key", key = "7" })));
            _hudOsdDoneBtn = MakeButton(s.T("display-wizard-osd-done"), true, () => Dispatch(new { type = "confirm_osd_tuning_done" }));
            ptyRow.Children.Add(_hudOsdDoneBtn);
            ptyRow.Children.Add(MakeButton(s.T("pty-key-esc"), false, () => Dispatch(new { type = "send_pty_key", key = "Esc" })));
            body.Children.Add(ptyRow);

            UpdateHudWidgets(s);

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
        finally
        {
            _hudOpen = false;
            _hudSummaryText = null;
            _hudGuidanceText = null;
            _hudRLabel = null;
            _hudGLabel = null;
            _hudBLabel = null;
            _hudRBar = null;
            _hudGBar = null;
            _hudBBar = null;
            _hudOsdDoneBtn = null;
        }
    }

    private void Render()
    {
        var s = _session.Snapshot;

        var pageKey = $"{s.Route}:{s.DisplaySubtab}:{s.ProfilesSubtab}";
        var pageChanged = _lastPageKey != pageKey;
        var targetOffset = pageChanged ? 0.0 : MainScroller.VerticalOffset;
        _lastPageKey = pageKey;

        switch (s.ThemeMode)
        {
            case "light":
                RootGrid.RequestedTheme = ElementTheme.Light;
                SystemBackdrop = _mica;
                RootGrid.Background = new SolidColorBrush(Color.FromArgb(0xF0, 0xF4, 0xF6, 0xF9));
                break;
            case "dark":
                RootGrid.RequestedTheme = ElementTheme.Dark;
                SystemBackdrop = _mica;
                RootGrid.Background = new SolidColorBrush(Color.FromArgb(0xF2, 0x13, 0x16, 0x1B));
                break;
            case "neutral_gray":
                RootGrid.RequestedTheme = ElementTheme.Dark;
                SystemBackdrop = null;
                RootGrid.Background = new SolidColorBrush(Color.FromArgb(0xFF, 0x1C, 0x1C, 0x1C));
                break;
            default:
                RootGrid.RequestedTheme = ElementTheme.Default;
                SystemBackdrop = _mica;
                RootGrid.Background = s.ChartDarkMode
                    ? new SolidColorBrush(Color.FromArgb(0xF2, 0x13, 0x16, 0x1B))
                    : new SolidColorBrush(Color.FromArgb(0xF0, 0xF4, 0xF6, 0xF9));
                break;
        }

        // Rebuild ThemeCombo items ONLY when locale actually changes (never disrupts open dropdown!)
        if (_lastLocale != s.Locale)
        {
            _lastLocale = s.Locale;
            _updatingTheme = true;
            ThemeCombo.Items.Clear();
            ThemeCombo.Items.Add(s.T("theme-system"));
            ThemeCombo.Items.Add(s.T("theme-light"));
            ThemeCombo.Items.Add(s.T("theme-dark"));
            ThemeCombo.Items.Add(s.T("theme-neutral-gray"));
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
        }

        var themeIdx = Array.IndexOf(ThemeSlugs, s.ThemeMode);
        if (themeIdx >= 0 && ThemeCombo.SelectedIndex != themeIdx)
        {
            _updatingTheme = true;
            ThemeCombo.SelectedIndex = themeIdx;
            _updatingTheme = false;
        }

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
        ContentHost.HorizontalAlignment = HorizontalAlignment.Stretch;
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

        DispatcherQueue.TryEnqueue(() => MainScroller.ChangeView(null, targetOffset, null, true));
    }

    private static (Brush Bg, Brush Stroke) StudioCardBrushes(UiSnapshotDto s)
    {
        if (s.EffectiveNeutralGray)
        {
            return (
                new SolidColorBrush(Color.FromArgb(0xFF, 0x24, 0x24, 0x24)),
                new SolidColorBrush(Color.FromArgb(0xFF, 0x35, 0x35, 0x35))
            );
        }
        if (s.ChartDarkMode)
        {
            return (
                new SolidColorBrush(Color.FromArgb(0xFF, 0x1B, 0x1F, 0x27)),
                new SolidColorBrush(Color.FromArgb(0xFF, 0x2A, 0x30, 0x3D))
            );
        }
        return (
            new SolidColorBrush(Color.FromArgb(0xFF, 0xFF, 0xFF, 0xFF)),
            new SolidColorBrush(Color.FromArgb(0xFF, 0xE2, 0xE8, 0xF0))
        );
    }

    private Grid MakeKpiGrid(UiSnapshotDto s, params (string Label, string Value, bool? Passed)[] items)
    {
        var grid = new Grid { ColumnSpacing = 12, HorizontalAlignment = HorizontalAlignment.Stretch };
        var (bg, stroke) = StudioCardBrushes(s);

        for (var i = 0; i < items.Length; i++)
        {
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            var (label, value, passed) = items[i];
            var sp = new StackPanel { Spacing = 4 };
            sp.Children.Add(new TextBlock
            {
                Text = label,
                FontSize = 11,
                FontWeight = FontWeights.SemiBold,
                Opacity = 0.68,
                TextTrimming = TextTrimming.CharacterEllipsis
            });
            var valTb = new TextBlock
            {
                Text = value,
                FontSize = 16,
                FontWeight = FontWeights.Bold,
                TextTrimming = TextTrimming.CharacterEllipsis
            };
            if (passed.HasValue)
            {
                valTb.Foreground = new SolidColorBrush(passed.Value
                    ? Color.FromArgb(0xFF, 0x16, 0xA3, 0x4A)
                    : Color.FromArgb(0xFF, 0xDC, 0x26, 0x26));
            }
            sp.Children.Add(valTb);
            var card = new Border
            {
                Padding = new Thickness(14, 11, 14, 11),
                CornerRadius = new CornerRadius(10),
                BorderThickness = new Thickness(1),
                BorderBrush = stroke,
                Background = bg,
                Child = sp
            };
            Grid.SetColumn(card, i);
            grid.Children.Add(card);
        }
        return grid;
    }

    private Border MakeSegmentedBar(UiSnapshotDto s, params (string Label, bool Active, Action OnClick)[] items)
    {
        var panel = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 4 };
        var activeBg = s.EffectiveNeutralGray
            ? new SolidColorBrush(Color.FromArgb(0xFF, 0x34, 0x34, 0x38))
            : (Brush)Application.Current.Resources["CardBackgroundFillColorDefaultBrush"];
        var containerBg = s.EffectiveNeutralGray
            ? new SolidColorBrush(Color.FromArgb(0xFF, 0x22, 0x22, 0x25))
            : (Brush)Application.Current.Resources["SubtleFillColorSecondaryBrush"];

        foreach (var (label, active, onClick) in items)
        {
            var btn = new Button
            {
                Content = label,
                BorderThickness = new Thickness(active ? 1 : 0),
                Background = active ? activeBg : new SolidColorBrush(Colors.Transparent),
                FontWeight = active ? FontWeights.SemiBold : FontWeights.Normal,
                Padding = new Thickness(14, 6, 14, 6)
            };
            if (!active)
            {
                btn.Click += (_, _) => onClick();
            }
            panel.Children.Add(btn);
        }

        return new Border
        {
            HorizontalAlignment = HorizontalAlignment.Left,
            Padding = new Thickness(3),
            CornerRadius = new CornerRadius(8),
            Background = containerBg,
            Child = panel
        };
    }

    private Grid MakeTwoColGrid(UIElement left, UIElement right)
    {
        var g = new Grid { ColumnSpacing = 14, HorizontalAlignment = HorizontalAlignment.Stretch };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        Grid.SetColumn(left as FrameworkElement, 0);
        Grid.SetColumn(right as FrameworkElement, 1);
        g.Children.Add(left);
        g.Children.Add(right);
        return g;
    }

    private Border MakeCard(UiSnapshotDto s, string title, params UIElement[] children)
    {
        var panel = new StackPanel { Spacing = 10 };
        panel.Children.Add(new TextBlock { Text = title, FontWeight = FontWeights.SemiBold, FontSize = 15 });
        foreach (var child in children) panel.Children.Add(child);

        var (bg, stroke) = StudioCardBrushes(s);

        return new Border
        {
            Padding = new Thickness(16),
            CornerRadius = new CornerRadius(12),
            BorderThickness = new Thickness(1),
            BorderBrush = stroke,
            Background = bg,
            HorizontalAlignment = HorizontalAlignment.Stretch,
            Child = panel
        };
    }

    private Button MakeButton(string label, bool accent, Action onClick)
    {
        var btn = new Button { Content = label };
        if (accent)
        {
            if (_session.Snapshot.EffectiveNeutralGray)
            {
                btn.Background = new SolidColorBrush(Color.FromArgb(0xFF, 0xDA, 0xDA, 0xDA));
                btn.Foreground = new SolidColorBrush(Color.FromArgb(0xFF, 0x14, 0x14, 0x14));
                btn.FontWeight = FontWeights.SemiBold;
            }
            else
            {
                btn.Background = new SolidColorBrush(_session.Snapshot.ChartDarkMode
                    ? Color.FromArgb(0xFF, 0x3B, 0x82, 0xF6)
                    : Color.FromArgb(0xFF, 0x25, 0x63, 0xEB));
                btn.Foreground = new SolidColorBrush(Colors.White);
                btn.FontWeight = FontWeights.SemiBold;
            }
        }
        btn.Click += (_, _) => onClick();
        return btn;
    }

    private Button MakeAsyncButton(string label, bool accent, Func<Task> onClick)
    {
        var btn = new Button { Content = label };
        if (accent)
        {
            if (_session.Snapshot.EffectiveNeutralGray)
            {
                btn.Background = new SolidColorBrush(Color.FromArgb(0xFF, 0xDA, 0xDA, 0xDA));
                btn.Foreground = new SolidColorBrush(Color.FromArgb(0xFF, 0x14, 0x14, 0x14));
                btn.FontWeight = FontWeights.SemiBold;
            }
            else
            {
                btn.Background = new SolidColorBrush(_session.Snapshot.ChartDarkMode
                    ? Color.FromArgb(0xFF, 0x3B, 0x82, 0xF6)
                    : Color.FromArgb(0xFF, 0x25, 0x63, 0xEB));
                btn.Foreground = new SolidColorBrush(Colors.White);
                btn.FontWeight = FontWeights.SemiBold;
            }
        }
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

    private static string WizardStageLabel(UiSnapshotDto s) => s.AutoCalStage switch
    {
        "dispcal" => s.T("wizard-stage-dispcal"),
        "osd_confirm" => s.T("wizard-stage-osd-confirm"),
        "dispread" => s.T("wizard-stage-dispread"),
        "colprof" => s.T("wizard-stage-colprof"),
        "profcheck" => s.T("wizard-stage-profcheck"),
        "deploying" => s.T("wizard-stage-deploying"),
        "completed" => s.T("wizard-stage-completed"),
        "failed" => s.T("wizard-stage-failed"),
        _ => s.T("wizard-stage-idle")
    };

    private void BuildDisplayPage(UiSnapshotDto s)
    {
        // Sleek Segmented Sub-Tab bar
        ContentHost.Children.Add(MakeSegmentedBar(s,
            (s.T("display-subtab-calibrate"), s.DisplaySubtab != "uniformity", () => Dispatch(new { type = "set_display_subtab", tab = "calibrate" })),
            (s.T("display-subtab-uniformity"), s.DisplaySubtab == "uniformity", () => Dispatch(new { type = "set_display_subtab", tab = "uniformity" }))));

        var verified = !string.IsNullOrEmpty(s.VerifyWorstPatch);
        // Responsive 4-Column KPI Strip
        ContentHost.Children.Add(MakeKpiGrid(s,
            (s.T("hud-luminance"), $"{s.TuningLuminanceNits:F1} cd/m²", null),
            (s.T("hud-cct"), $"{s.TuningCctK:F0} K", null),
            ("ΔE2000", verified ? $"{s.VerifyMeanDe:F2} · {(s.VerifyPassed ? s.T("verify-pass") : s.T("verify-fail"))}" : s.T("verify-pending"), verified ? s.VerifyPassed : (bool?)null),
            (s.T("kpi-gamut"), $"{s.SrgbCoveragePct:F0}% / {s.P3CoveragePct:F0}%", null)));

        if (s.DisplaySubtab == "uniformity")
        {
            BuildDisplayUniformitySection(s);
            return;
        }

        if (!s.ArgyllReady)
        {
            var obBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            var obDl = MakeButton(s.T("instruments-action-download"), true, () => Dispatch(new { type = "download_official_argyll" }));
            obDl.IsEnabled = !s.InstallingArgyll;
            obBtns.Children.Add(obDl);
            obBtns.Children.Add(MakeButton(s.T("nav-instruments"), false, () => Dispatch(new { type = "navigate", route = "instruments" })));
            ContentHost.Children.Add(MakeCard(s, s.T("onboarding-title"),
                new TextBlock { Text = s.T("onboarding-body"), FontSize = 12, Opacity = 0.85, TextWrapping = TextWrapping.Wrap },
                obBtns));
        }

        // 1-Click Auto Closed-Loop Calibration Wizard
        var wizRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        var startWizBtn = MakeButton(s.T("display-wizard-start"), !s.LiveJobRunning,
            () => Dispatch(new { type = "start_auto_calibration" }));
        startWizBtn.IsEnabled = !s.LiveJobRunning;
        wizRow.Children.Add(startWizBtn);
        if (s.AutoCalStage == "osd_confirm")
        {
            wizRow.Children.Add(MakeButton(s.T("display-wizard-osd-done"), true,
                () => Dispatch(new { type = "confirm_osd_tuning_done" })));
        }
        wizRow.Children.Add(MakeAsyncButton(s.T("display-action-hud"), false, () => ShowTuningHudAsync(s)));
        if (s.LiveJobRunning)
        {
            wizRow.Children.Add(MakeButton(s.T("display-wizard-cancel"), false,
                () => Dispatch(new { type = "cancel_auto_calibration" })));
        }

        var skipOsd = new ToggleSwitch { Header = s.T("display-wizard-skip-osd"), IsOn = s.SkipOsdTuning };
        skipOsd.Toggled += (_, _) => { if (skipOsd.IsOn != s.SkipOsdTuning) Dispatch(new { type = "set_skip_osd_tuning", skip = skipOsd.IsOn }); };
        var autoDep = new ToggleSwitch { Header = s.T("display-wizard-auto-deploy"), IsOn = s.AutoDeployOnPass };
        autoDep.Toggled += (_, _) => { if (autoDep.IsOn != s.AutoDeployOnPass) Dispatch(new { type = "set_auto_deploy_on_pass", enabled = autoDep.IsOn }); };

        var wizCard = MakeCard(s, s.T("display-section-wizard"),
            new TextBlock { Text = $"{s.PrimaryDisplay} · {s.ConnectedInstrument ?? s.T("status-no-instrument")}", FontSize = 12, Opacity = 0.78 },
            new ProgressBar { Minimum = 0, Maximum = 5, Value = s.AutoCalStepIndex },
            new TextBlock { Text = $"{s.AutoCalStepIndex}/5 · {WizardStageLabel(s)}", FontSize = 12, Opacity = 0.78 },
            wizRow,
            MakeTwoColGrid(skipOsd, autoDep));

        var cieHeroCard = MakeCard(s, s.CieUseUv1976 ? "CIE 1976 u'v'" : "CIE 1931 xy",
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("display_cie", 420, 224), 420, 224));

        // 2-Column Hero Bento Deck: Wizard + Live CIE Gamut ABOVE THE FOLD
        ContentHost.Children.Add(MakeTwoColGrid(wizCard, cieHeroCard));

        // Targets card (clean 2-column responsive layout, zero overflow!)
        var presetCombo = new ComboBox { Header = s.T("display-target-preset"), HorizontalAlignment = HorizontalAlignment.Stretch };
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

        var qualCombo = new ComboBox { Header = s.T("display-target-quality"), HorizontalAlignment = HorizontalAlignment.Stretch };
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

        var kelvinBox = new TextBox { Header = s.T("display-target-wp"), Text = s.DisplayWhitePointK?.ToString() ?? "6500", Width = 120 };
        var kelvinRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        kelvinRow.Children.Add(kelvinBox);
        kelvinRow.Children.Add(MakeButton("K", false, () =>
        {
            if (uint.TryParse(kelvinBox.Text, out var k)) Dispatch(new { type = "set_display_white_point", kelvin = (uint?)k });
        }));
        kelvinRow.Children.Add(MakeButton(s.T("curve-native"), false, () => Dispatch(new { type = "set_display_white_point", kelvin = (uint?)null })));

        var nitsBox = new TextBox { Header = s.T("display-target-lum"), Text = s.DisplayLuminanceNits.HasValue ? $"{s.DisplayLuminanceNits.Value:F0}" : "120", Width = 120 };
        var nitsRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        nitsRow.Children.Add(nitsBox);
        nitsRow.Children.Add(MakeButton("cd/m²", false, () =>
        {
            if (float.TryParse(nitsBox.Text, out var n)) Dispatch(new { type = "set_display_luminance", nits = (float?)n });
        }));
        nitsRow.Children.Add(MakeButton(s.T("curve-native"), false, () => Dispatch(new { type = "set_display_luminance", nits = (float?)null })));

        var xBox = new TextBox { Header = "CIE x", Text = s.DisplayWhiteX?.ToString("F4") ?? "0.3127", Width = 96 };
        var yBox = new TextBox { Header = "CIE y", Text = s.DisplayWhiteY?.ToString("F4") ?? "0.3290", Width = 96 };
        var xyRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        xyRow.Children.Add(xBox);
        xyRow.Children.Add(yBox);
        xyRow.Children.Add(MakeButton("xy", false, () =>
        {
            if (double.TryParse(xBox.Text, out var x) && double.TryParse(yBox.Text, out var y))
                Dispatch(new { type = "set_display_white_xy", x = (double?)x, y = (double?)y });
        }));

        var curveCombo = new ComboBox { Header = s.T("display-target-curve"), MinWidth = 148 };
        var curveIds = new[] { "gamma22", "srgb", "lstar", "bt1886", "pq", "hlg", "native" };
        curveCombo.Items.Add("Gamma 2.2"); curveCombo.Items.Add("sRGB"); curveCombo.Items.Add("L*"); curveCombo.Items.Add("BT.1886"); curveCombo.Items.Add(s.T("curve-pq")); curveCombo.Items.Add(s.T("curve-hlg")); curveCombo.Items.Add(s.T("curve-native"));
        var cIdx = Array.IndexOf(curveIds, s.DisplayToneCurve);
        curveCombo.SelectedIndex = cIdx >= 0 ? cIdx : 0;
        curveCombo.SelectionChanged += (_, _) =>
        {
            if (curveCombo.SelectedIndex >= 0 && curveIds[curveCombo.SelectedIndex] != s.DisplayToneCurve)
                Dispatch(new { type = "set_display_tone_curve", curve = curveIds[curveCombo.SelectedIndex] });
        };
        var gammaBox = new TextBox { Header = s.T("display-target-gamma"), Text = "2.2", Width = 84 };
        var curveRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        curveRow.Children.Add(curveCombo);
        curveRow.Children.Add(gammaBox);
        curveRow.Children.Add(MakeButton("γ", false, () =>
        {
            if (float.TryParse(gammaBox.Text, out var g)) Dispatch(new { type = "set_display_custom_gamma", gamma = g });
        }));

        var modeCombo = new ComboBox { Header = s.T("display-mode-flag"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var modeIds = new[] { "", "l", "c", "r" };
        modeCombo.Items.Add("Auto"); modeCombo.Items.Add("LCD (-yl)"); modeCombo.Items.Add("CRT/OLED (-yc)"); modeCombo.Items.Add("Refresh (-yr)");
        modeCombo.SelectedIndex = Math.Max(0, Array.IndexOf(modeIds, s.DisplayModeFlag));
        modeCombo.SelectionChanged += (_, _) =>
        {
            if (modeCombo.SelectedIndex >= 0 && modeIds[modeCombo.SelectedIndex] != s.DisplayModeFlag)
                Dispatch(new { type = "set_display_mode_flag", mode = modeIds[modeCombo.SelectedIndex] });
        };

        var patchCntCombo = new ComboBox { Header = s.T("display-patch-count"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var patchCnts = new uint[] { 32, 64, 128, 256, 512 };
        foreach (var pc in patchCnts) patchCntCombo.Items.Add(pc.ToString());
        patchCntCombo.SelectedIndex = Math.Max(0, Array.IndexOf(patchCnts, s.DisplayPatchCount));
        patchCntCombo.SelectionChanged += (_, _) =>
        {
            if (patchCntCombo.SelectedIndex >= 0 && patchCnts[patchCntCombo.SelectedIndex] != s.DisplayPatchCount)
                Dispatch(new { type = "set_display_patch_count", count = patchCnts[patchCntCombo.SelectedIndex] });
        };

        var algoCombo = new ComboBox { Header = s.T("display-colprof-algo"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var algoIds = new[] { "single_curve_matrix", "curves_matrix", "xyz_lut", "lab_lut" };
        algoCombo.Items.Add("Single Curve+Matrix (-as)"); algoCombo.Items.Add("Curves+Matrix (-ag)"); algoCombo.Items.Add("XYZ LUT (-ax)"); algoCombo.Items.Add("Lab LUT (-al)");
        algoCombo.SelectedIndex = Math.Max(0, Array.IndexOf(algoIds, s.DisplayColprofAlgorithm));
        algoCombo.SelectionChanged += (_, _) =>
        {
            if (algoCombo.SelectedIndex >= 0 && algoIds[algoCombo.SelectedIndex] != s.DisplayColprofAlgorithm)
                Dispatch(new { type = "set_display_colprof_algorithm", algorithm = algoIds[algoCombo.SelectedIndex] });
        };

        var stdCombo = new ComboBox { Header = s.T("display-verify-standard"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var stdIds = new[] { "iso12646", "srgb", "display_p3", "rec709_bt1886", "iso12647_fogra" };
        stdCombo.Items.Add("ISO 12646"); stdCombo.Items.Add("sRGB"); stdCombo.Items.Add("Display P3"); stdCombo.Items.Add("Rec.709 / BT.1886"); stdCombo.Items.Add("ISO 12647 / FOGRA");
        stdCombo.SelectedIndex = Math.Max(0, Array.IndexOf(stdIds, s.VerificationStandard));
        stdCombo.SelectionChanged += (_, _) =>
        {
            if (stdCombo.SelectedIndex >= 0 && stdIds[stdCombo.SelectedIndex] != s.VerificationStandard)
                Dispatch(new { type = "set_verification_standard", standard = stdIds[stdCombo.SelectedIndex] });
        };

        var oled = new ToggleSwitch
        {
            Header = s.OledPanelGuard ? s.T("display-oled-on") : s.T("display-oled-off"),
            IsOn = s.OledPanelGuard
        };
        oled.Toggled += (_, _) => { if (oled.IsOn != s.OledPanelGuard) Dispatch(new { type = "toggle_oled_guard" }); };

        var indepVerify = new ToggleSwitch
        {
            Header = s.T("display-independent-verify"),
            IsOn = s.IndependentVerification
        };
        indepVerify.Toggled += (_, _) => { if (indepVerify.IsOn != s.IndependentVerification) Dispatch(new { type = "set_independent_verification", enabled = indepVerify.IsOn }); };

        var ccssRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        ccssRow.Children.Add(MakeAsyncButton(s.T("display-ccss-import"), false, async () =>
        {
            var p = await PickOpenFileAsync(".ccss", ".ccmx");
            if (p is not null) Dispatch(new { type = "import_display_ccss", path = p });
        }));
        ccssRow.Children.Add(MakeButton(s.T("display-ccmx-live"), false, () => Dispatch(new { type = "start_live_ccxxmake" })));
        ccssRow.Children.Add(MakeButton(s.T("display-oeminst"), false, () => Dispatch(new { type = "start_live_oeminst" })));
        if (s.DisplayCcssPath is not null)
        {
            ccssRow.Children.Add(MakeButton(s.T("display-ccss-clear"), false, () => Dispatch(new { type = "clear_display_ccss" })));
        }

        var targetItems = new List<UIElement>
        {
            MakeTwoColGrid(presetCombo, qualCombo),
            MakeTwoColGrid(kelvinRow, nitsRow),
            MakeTwoColGrid(xyRow, curveRow),
            MakeTwoColGrid(modeCombo, patchCntCombo),
            MakeTwoColGrid(algoCombo, stdCombo),
            MakeTwoColGrid(oled, indepVerify),
            ccssRow,
            new TextBlock { Text = s.DisplayCcmxSummary ?? s.DisplayCcssPath ?? s.DispcalCli, FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 12, IsTextSelectionEnabled = true }
        };
        if (s.Displays.Count > 1)
        {
            var monCombo = new ComboBox { Header = s.T("display-select-monitor"), HorizontalAlignment = HorizontalAlignment.Stretch };
            foreach (var d in s.Displays) monCombo.Items.Add($"{d.ModelName} ({d.Connector})");
            monCombo.SelectedIndex = Math.Clamp(s.SelectedDisplayIndex, 0, s.Displays.Count - 1);
            monCombo.SelectionChanged += (_, _) =>
            {
                if (monCombo.SelectedIndex >= 0 && monCombo.SelectedIndex != s.SelectedDisplayIndex)
                    Dispatch(new { type = "select_display", index = monCombo.SelectedIndex });
            };
            targetItems.Insert(0, monCombo);
        }
        ContentHost.Children.Add(MakeCard(s, s.T("display-section-target"), targetItems.ToArray()));

        // Manual 4-step pipeline
        var pipeRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        pipeRow.Children.Add(MakeButton(s.T("display-step-dispcal"), false, () => Dispatch(new { type = "start_live_dispcal" })));
        pipeRow.Children.Add(MakeButton(s.T("display-step-dispread"), false, () => Dispatch(new { type = "start_live_dispread" })));
        pipeRow.Children.Add(MakeButton(s.T("display-step-colprof"), false, () => Dispatch(new { type = "start_live_display_colprof" })));
        pipeRow.Children.Add(MakeButton(s.T("display-step-profcheck"), false, () => Dispatch(new { type = "start_live_display_profcheck" })));
        pipeRow.Children.Add(MakeButton(s.T("display-bypass-now"), false, () => Dispatch(new { type = "execute_calibration_bypass" })));
        if (s.LiveJobRunning)
        {
            pipeRow.Children.Add(MakeButton(s.T("display-step-stop"), false, () => Dispatch(new { type = "stop_live_job" })));
        }
        ContentHost.Children.Add(MakeCard(s, s.T("display-section-pipeline"), pipeRow));

        // 1D VCGT / TRC Card
        var trcCard = MakeCard(s, "1D VCGT / TRC",
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("display_trc", 820, 220), 820, 220));
        ContentHost.Children.Add(trcCard);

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
        exports.Children.Add(MakeAsyncButton(s.T("display-export-verify-csv"), false, async () =>
        {
            var path = await PickSaveFileAsync("achroma-patches", "CSV", ".csv");
            if (path is not null) Dispatch(new { type = "export_verification_csv", path });
        }));
        exports.Children.Add(MakeAsyncButton(s.T("display-export-verify-json"), false, async () =>
        {
            var path = await PickSaveFileAsync("achroma-verification", "JSON", ".json");
            if (path is not null) Dispatch(new { type = "export_verification_json", path });
        }));
        exports.Children.Add(MakeButton(s.CieUseUv1976 ? "CIE 1976 u'v'" : "CIE 1931 xy", false, () => Dispatch(new { type = "toggle_cie_mode" })));
        exports.Children.Add(MakeButton(s.T("display-action-terminal"), s.ShowTerminalDrawer, () => Dispatch(new { type = "toggle_terminal_drawer" })));

        ContentHost.Children.Add(MakeCard(s, s.T("display-section-verify"),
            new TextBlock { Text = !verified ? s.T("verify-pending") : $"ΔE2000 {s.VerifyMeanDe:F2} · P95 {s.VerifyP95De:F2} · Max {s.VerifyMaxDe:F2} ({s.VerifyWorstPatch}) · {(s.VerifyPassed ? s.T("verify-pass") : s.T("verify-fail"))}" },
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("delta_e_heatmap", 820, 114), 820, 114),
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("history_trend", 820, 134), 820, 134),
            exports));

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
        var toolbar = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
        toolbar.Children.Add(MakeSegmentedBar(s,
            (s.T("uniformity-grid-9"), s.UniformitySide == 3, () => Dispatch(new { type = "set_uniformity_grid_size", side = (byte)3 })),
            (s.T("uniformity-grid-25"), s.UniformitySide == 5, () => Dispatch(new { type = "set_uniformity_grid_size", side = (byte)5 }))));
        toolbar.Children.Add(MakeButton($"{s.T("uniformity-measure-cell")} ({s.UniformitySelectedRow + 1},{s.UniformitySelectedCol + 1})", true,
            () => Dispatch(new { type = "uniformity_measure_cell" })));
        toolbar.Children.Add(MakeButton(s.T("uniformity-measure-demo"), false,
            () => Dispatch(new { type = "uniformity_populate_demo" })));
        toolbar.Children.Add(MakeButton(s.T("uniformity-reset"), false,
            () => Dispatch(new { type = "uniformity_reset" })));

        const double uW = 780, uH = 340;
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

        ContentHost.Children.Add(MakeCard(s, s.T("uniformity-title"),
            new TextBlock { Text = $"Max ΔLum {s.UniformityMaxLumDeltaPct:F1}% · Max ΔE {s.UniformityMaxDe:F2} · {s.UniformityStatus} — {s.T("uniformity-criterion")}", FontSize = 12, Opacity = 0.8 },
            toolbar,
            canvas));
    }

    private void BuildPrinterPage(UiSnapshotDto s)
    {
        ContentHost.Children.Add(MakeKpiGrid(s,
            (s.T("printer-paper-size"), $"{s.PrinterPaperSize} · {s.PrinterPages}p", null),
            (s.T("kpi-space"), s.PrinterColorSpace.ToUpperInvariant(), null),
            (s.T("kpi-patches"), $"{s.PrinterTotalPatches} ({s.PrinterRowsPerPage}×{s.PrinterColsPerRow})", null),
            (s.T("kpi-progress"), $"{s.PrinterActiveRowLabel} ({s.PrinterCompletedRows}/{s.PrinterRowsPerPage})", null)));

        var nameBox = new TextBox { Text = s.PrinterProjectName, MinWidth = 320 };
        var nameRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        nameRow.Children.Add(nameBox);
        nameRow.Children.Add(MakeButton(s.T("spot-apply-recommended"), false, () => Dispatch(new { type = "set_printer_project_name", name = nameBox.Text })));

        var spaceCombo = new ComboBox { Header = s.T("printer-color-space"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var spaces = new[] { "rgb", "cmyk", "grayscale" };
        spaceCombo.Items.Add("RGB"); spaceCombo.Items.Add("CMYK"); spaceCombo.Items.Add(s.T("color-space-gray"));
        var spIdx = s.PrinterColorSpace.StartsWith("C", StringComparison.OrdinalIgnoreCase) ? 1
            : s.PrinterColorSpace.StartsWith("G", StringComparison.OrdinalIgnoreCase) ? 2 : 0;
        spaceCombo.SelectedIndex = spIdx;
        spaceCombo.SelectionChanged += (_, _) =>
        {
            if (spaceCombo.SelectedIndex >= 0 && spaceCombo.SelectedIndex != spIdx)
                Dispatch(new { type = "set_printer_color_space", space = spaces[spaceCombo.SelectedIndex] });
        };

        var paperCombo = new ComboBox { Header = s.T("printer-paper-size"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var papers = new[] { "A4", "Letter", "A3" };
        foreach (var p in papers) paperCombo.Items.Add(p);
        paperCombo.SelectedIndex = Math.Max(0, Array.IndexOf(papers, s.PrinterPaperSize));
        paperCombo.SelectionChanged += (_, _) =>
        {
            if (paperCombo.SelectedIndex >= 0 && papers[paperCombo.SelectedIndex] != s.PrinterPaperSize)
                Dispatch(new { type = "set_printer_paper_size", paper = papers[paperCombo.SelectedIndex] });
        };

        var instCombo = new ComboBox { Header = s.T("printer-instrument"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var insts = new[] { "i1", "CM", "SP" };
        instCombo.Items.Add("i1Pro"); instCombo.Items.Add("ColorMunki"); instCombo.Items.Add("SpyderPrint");
        instCombo.SelectedIndex = Math.Max(0, Array.IndexOf(insts, s.PrinterInstrumentCode));
        instCombo.SelectionChanged += (_, _) =>
        {
            if (instCombo.SelectedIndex >= 0 && insts[instCombo.SelectedIndex] != s.PrinterInstrumentCode)
                Dispatch(new { type = "set_printer_instrument", instrument = insts[instCombo.SelectedIndex] });
        };

        var patchCombo = new ComboBox { Header = s.T("printer-patches"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var counts = new uint[] { 210, 480, 960 };
        foreach (var c in counts) patchCombo.Items.Add(c.ToString());
        patchCombo.SelectedIndex = Math.Max(0, Array.IndexOf(counts, s.PrinterTotalPatches));
        patchCombo.SelectionChanged += (_, _) =>
        {
            if (patchCombo.SelectedIndex >= 0 && counts[patchCombo.SelectedIndex] != s.PrinterTotalPatches)
                Dispatch(new { type = "set_printer_patch_count", count = counts[patchCombo.SelectedIndex] });
        };

        var illCombo = new ComboBox { Header = s.T("printer-illuminant"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var ills = new[] { "D50", "D65" };
        foreach (var il in ills) illCombo.Items.Add(il);
        illCombo.SelectedIndex = Math.Max(0, Array.IndexOf(ills, s.PrinterIlluminant));
        illCombo.SelectionChanged += (_, _) =>
        {
            if (illCombo.SelectedIndex >= 0 && ills[illCombo.SelectedIndex] != s.PrinterIlluminant)
                Dispatch(new { type = "set_printer_illuminant", illuminant = ills[illCombo.SelectedIndex] });
        };

        var inkCombo = new ComboBox { Header = s.T("printer-ink-limit"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var inkVals = new uint[] { 220, 260, 280, 300, 320, 360, 400 };
        foreach (var iv in inkVals) inkCombo.Items.Add($"{iv}%");
        var inkIdx = Array.IndexOf(inkVals, s.PrinterInkLimit);
        inkCombo.SelectedIndex = inkIdx >= 0 ? inkIdx : 2;
        inkCombo.SelectionChanged += (_, _) =>
        {
            if (inkCombo.SelectedIndex >= 0 && inkVals[inkCombo.SelectedIndex] != s.PrinterInkLimit)
                Dispatch(new { type = "set_printer_ink_limit", limit = inkVals[inkCombo.SelectedIndex] });
        };
        inkCombo.IsEnabled = spIdx == 1;

        var fwaToggle = new ToggleSwitch { Header = s.T("printer-fwa-toggle"), IsOn = s.PrinterFwa };
        fwaToggle.Toggled += (_, _) => { if (fwaToggle.IsOn != s.PrinterFwa) Dispatch(new { type = "set_printer_fwa", enabled = fwaToggle.IsOn }); };

        var io = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        io.Children.Add(MakeAsyncButton(s.T("printer-action-export-tiff"), true, async () =>
        {
            var p = await PickSaveFileAsync("chart_untagged16", "16-bit TIFF", ".tif");
            if (p is not null) Dispatch(new { type = "export_untagged_chart_tiff", path = p });
        }));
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

        ContentHost.Children.Add(MakeCard(s, s.T("printer-section-chart"),
            nameRow,
            MakeTwoColGrid(spaceCombo, paperCombo),
            MakeTwoColGrid(instCombo, patchCombo),
            MakeTwoColGrid(illCombo, inkCombo),
            fwaToggle,
            io));

        const double gridW = 820, gridH = 240;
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
        stripBtns.Children.Add(MakeButton(s.T("printer-action-scan-ok"), false, () => Dispatch(new { type = "printer_simulate_strip_pass" })));
        stripBtns.Children.Add(MakeButton(s.T("printer-action-scan-err"), false, () => Dispatch(new { type = "printer_simulate_strip_speed_error" })));
        stripBtns.Children.Add(MakeButton(s.T("printer-action-white-tile"), false, () => Dispatch(new { type = "printer_calibrate_white_tile" })));
        ContentHost.Children.Add(MakeCard(s, s.T("printer-section-workbench"),
            new TextBlock { Text = s.PrinterStatusNote ?? s.T("printer-rescan-row-hint"), FontSize = 12, Opacity = 0.78 },
            stripCanvas,
            stripBtns));

        var pipe = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        pipe.Children.Add(MakeButton(s.T("printer-step-targen"), false, () => Dispatch(new { type = "start_live_printer_targen" })));
        pipe.Children.Add(MakeButton(s.T("printer-step-printtarg"), false, () => Dispatch(new { type = "start_live_printer_printtarg" })));
        pipe.Children.Add(MakeButton(s.T("printer-step-chartread"), false, () => Dispatch(new { type = "start_live_chartread" })));
        pipe.Children.Add(MakeButton(s.T("printer-step-colprof"), false, () => Dispatch(new { type = "start_live_printer_colprof" })));
        ContentHost.Children.Add(MakeCard(s, s.T("printer-section-pipeline"),
            pipe,
            new TextBlock { Text = $"{s.PrinterTargenCli}\n{s.PrinterPrinttargCli}\n{s.PrinterColprofCli}", FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 11 }));
    }

    private void BuildScannerPage(UiSnapshotDto s)
    {
        const int stageW = 560, stageH = 350;
        var outliers = s.ScannerFlaggedPatches.Count == 0
            ? "0"
            : s.ScannerFlaggedPatches.Count <= 3
                ? string.Join(", ", s.ScannerFlaggedPatches)
                : $"{s.ScannerFlaggedPatches.Count} ({string.Join(", ", s.ScannerFlaggedPatches.Take(2))}…)";

        ContentHost.Children.Add(MakeKpiGrid(s,
            (s.T("kpi-file"), s.ScannerImageLabel, null),
            (s.T("kpi-resolution"), $"{s.ScannerImageWidth}×{s.ScannerImageHeight} · {s.ScannerImageBpp}-bit", null),
            (s.T("kpi-zoom"), $"{s.ScannerZoom * 100:F0}% / {s.ScannerInnerShrink * 100:F0}%", null),
            (s.T("kpi-outliers"), outliers, s.ScannerFlaggedPatches.Count == 0)));

        var targetCombo = new ComboBox { MinWidth = 170 };
        var targetIds = new[] { "it8_7_2", "it8_7_1", "cc24", "ccsg" };
        targetCombo.Items.Add("IT8.7/2"); targetCombo.Items.Add("IT8.7/1"); targetCombo.Items.Add("ColorChecker 24"); targetCombo.Items.Add("ColorChecker SG");
        var curTgtIdx = s.ScannerTargetKind switch
        {
            "It871Transmissive" => 1,
            "ColorChecker24" => 2,
            "ColorCheckerSg" => 3,
            _ => 0
        };
        targetCombo.SelectedIndex = curTgtIdx;
        targetCombo.SelectionChanged += (_, _) =>
        {
            if (targetCombo.SelectedIndex >= 0 && targetCombo.SelectedIndex != curTgtIdx)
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
        row1.Children.Add(MakeSegmentedBar(s,
            (s.T("scanner-mode-corners"), !s.ScannerPanMode, () => Dispatch(new { type = "scanner_set_pan_mode", pan_mode = false })),
            (s.T("scanner-mode-pan"), s.ScannerPanMode, () => Dispatch(new { type = "scanner_set_pan_mode", pan_mode = true }))));

        var row2 = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        row2.Children.Add(MakeButton(s.T("scanner-zoom-in"), false, () => Dispatch(new { type = "scanner_zoom_by", factor = 1.25f })));
        row2.Children.Add(MakeButton(s.T("scanner-zoom-out"), false, () => Dispatch(new { type = "scanner_zoom_by", factor = 0.8f })));
        row2.Children.Add(MakeButton(s.T("scanner-margin-down"), false, () => Dispatch(new { type = "adjust_scanner_shrink", delta = -0.05f })));
        row2.Children.Add(MakeButton(s.T("scanner-margin-up"), false, () => Dispatch(new { type = "adjust_scanner_shrink", delta = 0.05f })));
        row2.Children.Add(MakeButton(s.T("scanner-action-reset-view"), false, () => Dispatch(new { type = "scanner_reset_view" })));
        row2.Children.Add(MakeButton(s.T("scanner-step-scanin"), false, () => Dispatch(new { type = "start_live_scanner_scanin" })));
        row2.Children.Add(MakeButton(s.T("scanner-step-colprof"), false, () => Dispatch(new { type = "start_live_scanner_colprof" })));

        // Persistent stage controls updated IN-PLACE during drag/pan (zero teardown!)
        var stage = new Grid { Width = stageW, Height = stageH };
        var stageImg = new Image { Width = stageW, Height = stageH };
        var initBmp = DrawListRenderer.RgbaToBitmap(_session.FetchScannerRgba(stageW, stageH), stageW, stageH);
        if (initBmp is not null) stageImg.Source = initBmp;
        var overlayHost = new Border
        {
            Width = stageW,
            Height = stageH,
            Child = DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("scanner_overlay", stageW, stageH), stageW, stageH)
        };
        stage.Children.Add(stageImg);
        stage.Children.Add(overlayHost);

        var loupeImg = new Image { Width = 148, Height = 148 };
        var initLoupe = DrawListRenderer.RgbaToBitmap(_session.FetchLoupeRgba(148), 148, 148);
        if (initLoupe is not null) loupeImg.Source = initLoupe;

        (float u, float v) MapPt(Point pt)
        {
            var cur = _session.Snapshot;
            var span = MathF.Max(0.15f, MathF.Min(1.0f, 1.0f / MathF.Max(1.0f, cur.ScannerZoom)));
            var u0 = Math.Clamp(cur.ScannerPanU - span * 0.5f, 0f, 1f - span);
            var v0 = Math.Clamp(cur.ScannerPanV - span * 0.5f, 0f, 1f - span);
            var u = Math.Clamp(u0 + (float)(pt.X / stageW) * span, 0f, 1f);
            var v = Math.Clamp(v0 + (float)(pt.Y / stageH) * span, 0f, 1f);
            return (u, v);
        }

        void RefreshStageInPlace(bool updateImage)
        {
            if (updateImage)
            {
                var nextBmp = DrawListRenderer.RgbaToBitmap(_session.FetchScannerRgba(stageW, stageH), stageW, stageH);
                if (nextBmp is not null) stageImg.Source = nextBmp;
            }
            overlayHost.Child = DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("scanner_overlay", stageW, stageH), stageW, stageH);
            var nextLoupe = DrawListRenderer.RgbaToBitmap(_session.FetchLoupeRgba(148), 148, 148);
            if (nextLoupe is not null) loupeImg.Source = nextLoupe;
        }

        stage.PointerPressed += (_, e) =>
        {
            var pt = e.GetCurrentPoint(stage).Position;
            stage.CapturePointer(e.Pointer);
            if (_session.Snapshot.ScannerPanMode)
            {
                _lastPanPoint = pt;
            }
            else
            {
                var (u, v) = MapPt(pt);
                var corners = _session.Snapshot.ScannerCornersNorm;
                var best = 0;
                var bestD = float.MaxValue;
                for (var i = 0; i < corners.Length; i++)
                {
                    var dx = corners[i][0] - u;
                    var dy = corners[i][1] - v;
                    var d = MathF.Sqrt(dx * dx + dy * dy);
                    if (d < bestD) { bestD = d; best = i; }
                }
                _draggingCorner = best;
                _session.Dispatch(new { type = "scanner_move_corner", index = best, u, v, dragging = true });
                RefreshStageInPlace(false);
            }
        };
        stage.PointerMoved += (_, e) =>
        {
            if (!e.GetCurrentPoint(stage).Properties.IsLeftButtonPressed) return;
            var pt = e.GetCurrentPoint(stage).Position;
            if (_session.Snapshot.ScannerPanMode && _lastPanPoint is Point prev)
            {
                var span = MathF.Max(0.15f, MathF.Min(1.0f, 1.0f / MathF.Max(1.0f, _session.Snapshot.ScannerZoom)));
                var du = (float)(-((pt.X - prev.X) / stageW) * span);
                var dv = (float)(-((pt.Y - prev.Y) / stageH) * span);
                _lastPanPoint = pt;
                _session.Dispatch(new { type = "scanner_pan_by", du, dv });
                RefreshStageInPlace(true);
            }
            else if (_draggingCorner is int idx)
            {
                var (u, v) = MapPt(pt);
                _session.Dispatch(new { type = "scanner_move_corner", index = idx, u, v, dragging = true });
                RefreshStageInPlace(false);
            }
        };
        void EndActiveStageGesture()
        {
            _lastPanPoint = null;
            if (_draggingCorner.HasValue)
            {
                _draggingCorner = null;
                Dispatch(new { type = "scanner_end_drag" });
            }
        }
        stage.PointerReleased += (_, e) =>
        {
            stage.ReleasePointerCapture(e.Pointer);
            EndActiveStageGesture();
        };
        stage.PointerCanceled += (_, e) =>
        {
            stage.ReleasePointerCapture(e.Pointer);
            EndActiveStageGesture();
        };
        stage.PointerCaptureLost += (_, _) => EndActiveStageGesture();

        var loupePanel = new StackPanel { Spacing = 8 };
        var cRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6 };
        var names = new[] { "TL", "TR", "BR", "BL" };
        for (var i = 0; i < 4; i++)
        {
            var idx = i;
            cRow.Children.Add(MakeButton(names[i], (s.ScannerActiveCorner ?? 0) == idx, () => Dispatch(new { type = "scanner_select_corner", index = idx })));
        }
        loupePanel.Children.Add(cRow);
        loupePanel.Children.Add(new TextBlock { Text = s.T("scanner-loupe-label"), FontSize = 12, Foreground = new SolidColorBrush(Colors.WhiteSmoke) });
        loupePanel.Children.Add(loupeImg);
        loupePanel.Children.Add(new TextBlock
        {
            Text = s.ScannerClippedPixels > 0
                ? $"{s.T("scanner-clip-banner")} ({s.ScannerClippedPixels} px)"
                : s.T("scanner-input-ok"),
            FontSize = 11.5,
            MaxWidth = 220,
            TextWrapping = TextWrapping.Wrap,
            Foreground = new SolidColorBrush(s.ScannerClippedPixels > 0
                ? Color.FromArgb(0xFF, 0xF8, 0x71, 0x71)
                : Color.FromArgb(0xCC, 0xE2, 0xE8, 0xF0))
        });

        var split = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 16 };
        split.Children.Add(stage);
        split.Children.Add(loupePanel);

        var neutralStageFrame = new Border
        {
            Padding = new Thickness(14),
            CornerRadius = new CornerRadius(10),
            Background = new SolidColorBrush(Color.FromArgb(0xFF, 0x1E, 0x1E, 0x1E)),
            RequestedTheme = ElementTheme.Dark,
            Child = split
        };

        ContentHost.Children.Add(MakeCard(s, s.T("scanner-section-target"), row1, row2, neutralStageFrame));
    }

    private static Color ByteRgb(byte[]? rgb, byte fallback = 0x36) =>
        rgb is not null && rgb.Length >= 3
            ? Color.FromArgb(0xFF, rgb[0], rgb[1], rgb[2])
            : Color.FromArgb(0xFF, fallback, fallback, (byte)(fallback + 4));

    private static Border MakeSwatchPillTile(Color col, string text, CornerRadius radii)
    {
        var lum = 0.299 * col.R + 0.587 * col.G + 0.114 * col.B;
        var pill = new Border
        {
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Bottom,
            Margin = new Thickness(10),
            Padding = new Thickness(8, 4, 8, 4),
            CornerRadius = new CornerRadius(6),
            Background = new SolidColorBrush(lum > 140.0
                ? Color.FromArgb(0xC0, 0x0F, 0x12, 0x18)
                : Color.FromArgb(0xD8, 0xFF, 0xFF, 0xFF)),
            Child = new TextBlock
            {
                Text = text,
                FontSize = 11.5,
                FontWeight = FontWeights.SemiBold,
                Foreground = new SolidColorBrush(lum > 140.0
                    ? Colors.White
                    : Color.FromArgb(0xFF, 0x0F, 0x17, 0x2A))
            }
        };
        return new Border
        {
            Height = 108,
            CornerRadius = radii,
            Background = new SolidColorBrush(col),
            Child = pill
        };
    }

    private void BuildSpotPage(UiSnapshotDto s)
    {
        var lum = s.SpotXyz.Length > 1 ? s.SpotXyz[1] : 0;
        var de = s.SpotDeltaERef.HasValue ? $"{s.SpotDeltaERef.Value:F2}" : "—";

        ContentHost.Children.Add(MakeKpiGrid(s,
            (s.T("spot-luminance"), $"{lum:F1} cd/m²", null),
            (s.T("spot-cct"), $"{s.SpotCctK:F0} K", null),
            (s.T("spot-de"), de, null),
            (s.T("spot-cri"), $"Ra {s.SpotCriRa:F1} · R9 {s.SpotCriR9:F0}", null)));

        var mCol = ByteRgb(s.SpotSwatchRgb, 0xBE);
        var hasRef = s.SpotRefSwatchRgb is not null && s.SpotRefSwatchRgb.Length >= 3;
        var rCol = ByteRgb(s.SpotRefSwatchRgb, 0x32);

        var measuredTile = MakeSwatchPillTile(
            mCol,
            $"{s.T("spot-swatch-measured")}  #{mCol.R:X2}{mCol.G:X2}{mCol.B:X2}",
            new CornerRadius(8, 0, 0, 8));
        var refTile = MakeSwatchPillTile(
            rCol,
            hasRef ? $"{s.T("spot-swatch-reference")}  #{rCol.R:X2}{rCol.G:X2}{rCol.B:X2}" : s.T("spot-no-ref"),
            new CornerRadius(0, 8, 8, 0));

        var swatchGrid = new Grid { ColumnSpacing = 2, HorizontalAlignment = HorizontalAlignment.Stretch };
        swatchGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        swatchGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        Grid.SetColumn(measuredTile, 0);
        Grid.SetColumn(refTile, 1);
        swatchGrid.Children.Add(measuredTile);
        swatchGrid.Children.Add(refTile);

        var xyStr = s.SpotXy.Length >= 2 ? $"{s.SpotXy[0]:F4}, {s.SpotXy[1]:F4}" : "—";
        var uvStr = s.SpotUv.Length >= 2 ? $"{s.SpotUv[0]:F4}, {s.SpotUv[1]:F4}" : "—";
        var labStr = s.SpotLab.Length >= 3 ? $"{s.SpotLab[0]:F1}, {s.SpotLab[1]:+0.0;-0.0;0.0}, {s.SpotLab[2]:+0.0;-0.0;0.0}" : "—";
        var xyzStr = s.SpotXyz.Length >= 3 ? $"{s.SpotXyz[0]:F1}, {s.SpotXyz[1]:F1}, {s.SpotXyz[2]:F1} · {s.SpotLux:F0} lx" : "—";

        var swBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        swBtns.Children.Add(MakeButton(s.T("spot-action-measure"), true, () => Dispatch(new { type = "spot_simulate_reading" })));
        swBtns.Children.Add(MakeButton(s.T("spot-action-set-ref"), false, () => Dispatch(new { type = "spot_set_reference" })));

        var stageStack = new StackPanel { Spacing = 10 };
        stageStack.Children.Add(new TextBlock
        {
            Text = s.T("spot-swatch-stage-title"),
            FontWeight = FontWeights.SemiBold,
            FontSize = 14,
            Foreground = new SolidColorBrush(Colors.White)
        });
        stageStack.Children.Add(swatchGrid);
        stageStack.Children.Add(swBtns);

        var leftStage = new Border
        {
            Padding = new Thickness(16),
            CornerRadius = new CornerRadius(12),
            Background = new SolidColorBrush(Color.FromArgb(0xFF, 0x1A, 0x1A, 0x1A)),
            BorderThickness = new Thickness(1),
            BorderBrush = new SolidColorBrush(Color.FromArgb(0xFF, 0x30, 0x30, 0x34)),
            RequestedTheme = ElementTheme.Dark,
            HorizontalAlignment = HorizontalAlignment.Stretch,
            Child = stageStack
        };

        var adviceRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
        adviceRow.Children.Add(new TextBlock
        {
            Text = $"{s.T("spot-ambient-advice")}: {s.SpotRecommendedNits:F0} cd/m²",
            VerticalAlignment = VerticalAlignment.Center,
            FontSize = 12,
            Opacity = 0.82
        });
        adviceRow.Children.Add(MakeButton(s.T("spot-apply-recommended"), false,
            () => Dispatch(new { type = "apply_recommended_luminance" })));

        var modeBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        modeBtns.Children.Add(MakeSegmentedBar(s,
            (s.T("spot-mode-emissive"), !s.SpotAmbientMode, () => { if (s.SpotAmbientMode) Dispatch(new { type = "spot_toggle_ambient" }); }),
            (s.T("spot-mode-ambient"), s.SpotAmbientMode, () => { if (!s.SpotAmbientMode) Dispatch(new { type = "spot_toggle_ambient" }); })));
        modeBtns.Children.Add(MakeButton(s.T("spot-continuous"), s.SpotContinuousMode, () => Dispatch(new { type = "spot_toggle_continuous" })));
        modeBtns.Children.Add(MakeButton(s.T("spot-action-run-live"), false, () => Dispatch(new { type = "start_live_spotread" })));

        var rightCard = MakeCard(s, s.T("spot-section-telemetry"),
            new TextBlock { Text = $"CIE 1931 xy: {xyStr}   ·   CIE 1976 u'v': {uvStr}", FontSize = 13, FontWeight = FontWeights.SemiBold },
            new TextBlock { Text = $"CIE L*a*b*: {labStr}   ·   XYZ: {xyzStr}", FontSize = 12, Opacity = 0.78 },
            adviceRow,
            modeBtns);

        ContentHost.Children.Add(MakeTwoColGrid(leftStage, rightCard));

        ContentHost.Children.Add(MakeCard(s, s.T("spot-section-live"),
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("spot_spd", 820, 224), 820, 224)));
    }

    private void BuildProfilesPage(UiSnapshotDto s)
    {
        ContentHost.Children.Add(MakeSegmentedBar(s,
            (s.T("profiles-subtab-inspector"), s.ProfilesSubtab != "lut3d", () => Dispatch(new { type = "set_profiles_subtab", tab = "inspector" })),
            (s.T("profiles-subtab-lut3d"), s.ProfilesSubtab == "lut3d", () => Dispatch(new { type = "set_profiles_subtab", tab = "lut3d" }))));

        if (s.ProfilesSubtab == "lut3d")
        {
            var srcCombo = new ComboBox { Header = s.T("profiles-lut-source"), HorizontalAlignment = HorizontalAlignment.Stretch };
            var srcIds = new[] { "rec709", "srgb", "display_p3", "adobe_rgb", "rec2020", "rec2020_pq" };
            srcCombo.Items.Add("Rec.709 (BT.1886)"); srcCombo.Items.Add("sRGB"); srcCombo.Items.Add("Display P3"); srcCombo.Items.Add("Adobe RGB"); srcCombo.Items.Add("Rec.2020"); srcCombo.Items.Add("Rec.2020 PQ");
            srcCombo.SelectedIndex = Math.Max(0, Array.IndexOf(srcIds, s.LutSourceSpace));
            srcCombo.SelectionChanged += (_, _) =>
            {
                if (srcCombo.SelectedIndex >= 0 && srcIds[srcCombo.SelectedIndex] != s.LutSourceSpace)
                    Dispatch(new { type = "set_lut_source_space", space = srcIds[srcCombo.SelectedIndex] });
            };

            var gridCombo = new ComboBox { Header = s.T("profiles-lut-grid"), HorizontalAlignment = HorizontalAlignment.Stretch };
            var gridVals = new byte[] { 17, 33, 65 };
            foreach (var g in gridVals) gridCombo.Items.Add($"{g}×{g}×{g}");
            gridCombo.SelectedIndex = Math.Max(0, Array.IndexOf(gridVals, s.LutGridSize));
            gridCombo.SelectionChanged += (_, _) =>
            {
                if (gridCombo.SelectedIndex >= 0 && gridVals[gridCombo.SelectedIndex] != s.LutGridSize)
                    Dispatch(new { type = "set_lut_grid_size", size = gridVals[gridCombo.SelectedIndex] });
            };

            var intentCombo = new ComboBox { Header = s.T("profiles-lut-intent"), HorizontalAlignment = HorizontalAlignment.Stretch };
            var intentIds = new[] { "perceptual", "relative", "absolute" };
            intentCombo.Items.Add(s.T("intent-perceptual")); intentCombo.Items.Add(s.T("intent-relative")); intentCombo.Items.Add(s.T("intent-absolute"));
            intentCombo.SelectedIndex = Math.Max(0, Array.IndexOf(intentIds, s.LutIntent));
            intentCombo.SelectionChanged += (_, _) =>
            {
                if (intentCombo.SelectedIndex >= 0 && intentIds[intentCombo.SelectedIndex] != s.LutIntent)
                    Dispatch(new { type = "set_lut_intent", intent = intentIds[intentCombo.SelectedIndex] });
            };

            ContentHost.Children.Add(MakeCard(s, s.T("profiles-section-lut3d"),
                new TextBlock { Text = s.T("profiles-lut-note"), FontSize = 12, Opacity = 0.78, TextWrapping = TextWrapping.Wrap },
                MakeTwoColGrid(srcCombo, gridCombo),
                intentCombo,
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
        var cmpLbl = s.ProfileCompareLabel ?? "";
        var hasCmp = !string.IsNullOrEmpty(cmpLbl);
        btns.Children.Add(MakeSegmentedBar(s,
            (s.T("profiles-action-clear-compare"), !hasCmp, () => Dispatch(new { type = "clear_compare_profile" })),
            ("sRGB", hasCmp && cmpLbl.Contains("sRGB"), () => Dispatch(new { type = "set_compare_builtin_srgb" })),
            ("Display P3", hasCmp && cmpLbl.Contains("P3"), () => Dispatch(new { type = "set_compare_builtin_p3" }))));

        var metaParts = new List<string>();
        if (s.ProfileCctK.HasValue) metaParts.Add($"WP {s.ProfileCctK.Value:F0} K");
        if (s.ProfileSrgbPct.HasValue) metaParts.Add($"sRGB {s.ProfileSrgbPct.Value:F1}%");
        if (s.ProfileP3Pct.HasValue) metaParts.Add($"P3 {s.ProfileP3Pct.Value:F1}%");
        if (s.ProfileAdobePct.HasValue) metaParts.Add($"AdobeRGB {s.ProfileAdobePct.Value:F1}%");
        if (s.ProfileRec2020Pct.HasValue) metaParts.Add($"Rec.2020 {s.ProfileRec2020Pct.Value:F1}%");
        var inspectorItems = new List<UIElement>
        {
            new TextBlock { Text = $"{s.ProfileSelectedLabel} · ICC {s.ProfileIccVersion} · {s.ProfileClass}/{s.ProfileColorSpace} · {s.ProfileRenderingIntent} · {s.ProfileSizeBytes} B · VCGT {(s.ProfileHasVcgt ? "✓" : "—")} · MHC2 {(s.ProfileHasMhc2 ? "✓" : "—")}" }
        };
        if (metaParts.Count > 0)
        {
            inspectorItems.Add(new TextBlock { Text = string.Join(" · ", metaParts), FontSize = 12, Opacity = 0.8 });
        }
        if (s.ProfileTags.Count > 0)
        {
            inspectorItems.Add(new TextBlock { Text = $"{s.T("profiles-tags-label")}: {string.Join(", ", s.ProfileTags)}", FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 11, Opacity = 0.75, TextWrapping = TextWrapping.Wrap });
        }
        inspectorItems.Add(btns);
        ContentHost.Children.Add(MakeCard(s, s.T("profiles-section-inspector"), inspectorItems.ToArray()));

        var cieCard = MakeCard(s, s.T("profiles-section-gamut"),
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("profile_dual_cie", 420, 230), 420, 230));
        var trcCard = MakeCard(s, "1D TRC / VCGT",
            DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("profile_trc", 420, 230), 420, 230));
        ContentHost.Children.Add(MakeTwoColGrid(cieCard, trcCard));

        if (s.InstalledProfiles.Count > 0)
        {
            var list = new StackPanel { Spacing = 6 };
            var filterBox = new TextBox { PlaceholderText = s.T("profiles-search-placeholder"), Text = _profileFilter };
            AutomationProperties.SetName(filterBox, s.T("profiles-search-placeholder"));
            var filteredRowsPanel = new StackPanel { Spacing = 6 };

            void PopulateProfileRows(string query)
            {
                filteredRowsPanel.Children.Clear();
                var q = query.Trim();
                var filtered = s.InstalledProfiles
                    .Where(p => string.IsNullOrEmpty(q) || System.IO.Path.GetFileName(p).Contains(q, StringComparison.OrdinalIgnoreCase))
                    .Take(40);
                foreach (var p in filtered)
                {
                    var path = p;
                    var name = System.IO.Path.GetFileName(path);
                    var isActive = name == s.ProfileSelectedLabel;
                    var r = new Grid { ColumnSpacing = 12 };
                    r.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                    r.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                    var tb = new TextBlock { Text = name, VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis };
                    var btn = MakeButton(isActive ? s.T("action-active") : s.T("action-inspect"), false,
                        () => Dispatch(new { type = "select_system_profile", path }));
                    Grid.SetColumn(tb, 0);
                    Grid.SetColumn(btn, 1);
                    r.Children.Add(tb);
                    r.Children.Add(btn);
                    filteredRowsPanel.Children.Add(r);
                }
            }

            filterBox.TextChanged += (_, _) =>
            {
                _profileFilter = filterBox.Text ?? "";
                PopulateProfileRows(_profileFilter);
            };
            PopulateProfileRows(_profileFilter);
            list.Children.Add(filterBox);
            list.Children.Add(filteredRowsPanel);
            ContentHost.Children.Add(MakeCard(s, s.T("profiles-section-dirs"), list));
        }

        var deployBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        deployBtns.Children.Add(MakeButton(s.T("profiles-deploy-action"), true, () => Dispatch(new { type = "deploy_selected_profile" })));
        deployBtns.Children.Add(MakeButton(s.T("profiles-deploy-bypass"), false, () => Dispatch(new { type = "execute_calibration_bypass" })));
        ContentHost.Children.Add(MakeCard(s, s.T("profiles-section-deploy"),
            new TextBlock { Text = $"{s.DeployPlan.BackendLabel} · {s.DeployPlan.Notes}" },
            new TextBlock { Text = s.DeployPlan.ApplyCommandPreview, FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 12, IsTextSelectionEnabled = true },
            deployBtns));
    }

    private void BuildInstrumentsPage(UiSnapshotDto s)
    {
        var rtBtns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        var dlArgyllBtn = MakeButton(s.T("instruments-action-download"), !s.ArgyllReady, () => Dispatch(new { type = "download_official_argyll" }));
        dlArgyllBtn.IsEnabled = !s.InstallingArgyll;
        rtBtns.Children.Add(dlArgyllBtn);
        rtBtns.Children.Add(MakeAsyncButton(s.T("instruments-action-import-archive"), false, async () =>
        {
            var p = await PickOpenFileAsync(".zip", ".tgz", ".gz");
            if (p is not null) Dispatch(new { type = "import_argyll_archive", path = p });
        }));
        rtBtns.Children.Add(MakeButton(s.T("action-rescan"), false, () => Dispatch(new { type = "rescan_environment" })));
        ContentHost.Children.Add(MakeCard(s, s.T("instruments-section-runtime"),
            new TextBlock { Text = s.ArgyllStatus, FontWeight = FontWeights.SemiBold },
            new TextBlock { Text = s.InstallingArgyll ? s.T("status-downloading") : s.T("instruments-runtime-hint"), FontSize = 12, Opacity = 0.78 },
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
            wContent.Add(DrawListRenderer.BuildChartCanvas(_session.FetchChartJson("wireless_qr", 172, 172), 172, 172));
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

        var indepVerifySetting = new ToggleSwitch { Header = s.T("display-independent-verify"), IsOn = s.IndependentVerification };
        indepVerifySetting.Toggled += (_, _) => { if (indepVerifySetting.IsOn != s.IndependentVerification) Dispatch(new { type = "set_independent_verification", enabled = indepVerifySetting.IsOn }); };

        ContentHost.Children.Add(MakeCard(s, s.T("settings-section-general"),
            themePicker,
            oled,
            skipOsd,
            autoDep,
            indepVerifySetting,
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
        argyllRow.Children.Add(MakeButton(s.T("spot-apply-recommended"), false, () => Dispatch(new { type = "set_custom_argyll_dir", path = argyllBox.Text })));

        var jobsBox = new TextBox { Header = s.T("settings-jobs-path"), Text = s.ConfigCustomJobsDir, MinWidth = 380 };
        var jobsRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        jobsRow.Children.Add(jobsBox);
        jobsRow.Children.Add(MakeAsyncButton(s.T("action-browse"), false, async () =>
        {
            var dir = await PickFolderAsync();
            if (dir is not null) Dispatch(new { type = "set_custom_jobs_dir", path = dir });
        }));
        jobsRow.Children.Add(MakeButton(s.T("spot-apply-recommended"), false, () => Dispatch(new { type = "set_custom_jobs_dir", path = jobsBox.Text })));

        var actionsRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        actionsRow.Children.Add(MakeButton(s.T("settings-tab-targets"), true, () => Dispatch(new { type = "save_default_targets" })));
        actionsRow.Children.Add(MakeButton(s.T("action-reset-defaults"), false, () => Dispatch(new { type = "reset_config_to_defaults" })));

        ContentHost.Children.Add(MakeCard(s, s.T("settings-tab-runtime"), argyllRow, jobsRow, actionsRow));

        ContentHost.Children.Add(MakeCard(s, s.T("app-version"),
            new TextBlock { Text = s.T("settings-about-body"), TextWrapping = TextWrapping.Wrap }));
    }
}
