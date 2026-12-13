using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.IO;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Windows;
using System.Threading.Tasks;
using System.Windows.Input;
using System.Windows.Media;
using Microsoft.Win32;
using Palisades.Models;
using Palisades.Plugins;
using Forms = System.Windows.Forms;
using Palisades.Services;
using Palisades.Views;

namespace Palisades.ViewModels
{
    public class MainViewModel : INotifyPropertyChanged
    {
        [DllImport("user32.dll", SetLastError = true)]
        private static extern IntPtr SendMessageTimeout(IntPtr hWnd, int Msg, IntPtr wParam, IntPtr lParam, uint fuFlags, uint uTimeout, out IntPtr lpdwResult);

        private readonly ContainerManager _manager;
        private readonly ThemeService _theme;
        private ContainerViewModel? _selectedContainer;
        private bool _autoHideEnabled = true;
        private bool _iconsHidden;
        private string _searchFilter = string.Empty;
        private ContainerModel? _defaultModel;

        public ContainerModel DefaultModel
        {
            get => _defaultModel ??= new ContainerModel();
            set { _defaultModel = value; OnPropertyChanged(); }
        }

        public bool IsDefaultModelLoaded => _defaultModel != null;

        public ObservableCollection<ContainerViewModel> Containers { get; } = new();
        public ThemeService Theme => _theme;

        public ContainerViewModel? SelectedContainer
        {
            get => _selectedContainer;
            set { _selectedContainer = value; OnPropertyChanged(); System.Windows.Input.CommandManager.InvalidateRequerySuggested(); }
        }

        private ContainerViewModel? _copySourceContainer;
        /// <summary>Source container for "copy properties from" (distinct from the edit target).</summary>
        public ContainerViewModel? CopySourceContainer
        {
            get => _copySourceContainer;
            set { _copySourceContainer = value; OnPropertyChanged(); System.Windows.Input.CommandManager.InvalidateRequerySuggested(); }
        }

        public bool AutoHideEnabled
        {
            get => _autoHideEnabled;
            set { _autoHideEnabled = value; OnPropertyChanged(); }
        }

        public bool IconsHidden
        {
            get => _iconsHidden;
            set { _iconsHidden = value; OnPropertyChanged(); OnPropertyChanged(nameof(ToggleIconsText)); }
        }

        public string ToggleIconsText => _iconsHidden
            ? TranslationService.Instance["Sidebar_ToggleIcons_Show"]
            : TranslationService.Instance["Sidebar_ToggleIcons_Hide"];

        public bool IsAutoSortEnabled
        {
            get => DefaultModel.IsAutoSortEnabled;
            set
            {
                DefaultModel.IsAutoSortEnabled = value;
                OnPropertyChanged();
                if (value) AutoSortManager.Instance.Start();
                else AutoSortManager.Instance.Stop();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
            }
        }

        public string AutoSortTargetIdentifier
        {
            get => DefaultModel.AutoSortTargetIdentifier ?? "";
            set
            {
                // The ComboBox pushes null while its ItemsSource is being rebuilt
                // (Clear + re-add). Ignore that so the saved destination isn't wiped
                // and auto-sort doesn't silently fall back to the Desktop.
                if (value == null) return;
                if (string.Equals(DefaultModel.AutoSortTargetIdentifier, value, StringComparison.Ordinal)) return;
                DefaultModel.AutoSortTargetIdentifier = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
            }
        }

        public bool IsAutoSnapshotEnabled
        {
            get => DefaultModel.AutoSnapshotEnabled;
            set
            {
                DefaultModel.AutoSnapshotEnabled = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
            }
        }

        public int MaxSnapshots
        {
            get => DefaultModel.MaxSnapshots <= 0 ? 5 : DefaultModel.MaxSnapshots;
            set
            {
                DefaultModel.MaxSnapshots = Math.Clamp(value <= 0 ? 5 : value, 1, 100);
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                SnapshotManager.Instance.EnforceLimit(DefaultModel.MaxSnapshots);
            }
        }

        public bool ShowDesktopShortcutArrow
        {
            get => DefaultModel.ShowShortcutArrow;
            set
            {
                DefaultModel.ShowShortcutArrow = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                    .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                overlay?.SetShortcutArrow(value);
            }
        }

        public bool ShowRecycleBin
        {
            get => DefaultModel.ShowRecycleBin;
            set
            {
                DefaultModel.ShowRecycleBin = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                    .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                overlay?.RebuildDesktopIcons();
            }
        }

        public bool ShowDesktopResizeHandle
        {
            get => DefaultModel.ShowResizeHandle;
            set
            {
                DefaultModel.ShowResizeHandle = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                    .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                overlay?.SetResizeHandle(value);
            }
        }

        public bool OnlyShellContextMenu
        {
            get => DefaultModel.OnlyShellContextMenu;
            set
            {
                DefaultModel.OnlyShellContextMenu = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
            }
        }

        public string WidgetScrollbarMode
        {
            get => Services.WidgetChrome.ScrollbarMode;
            set
            {
                Services.WidgetChrome.ScrollbarMode = value;
                OnPropertyChanged();
            }
        }

        public bool WidgetHeaderOnHover
        {
            get => Services.WidgetChrome.HeaderOnHover;
            set
            {
                Services.WidgetChrome.HeaderOnHover = value;
                OnPropertyChanged();
            }
        }

        public bool SnapEnabled
        {
            get => DefaultModel.SnapEnabled;
            set
            {
                DefaultModel.SnapEnabled = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
            }
        }

        public bool PauseWhenFullscreen
        {
            get => DefaultModel.PauseWhenFullscreen;
            set
            {
                DefaultModel.PauseWhenFullscreen = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
            }
        }

        public bool DiscordPresenceEnabled
        {
            get => DefaultModel.DiscordPresenceEnabled;
            set
            {
                DefaultModel.DiscordPresenceEnabled = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public string DiscordClientId
        {
            get => DefaultModel.DiscordClientId;
            set
            {
                DefaultModel.DiscordClientId = (value ?? "").Trim();
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public bool DiscordShowWhenIdle
        {
            get => DefaultModel.DiscordShowWhenIdle;
            set
            {
                DefaultModel.DiscordShowWhenIdle = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public bool DiscordShowWhenPaused
        {
            get => DefaultModel.DiscordShowWhenPaused;
            set
            {
                DefaultModel.DiscordShowWhenPaused = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public bool DiscordShowTitle
        {
            get => DefaultModel.DiscordShowTitle;
            set
            {
                DefaultModel.DiscordShowTitle = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public bool DiscordShowArtist
        {
            get => DefaultModel.DiscordShowArtist;
            set
            {
                DefaultModel.DiscordShowArtist = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public bool DiscordShowApp
        {
            get => DefaultModel.DiscordShowApp;
            set
            {
                DefaultModel.DiscordShowApp = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public bool DiscordShowElapsed
        {
            get => DefaultModel.DiscordShowElapsed;
            set
            {
                DefaultModel.DiscordShowElapsed = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public bool DiscordShowCover
        {
            get => DefaultModel.DiscordShowCover;
            set
            {
                DefaultModel.DiscordShowCover = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public string DiscordLargeImage
        {
            get => DefaultModel.DiscordLargeImage;
            set
            {
                DefaultModel.DiscordLargeImage = (value ?? "").Trim();
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public string DiscordSmallImage
        {
            get => DefaultModel.DiscordSmallImage;
            set
            {
                DefaultModel.DiscordSmallImage = (value ?? "").Trim();
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public bool DiscordPrivateMode
        {
            get => DefaultModel.DiscordPrivateMode;
            set
            {
                DefaultModel.DiscordPrivateMode = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public bool DiscordButtonsEnabled
        {
            get => DefaultModel.DiscordButtonsEnabled;
            set
            {
                DefaultModel.DiscordButtonsEnabled = value;
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public string DiscordButton1Label
        {
            get => DefaultModel.DiscordButton1Label;
            set
            {
                DefaultModel.DiscordButton1Label = (value ?? "").Trim();
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public string DiscordButton1Url
        {
            get => DefaultModel.DiscordButton1Url;
            set
            {
                DefaultModel.DiscordButton1Url = (value ?? "").Trim();
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public string DiscordButton2Label
        {
            get => DefaultModel.DiscordButton2Label;
            set
            {
                DefaultModel.DiscordButton2Label = (value ?? "").Trim();
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public string DiscordButton2Url
        {
            get => DefaultModel.DiscordButton2Url;
            set
            {
                DefaultModel.DiscordButton2Url = (value ?? "").Trim();
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public string DiscordStateUrl
        {
            get => DefaultModel.DiscordStateUrl;
            set
            {
                DefaultModel.DiscordStateUrl = (value ?? "").Trim();
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public string DiscordDetailsUrl
        {
            get => DefaultModel.DiscordDetailsUrl;
            set
            {
                DefaultModel.DiscordDetailsUrl = (value ?? "").Trim();
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public string DiscordLargeUrl
        {
            get => DefaultModel.DiscordLargeUrl;
            set
            {
                DefaultModel.DiscordLargeUrl = (value ?? "").Trim();
                OnPropertyChanged();
                ContainerManager.Instance.SaveDefaults(DefaultModel);
                ApplyDiscordSettings();
            }
        }

        public void ApplyDiscordSettings()
        {
            try
            {
                Services.DiscordPresenceService.Instance.ApplySettings(
                    DefaultModel.DiscordPresenceEnabled,
                    DefaultModel.DiscordClientId,
                    DefaultModel.DiscordShowWhenIdle,
                    DefaultModel.DiscordShowWhenPaused,
                    DefaultModel.DiscordShowTitle,
                    DefaultModel.DiscordShowArtist,
                    DefaultModel.DiscordShowApp,
                    DefaultModel.DiscordShowElapsed,
                    DefaultModel.DiscordShowCover,
                    DefaultModel.DiscordLargeImage,
                    DefaultModel.DiscordSmallImage,
                    DefaultModel.DiscordPrivateMode,
                    DefaultModel.DiscordButtonsEnabled,
                    DefaultModel.DiscordButton1Label,
                    DefaultModel.DiscordButton1Url,
                    DefaultModel.DiscordButton2Label,
                    DefaultModel.DiscordButton2Url,
                    DefaultModel.DiscordStateUrl,
                    DefaultModel.DiscordDetailsUrl,
                    DefaultModel.DiscordLargeUrl,
                    DefaultModel.DiscordSourcePriority);
            }
            catch { }
        }

        public System.Collections.ObjectModel.ObservableCollection<string> DiscordSourcePriorityItems { get; }
            = new System.Collections.ObjectModel.ObservableCollection<string>();

        private string? _discordPrioritySelected;
        public string? DiscordPrioritySelected
        {
            get => _discordPrioritySelected;
            set { _discordPrioritySelected = value; OnPropertyChanged(); }
        }

        private string _discordPriorityAddId = "";
        public string DiscordPriorityAddId
        {
            get => _discordPriorityAddId;
            set { _discordPriorityAddId = value ?? ""; OnPropertyChanged(); }
        }

        public System.Windows.Input.ICommand DiscordPriorityAddCommand { get; private set; } = null!;
        public System.Windows.Input.ICommand DiscordPriorityRemoveCommand { get; private set; } = null!;
        public System.Windows.Input.ICommand DiscordPriorityUpCommand { get; private set; } = null!;
        public System.Windows.Input.ICommand DiscordPriorityDownCommand { get; private set; } = null!;

        private void ReloadDiscordPriority()
        {
            DiscordSourcePriorityItems.Clear();
            foreach (var id in DefaultModel.DiscordSourcePriority)
                if (!string.IsNullOrWhiteSpace(id) && !DiscordSourcePriorityItems.Contains(id))
                    DiscordSourcePriorityItems.Add(id);
        }

        private void SaveDiscordPriority()
        {
            DefaultModel.DiscordSourcePriority = DiscordSourcePriorityItems.ToList();
            ContainerManager.Instance.SaveDefaults(DefaultModel);
            ApplyDiscordSettings();
        }

        public bool ShowFileExtensions
        {
            get
            {
                try
                {
                    using var key = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced");
                    if (key == null) return true;
                    var val = key.GetValue("HideFileExt");
                    return val is int i ? i == 0 : true;
                }
                catch { return true; }
            }
            set
            {
                try
                {
                    ShortcutItem.ShowFileExtensions = value;

                    // Refresh all shortcut display names immediately
                    foreach (var item in ContainerManager.Instance.UnassignedShortcuts)
                        item.NotifyDisplayNameChanged();
                    foreach (var vm in Containers)
                        foreach (var item in vm.Shortcuts)
                            item.NotifyDisplayNameChanged();

                    // Rebuild desktop overlay icons (they use direct Text assignment, not binding)
                    var overlay = System.Windows.Application.Current.Windows.OfType<System.Windows.Window>()
                        .FirstOrDefault(w => w is Views.DesktopOverlayWindow) as Views.DesktopOverlayWindow;
                    overlay?.RebuildDesktopIcons();

                    using var key = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", true);
                    if (key == null) return;
                    key.SetValue("HideFileExt", value ? 0 : 1, RegistryValueKind.DWord);
                    OnPropertyChanged();
                    // Notify Windows Explorer of the change
                    const int HWND_BROADCAST = 0xffff;
                    const int WM_SETTINGCHANGE = 0x001a;
                    var lParam = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced";
                    var ptr = Marshal.StringToHGlobalUni(lParam);
                    SendMessageTimeout(new IntPtr(HWND_BROADCAST), WM_SETTINGCHANGE, IntPtr.Zero, ptr, 0, 1000, out _);
                    Marshal.FreeHGlobal(ptr);
                }
                catch { }
            }
        }

        public int LanguageIndex
        {
            get => TranslationService.Instance.CurrentCulture == "fr" ? 1 : 0;
            set
            {
                var culture = value == 1 ? "fr" : "en";
                if (culture == TranslationService.Instance.CurrentCulture) return;
                TranslationService.Instance.SetLanguage(culture);
                OnPropertyChanged();
                OnPropertyChanged(nameof(ToggleIconsText));
                // Gadget views cache their labels: full restart applies the language everywhere.
                if (Application.Current is App app) app.RestartApplication();
            }
        }

        public string SearchFilter
        {
            get => _searchFilter;
            set { _searchFilter = value; OnPropertyChanged(); }
        }

        public string[] ThemeNames => _theme.GetAvailableThemeNames();
        public string[] ContainerThemeNames => ContainerViewModel.ContainerThemeNames;

        public void RefreshThemeNames()
        {
            OnPropertyChanged(nameof(ThemeNames));
            OnPropertyChanged(nameof(ContainerThemeNames));
        }

        public string SelectedThemeName
        {
            get => _theme.SelectedTheme;
            set
            {
                if (string.IsNullOrEmpty(value) && !string.IsNullOrEmpty(_theme.SelectedTheme))
                {
                    OnPropertyChanged(nameof(SelectedThemeName));
                    return;
                }
                if (_theme.SelectedTheme == value) return;
                _theme.SelectedTheme = value;
                OnPropertyChanged();
                ApplyOldTheme();
            }
        }

        public bool IsDarkMode
        {
            get => _theme.IsDarkMode;
            set
            {
                _theme.IsDarkMode = value;
                OnPropertyChanged();
                ApplyOldTheme();
            }
        }

        public string GuiBackgroundColor
        {
            get => _theme.GuiBackgroundColor;
            set
            {
                _theme.GuiBackgroundColor = value;
                OnPropertyChanged();
            }
        }

        public string GuiTextColor
        {
            get => _theme.GuiTextColor;
            set
            {
                _theme.GuiTextColor = value;
                OnPropertyChanged();
            }
        }

        public string AppVersion
        {
            get
            {
                try
                {
                    var v = System.Reflection.Assembly.GetExecutingAssembly().GetName().Version;
                    if (v != null) return $"{(v.Major > 0 ? v.Major : 1)}.{v.Minor}.{v.Build}";
                }
                catch { }
                return "1.3.0";
            }
        }

        /// <summary>Compares dotted versions ("1.3.0"). Unparseable parts
        /// count as 0 so a comparison never throws. Returns -1/0/+1.</summary>
        private static int CompareVersions(string a, string b)
        {
            try
            {
                int[] pa = (a ?? "").Split('.').Select(p => int.TryParse(p, out int n) ? n : 0).ToArray();
                int[] pb = (b ?? "").Split('.').Select(p => int.TryParse(p, out int n) ? n : 0).ToArray();
                int n = Math.Max(pa.Length, pb.Length);
                for (int i = 0; i < n; i++)
                {
                    int x = i < pa.Length ? pa[i] : 0;
                    int y = i < pb.Length ? pb[i] : 0;
                    if (x != y) return x < y ? -1 : 1;
                }
            }
            catch { }
            return 0;
        }

        private ContainerViewModel? _applyTargetContainer;
        public ContainerViewModel? ApplyTargetContainer
        {
            get => _applyTargetContainer;
            set { _applyTargetContainer = value; OnPropertyChanged(); }
        }

        // Plugin properties
        public IReadOnlyList<PluginWrapper> Plugins => PluginService.Instance.Plugins;

        private PluginWrapper? _selectedPlugin;
        public PluginWrapper? SelectedPlugin
        {
            get => _selectedPlugin;
            set
            {
                if (value == null && _selectedPlugin != null && Plugins.Contains(_selectedPlugin))
                {
                    OnPropertyChanged(nameof(SelectedPlugin));
                    return;
                }
                _selectedPlugin = value;
                OnPropertyChanged();
                OnPropertyChanged(nameof(SelectedPluginHasGadgets));
                OnPropertyChanged(nameof(SelectedPluginGadgets));
            }
        }

        public bool SelectedPluginHasGadgets =>
            SelectedPlugin != null && SelectedPlugin.IsEnabled && SelectedPlugin.Context != null && SelectedPlugin.Context.Gadgets.Count > 0;

        public List<PluginGadget> SelectedPluginGadgets =>
            SelectedPlugin?.Context?.Gadgets ?? new List<PluginGadget>();

        // --- Dynamic Island ---
        public bool IslandEnabled
        {
            get => DynamicIslandService.Instance.Enabled;
            set => DynamicIslandService.Instance.Enabled = value;
        }

        public string IslandThemeName
        {
            get => DynamicIslandService.Instance.ThemeName;
            set => DynamicIslandService.Instance.ThemeName = value;
        }

        public List<string> IslandThemeNames =>
            DynamicIslandService.Presets.Select(t => t.Name).ToList();

        public string IslandPlacement
        {
            get => DynamicIslandService.Instance.Placement;
            set => DynamicIslandService.Instance.Placement = value;
        }

        public List<string> IslandPlacementOptions => IslandPlacements.All.ToList();

        public double IslandMaxWidth
        {
            get => DynamicIslandService.Instance.MaxWidth;
            set => DynamicIslandService.Instance.MaxWidth = value;
        }

        public double IslandWidth
        {
            get => DynamicIslandService.Instance.Width;
            set => DynamicIslandService.Instance.Width = value;
        }

        public bool IslandExpandUp
        {
            get => DynamicIslandService.Instance.ExpandUp;
            set => DynamicIslandService.Instance.ExpandUp = value;
        }

        public bool IslandExpandOnHover
        {
            get => DynamicIslandService.Instance.ExpandOnHover;
            set => DynamicIslandService.Instance.ExpandOnHover = value;
        }

        public double IslandCornerRadius
        {
            get => DynamicIslandService.Instance.CornerRadius;
            set => DynamicIslandService.Instance.CornerRadius = value;
        }

        public double IslandBgOpacity
        {
            get => DynamicIslandService.Instance.BgOpacity;
            set => DynamicIslandService.Instance.BgOpacity = value;
        }

        public bool IslandPinToTaskbar
        {
            get => DynamicIslandService.Instance.PinToTaskbar;
            set => DynamicIslandService.Instance.PinToTaskbar = value;
        }

        public bool IslandBarHideFullscreen
        {
            get => DynamicIslandService.Instance.BarHideFullscreen;
            set => DynamicIslandService.Instance.BarHideFullscreen = value;
        }

        public int IslandHoverOpenDelayMs
        {
            get => DynamicIslandService.Instance.HoverOpenDelayMs;
            set => DynamicIslandService.Instance.HoverOpenDelayMs = value;
        }

        public int IslandHoverCloseDelayMs
        {
            get => DynamicIslandService.Instance.HoverCloseDelayMs;
            set => DynamicIslandService.Instance.HoverCloseDelayMs = value;
        }

        public int IslandExpandDurationMs
        {
            get => DynamicIslandService.Instance.ExpandDurationMs;
            set => DynamicIslandService.Instance.ExpandDurationMs = value;
        }

        public int IslandExpandFadeMs
        {
            get => DynamicIslandService.Instance.ExpandFadeMs;
            set => DynamicIslandService.Instance.ExpandFadeMs = value;
        }

        public ObservableCollection<IslandWidgetOption> IslandWidgetOptions { get; } = new();

        /// <summary>Pinned island widgets, shown in the Dashboard tab for editing
        /// (mirrors the desktop "Active Widgets" list).</summary>
        public ObservableCollection<IslandWidgetOption> IslandDashboardWidgets { get; } = new();

        /// <summary>Widgets/conteneurs disponibles à ajouter à l'îlot (non épinglés).</summary>
        public ObservableCollection<IslandWidgetOption> IslandAvailableWidgets { get; } = new();

        private readonly Dictionary<string, PluginGadgetItem> _islandProxyGadgets = new(StringComparer.OrdinalIgnoreCase);
        private bool _selectedWidgetIsIsland;
        /// <summary>True while the customization panel edits an island widget with no
        /// desktop counterpart (saves go to GadgetTypeDefaults).</summary>
        public bool SelectedWidgetIsIsland => _selectedWidgetIsIsland;

        private IslandWidgetOption? _selectedIslandOption;
        public IslandWidgetOption? SelectedIslandOption
        {
            get => _selectedIslandOption;
            set
            {
                if (ReferenceEquals(_selectedIslandOption, value)) return;
                _selectedIslandOption = value;
                OnPropertyChanged();
                if (value == null) return;
                string type = value.GadgetType;
                // Widget déjà sur le bureau : on édite LE MÊME objet (réglages partagés).
                var desktop = ActiveWidgets.FirstOrDefault(w =>
                    string.Equals(w.GadgetType, type, StringComparison.OrdinalIgnoreCase));
                if (desktop != null)
                {
                    _selectedWidgetIsIsland = false;
                    SelectedWidget = desktop;
                    return;
                }
                if (!_islandProxyGadgets.TryGetValue(type, out var proxy))
                {
                    proxy = new PluginGadgetItem
                    {
                        GadgetType = type,
                        Title = value.DisplayName,
                        CustomData = GadgetTypeDefaults.Instance.Get(type)
                    };
                    _islandProxyGadgets[type] = proxy;
                }
                _selectedWidgetIsIsland = true;
                SelectedWidget = proxy;
            }
        }

        public ICommand IslandWidgetUpCommand { get; private set; } = null!;
        public ICommand IslandWidgetDownCommand { get; private set; } = null!;

        /// <summary>Syncs the island widget checklist WITHOUT recreating rows:
        /// recreating mid-drag kills slider drags and checkbox stability.
        /// Pinned first (island order), then other registered gadgets.</summary>
        public void RefreshIslandWidgets()
        {
            var all = DynamicIslandViewModel.GetAllGadgetTypes();
            var pinned = DynamicIslandService.Instance.Settings.PinnedWidgets;
            var ordered = pinned
                .Where(p => all.Any(a => string.Equals(a.GadgetType, p, StringComparison.OrdinalIgnoreCase)))
                .Select(p => all.First(a => string.Equals(a.GadgetType, p, StringComparison.OrdinalIgnoreCase)))
                .Concat(all
                    .Where(a => !pinned.Any(p => string.Equals(p, a.GadgetType, StringComparison.OrdinalIgnoreCase)))
                    .OrderBy(a => a.Name))
                .ToList();

            for (int i = IslandWidgetOptions.Count - 1; i >= 0; i--)
            {
                var o = IslandWidgetOptions[i];
                if (!ordered.Any(a => string.Equals(a.GadgetType, o.GadgetType, StringComparison.OrdinalIgnoreCase)))
                    IslandWidgetOptions.RemoveAt(i);
            }
            for (int i = 0; i < ordered.Count; i++)
            {
                var (type, name) = ordered[i];
                var existing = IslandWidgetOptions.FirstOrDefault(o =>
                    string.Equals(o.GadgetType, type, StringComparison.OrdinalIgnoreCase));
                if (existing == null)
                {
                    IslandWidgetOptions.Insert(Math.Min(i, IslandWidgetOptions.Count),
                        new IslandWidgetOption(type, name));
                }
                else if (IslandWidgetOptions.IndexOf(existing) != i)
                {
                    IslandWidgetOptions.Move(IslandWidgetOptions.IndexOf(existing), i);
                }
            }
            OnPropertyChanged(nameof(IslandWidgetOptions));

            IslandDashboardWidgets.Clear();
            foreach (var o in IslandWidgetOptions)
                if (o.IsPinned) IslandDashboardWidgets.Add(o);

            IslandAvailableWidgets.Clear();
            foreach (var o in IslandWidgetOptions)
                if (!o.IsPinned) IslandAvailableWidgets.Add(o);
        }

        private void OnIslandServiceChanged()
        {
            OnPropertyChanged(nameof(IslandEnabled));
            OnPropertyChanged(nameof(IslandThemeName));
            OnPropertyChanged(nameof(IslandPlacement));
            OnPropertyChanged(nameof(IslandMaxWidth));
            OnPropertyChanged(nameof(IslandWidth));
            OnPropertyChanged(nameof(IslandExpandUp));
            OnPropertyChanged(nameof(IslandExpandOnHover));
            OnPropertyChanged(nameof(IslandCornerRadius));
            OnPropertyChanged(nameof(IslandBgOpacity));
            OnPropertyChanged(nameof(IslandPinToTaskbar));
            OnPropertyChanged(nameof(IslandBarHideFullscreen));
            OnPropertyChanged(nameof(IslandHoverOpenDelayMs));
            OnPropertyChanged(nameof(IslandHoverCloseDelayMs));
            OnPropertyChanged(nameof(IslandExpandDurationMs));
            OnPropertyChanged(nameof(IslandExpandFadeMs));
            RefreshIslandWidgets();
        }

        // Active Widgets for Dashboard Customization
        private ObservableCollection<PluginGadgetItem> _activeWidgets = new();
        public ObservableCollection<PluginGadgetItem> ActiveWidgets => _activeWidgets;

        private PluginGadgetItem? _selectedWidget;
        public PluginGadgetItem? SelectedWidget
        {
            get => _selectedWidget;
            set
            {
                if (value == null && _selectedWidget != null && ActiveWidgets.Contains(_selectedWidget))
                {
                    OnPropertyChanged(nameof(SelectedWidget));
                    return;
                }
                _selectedWidget = value;
                // Garde la ListBox "Widgets bureau" en phase SANS lui renvoyer le proxy
                // îlot (sinon elle écrit null en retour -> panneau vide).
                var active = (value != null && ActiveWidgets.Contains(value)) ? value : null;
                if (!ReferenceEquals(_selectedActiveWidget, active))
                {
                    _selectedActiveWidget = active;
                    OnPropertyChanged(nameof(SelectedActiveWidget));
                }
                OnPropertyChanged();
                OnPropertyChanged(nameof(IsWidgetSelected));
                OnPropertyChanged(nameof(SelectedWidgetIsIsland));
                OnPropertyChanged(nameof(SelectedWidgetIsClock));
                OnPropertyChanged(nameof(SelectedWidgetIsSystemMonitor));
                OnPropertyChanged(nameof(SelectedWidgetIsNowPlaying));
                OnPropertyChanged(nameof(SelectedWidgetIsPostIt));
                OnPropertyChanged(nameof(SelectedWidgetIsFootball));
                OnPropertyChanged(nameof(SelectedWidgetIsRadio));
                OnPropertyChanged(nameof(SelectedWidgetPinned));
                RefreshSelectedWidgetSettings();
            }
        }

        private PluginGadgetItem? _selectedActiveWidget;
        /// <summary>Selection of the desktop "Active Widgets" list. Decoupled from
        /// SelectedWidget so an island-only proxy selection can't be nulled back.</summary>
        public PluginGadgetItem? SelectedActiveWidget
        {
            get => _selectedActiveWidget;
            set
            {
                if (ReferenceEquals(_selectedActiveWidget, value)) return;
                _selectedActiveWidget = value;
                OnPropertyChanged();
                if (value != null)
                {
                    _selectedWidgetIsIsland = false;
                    SelectedWidget = value;
                }
            }
        }

        /// <summary>Selects the dashboard's own widget instance by id (so edits and
        /// saves stay on one object — e.g. from the taskbar bar menu).</summary>
        public bool SelectWidgetById(Guid id)
        {
            var w = _activeWidgets.FirstOrDefault(x => x.Id == id);
            if (w == null) return false;
            SelectedWidget = w;
            return true;
        }

        /// <summary>Sélectionne un widget de l'îlot dans la catégorie dashboard
        /// (Widgets Dynamic Island) pour éditer ses réglages.</summary>
        public bool SelectIslandWidgetByType(string type)
        {
            if (string.IsNullOrEmpty(type)) return false;
            var opt = IslandDashboardWidgets.FirstOrDefault(o =>
                          string.Equals(o.GadgetType, type, StringComparison.OrdinalIgnoreCase))
                      ?? IslandWidgetOptions.FirstOrDefault(o =>
                          string.Equals(o.GadgetType, type, StringComparison.OrdinalIgnoreCase));
            if (opt == null) return false;
            SelectedIslandOption = opt;
            return true;
        }

        public bool IsWidgetSelected => SelectedWidget != null;
        public bool SelectedWidgetIsClock => SelectedWidget != null && SelectedWidget.GadgetType.Equals("Clock", StringComparison.OrdinalIgnoreCase);
        public bool SelectedWidgetIsSystemMonitor => SelectedWidget != null && SelectedWidget.GadgetType.Equals("SystemMonitor", StringComparison.OrdinalIgnoreCase);
        public bool SelectedWidgetIsNowPlaying => SelectedWidget != null && SelectedWidget.GadgetType.Equals("NowPlaying", StringComparison.OrdinalIgnoreCase);
        public bool SelectedWidgetIsPostIt => SelectedWidget != null && SelectedWidget.GadgetType.Equals("PostIt", StringComparison.OrdinalIgnoreCase);
        public bool SelectedWidgetIsFootball => SelectedWidget != null && SelectedWidget.GadgetType.Equals("Football", StringComparison.OrdinalIgnoreCase);
        public bool SelectedWidgetIsRadio => SelectedWidget != null && SelectedWidget.GadgetType.Equals("Radio", StringComparison.OrdinalIgnoreCase);

        /// <summary>Pin selected Now Playing widget to the taskbar (dashboard entry point).</summary>
        public bool SelectedWidgetPinned
        {
            get => SelectedWidget?.DockToTaskbar == true;
            set
            {
                if (SelectedWidget == null) return;
                SelectedWidget.DockToTaskbar = value;
                OnPropertyChanged();
                var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                    .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                overlay?.RefreshNowPlayingPin();
            }
        }

        private bool _isRefreshingSettings;

        // Clock settings fields
        private bool _clockShowSeconds;
        public bool ClockShowSeconds
        {
            get => _clockShowSeconds;
            set
            {
                _clockShowSeconds = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _clockIs24Hour;
        public bool ClockIs24Hour
        {
            get => _clockIs24Hour;
            set
            {
                _clockIs24Hour = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private string _clockColor = "#7DD3FC";
        public string ClockColor
        {
            get => _clockColor;
            set
            {
                _clockColor = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private double _clockFontSize = 36;
        public double ClockFontSize
        {
            get => _clockFontSize;
            set
            {
                _clockFontSize = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        // System Monitor settings fields
        private bool _sysMonShowCpu;
        public bool SysMonShowCpu
        {
            get => _sysMonShowCpu;
            set
            {
                _sysMonShowCpu = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _sysMonShowRam;
        public bool SysMonShowRam
        {
            get => _sysMonShowRam;
            set
            {
                _sysMonShowRam = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private double _sysMonInterval = 1.5;
        public double SysMonInterval
        {
            get => _sysMonInterval;
            set
            {
                _sysMonInterval = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        // Now Playing settings fields
        private string _nowPlayingLayout = "Classic";
        public string NowPlayingLayout
        {
            get => _nowPlayingLayout;
            set
            {
                _nowPlayingLayout = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _nowPlayingShowSeekBar = true;
        public bool NowPlayingShowSeekBar
        {
            get => _nowPlayingShowSeekBar;
            set
            {
                _nowPlayingShowSeekBar = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _nowPlayingShowControls = true;
        public bool NowPlayingShowControls
        {
            get => _nowPlayingShowControls;
            set
            {
                _nowPlayingShowControls = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _nowPlayingShowAppLabel = true;
        public bool NowPlayingShowAppLabel
        {
            get => _nowPlayingShowAppLabel;
            set
            {
                _nowPlayingShowAppLabel = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _nowPlayingShowCover = true;
        public bool NowPlayingShowCover
        {
            get => _nowPlayingShowCover;
            set
            {
                _nowPlayingShowCover = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private string _nowPlayingAccentColor = "#FF7DD3FC";
        public string NowPlayingAccentColor
        {
            get => _nowPlayingAccentColor;
            set
            {
                _nowPlayingAccentColor = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private string _nowPlayingButtonsColor = "#A0FFFFFF";
        public string NowPlayingButtonsColor
        {
            get => _nowPlayingButtonsColor;
            set
            {
                _nowPlayingButtonsColor = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private string _nowPlayingTextColor = "#FFF0F0F0";
        public string NowPlayingTextColor
        {
            get => _nowPlayingTextColor;
            set
            {
                _nowPlayingTextColor = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _nowPlayingDarkMode;
        public bool NowPlayingDarkMode
        {
            get => _nowPlayingDarkMode;
            set
            {
                _nowPlayingDarkMode = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        // Carried across refresh → save so the media-source pin survives dashboard edits.
        private string _nowPlayingSourceId = "";
        public string NowPlayingSourceId
        {
            get => _nowPlayingSourceId;
            set
            {
                _nowPlayingSourceId = value ?? "";
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        public class NowPlayingSourceOption
        {
            public string AppId { get; set; } = "";
            public string DisplayName { get; set; } = "";
        }

        public System.Collections.ObjectModel.ObservableCollection<NowPlayingSourceOption> NowPlayingSourceOptions { get; }
            = new System.Collections.ObjectModel.ObservableCollection<NowPlayingSourceOption>();

        // Add-combo for the Discord priority list: same live sessions but the
        // "Automatic" entry means "anything else" ("*" wildcard, positionable).
        public System.Collections.ObjectModel.ObservableCollection<NowPlayingSourceOption> DiscordPriorityAddOptions { get; }
            = new System.Collections.ObjectModel.ObservableCollection<NowPlayingSourceOption>();

        public System.Windows.Input.ICommand RefreshNowPlayingSourcesCommand { get; private set; } = null!;

        private async System.Threading.Tasks.Task RefreshNowPlayingSourcesAsync()
        {
            try
            {
                string selected = _nowPlayingSourceId;
                NowPlayingSourceOptions.Clear();
                NowPlayingSourceOptions.Add(new NowPlayingSourceOption
                {
                    AppId = "",
                    DisplayName = Services.TranslationService.Instance["Db_NpSourceAuto"]
                });
                DiscordPriorityAddOptions.Clear();
                DiscordPriorityAddOptions.Add(new NowPlayingSourceOption
                {
                    AppId = "*",
                    DisplayName = Services.TranslationService.Instance["Db_NpSourceAuto"]
                });
                var mgr = await Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager.RequestAsync();
                foreach (var s in mgr.GetSessions())
                {
                    string appId = "";
                    bool playing = false;
                    string title = "";
                    try { appId = s.SourceAppUserModelId ?? ""; } catch { continue; }
                    if (string.IsNullOrEmpty(appId)) continue;
                    try { playing = s.GetPlaybackInfo()?.PlaybackStatus == Windows.Media.Control.GlobalSystemMediaTransportControlsSessionPlaybackStatus.Playing; } catch { }
                    try { title = (await s.TryGetMediaPropertiesAsync())?.Title ?? ""; } catch { }
                    string name = appId;
                    if (name.Contains('.')) name = name.Substring(0, name.LastIndexOf('.'));
                    if (!string.IsNullOrEmpty(title) && title.Length > 30) title = title.Substring(0, 30) + "…";
                    NowPlayingSourceOptions.Add(new NowPlayingSourceOption
                    {
                        AppId = appId,
                        DisplayName = (playing ? "▶ " : "") + name + (string.IsNullOrEmpty(title) ? "" : " — " + title)
                    });
                    DiscordPriorityAddOptions.Add(new NowPlayingSourceOption
                    {
                        AppId = appId,
                        DisplayName = (playing ? "▶ " : "") + name + (string.IsNullOrEmpty(title) ? "" : " — " + title)
                    });
                }
                // Pinned app currently absent → keep a waiting entry so the pin stays visible.
                if (!string.IsNullOrEmpty(selected) && !NowPlayingSourceOptions.Any(o => o.AppId == selected))
                {
                    string name = selected;
                    if (name.Contains('.')) name = name.Substring(0, name.LastIndexOf('.'));
                    NowPlayingSourceOptions.Add(new NowPlayingSourceOption { AppId = selected, DisplayName = "▶ " + name });
                }
            }
            catch { }
        }

        public class ClockSettings
        {
            public bool ShowSeconds { get; set; } = true;
            public bool Is24Hour { get; set; } = true;
            public string Color { get; set; } = "#7DD3FC";
            public double FontSize { get; set; } = 36;
        }

        public class NowPlayingSettings
        {
            public string Layout { get; set; } = "Classic";
            public bool ShowSeekBar { get; set; } = true;
            public bool ShowControls { get; set; } = true;
            public bool ShowAppLabel { get; set; } = true;
            public bool ShowCover { get; set; } = true;
            public string AccentColor { get; set; } = "#FF7DD3FC";
            public string ButtonsColor { get; set; } = "#A0FFFFFF";
            public string TextColor { get; set; } = "#FFF0F0F0";
            public string ForcedSourceAppId { get; set; } = "";
            public bool DarkMode { get; set; }
        }

        public class SysMonSettings
        {
            public bool ShowCpu { get; set; } = true;
            public bool ShowRam { get; set; } = true;
            public double Interval { get; set; } = 1.5;
        }

        public class PostItSettings
        {
            public string XamlText { get; set; } = "";
            public string BackgroundColor { get; set; } = "#FFE39C";
            public string TextColor { get; set; } = "#000000";
            public double FontSize { get; set; } = 14;
            public string FontFamily { get; set; } = "Segoe UI";
        }

        private string _postItBackgroundColor = "#FFE39C";
        public string PostItBackgroundColor
        {
            get => _postItBackgroundColor;
            set
            {
                _postItBackgroundColor = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private string _postItTextColor = "#000000";
        public string PostItTextColor
        {
            get => _postItTextColor;
            set
            {
                _postItTextColor = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        public class FootballFavTeam
        {
            public string Id { get; set; } = "";
            public string Name { get; set; } = "";
            public string Kind { get; set; } = "team";
            public string LeagueSlug { get; set; } = "";
        }

        public class FootballSettings
        {
            public List<string> Leagues { get; set; } = new List<string> { "eng.1", "esp.1", "ita.1", "ger.1", "fra.1" };
            public List<FootballFavTeam> Teams { get; set; } = new List<FootballFavTeam>();
            public int RefreshMinutes { get; set; } = 10;
            public int MaxMatches { get; set; } = 8;
            public bool ShowCrests { get; set; } = true;
            public int FinishedHours { get; set; } = 24;
            public string FinishedPosition { get; set; } = "top";
            public string FinishedTextColor { get; set; } = "#808080";
            public bool ShowFinishedHeader { get; set; } = true;
            public bool ShowFinishedDates { get; set; } = true;
            public string CardTheme { get; set; } = "classic";
            public string DateFormat { get; set; } = "daynumeric";
            public double CardScale { get; set; } = 1.0;
            public string MatchClickAction { get; set; } = "details";
            public bool ShowLiveOnDiscord { get; set; } = true;
        }

        public System.Collections.ObjectModel.ObservableCollection<FootballFavTeam> FootballFavTeams { get; }
            = new System.Collections.ObjectModel.ObservableCollection<FootballFavTeam>();

        public System.Windows.Input.ICommand FootballRemoveFavTeamCommand { get; private set; } = null!;
        public System.Windows.Input.ICommand FootballOpenFavoritesCommand { get; private set; } = null!;

        private int _footballRefreshMinutes = 10;
        public int FootballRefreshMinutes
        {
            get => _footballRefreshMinutes;
            set
            {
                _footballRefreshMinutes = Math.Clamp(value, 1, 60);
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private int _footballMaxMatches = 8;
        public int FootballMaxMatches
        {
            get => _footballMaxMatches;
            set
            {
                _footballMaxMatches = Math.Clamp(value, 1, 50);
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _footballShowCrests = true;
        public bool FootballShowCrests
        {
            get => _footballShowCrests;
            set
            {
                _footballShowCrests = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private int _footballFinishedHours = 24;
        public int FootballFinishedHours
        {
            get => _footballFinishedHours;
            set
            {
                _footballFinishedHours = Math.Clamp(value, 0, 720);
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private string _footballFinishedPosition = "top";
        public string FootballFinishedPosition
        {
            get => _footballFinishedPosition;
            set
            {
                _footballFinishedPosition = value == "top" ? "top" : "bottom";
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private string _footballFinishedTextColor = "#808080";
        public string FootballFinishedTextColor
        {
            get => _footballFinishedTextColor;
            set
            {
                _footballFinishedTextColor = value ?? "";
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _footballShowFinishedHeader = true;
        public bool FootballShowFinishedHeader
        {
            get => _footballShowFinishedHeader;
            set
            {
                _footballShowFinishedHeader = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _footballShowFinishedDates = true;
        public bool FootballShowFinishedDates
        {
            get => _footballShowFinishedDates;
            set
            {
                _footballShowFinishedDates = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private string _footballCardTheme = "classic";
        public string FootballCardTheme
        {
            get => _footballCardTheme;
            set
            {
                _footballCardTheme = value == "dark" ? "dark" : "classic";
                OnPropertyChanged();
                OnPropertyChanged(nameof(FootballCardSizeVisible));
                SaveSelectedWidgetCustomData();
            }
        }

        public bool FootballCardSizeVisible => _footballCardTheme == "dark";

        private string _footballDateFormat = "daynumeric";
        public string FootballDateFormat
        {
            get => _footballDateFormat;
            set
            {
                string f = (value ?? "").ToLowerInvariant();
                _footballDateFormat = (f == "numeric" || f == "daynumeric") ? f : "text";
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private double _footballCardScale = 1.0;
        public double FootballCardScale
        {
            get => _footballCardScale;
            set
            {
                _footballCardScale = Math.Clamp(value <= 0 ? 1.0 : value, 0.5, 1.5);
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private double _radioVolume = 0.8;
        public double RadioVolume
        {
            get => _radioVolume;
            set
            {
                _radioVolume = Math.Clamp(value, 0, 1);
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _radioShowInNowPlaying = true;
        public bool RadioShowInNowPlaying
        {
            get => _radioShowInNowPlaying;
            set
            {
                _radioShowInNowPlaying = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _radioShowOnDiscord = true;
        public bool RadioShowOnDiscord
        {
            get => _radioShowOnDiscord;
            set
            {
                _radioShowOnDiscord = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private string _radioAccentColor = "#7DD3FC";
        public string RadioAccentColor
        {
            get => _radioAccentColor;
            set
            {
                _radioAccentColor = string.IsNullOrEmpty(value) ? "#7DD3FC" : value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private double _radioCardOpacity = 1.0;
        public double RadioCardOpacity
        {
            get => _radioCardOpacity;
            set
            {
                _radioCardOpacity = Math.Clamp(value, 0.15, 1.0);
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private string _radioArtworkSource = "favicon";
        public string RadioArtworkSource
        {
            get => _radioArtworkSource;
            set
            {
                _radioArtworkSource = string.Equals(value, "itunes", StringComparison.OrdinalIgnoreCase) ? "itunes" : "favicon";
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private string _footballMatchClickAction = "details";
        public string FootballMatchClickAction
        {
            get => _footballMatchClickAction;
            set
            {
                _footballMatchClickAction = value == "google" ? "google" : "details";
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        private bool _footballShowLiveOnDiscord = true;
        public bool FootballShowLiveOnDiscord
        {
            get => _footballShowLiveOnDiscord;
            set
            {
                _footballShowLiveOnDiscord = value;
                OnPropertyChanged();
                SaveSelectedWidgetCustomData();
            }
        }

        /// <summary>Reloads the dashboard fav list from the widget's stored
        /// settings (favs added/removed via the widget menu or the Favorites
        /// dialog land here, so a dashboard save never wipes them).</summary>
        private void RefreshFootballFavTeamsFromStorage()
        {
            if (SelectedWidget == null || !SelectedWidgetIsFootball) return;
            try
            {
                Palisades.Plugins.FootballSettings? stored = null;
                if (!string.IsNullOrEmpty(SelectedWidget.CustomData))
                    stored = Newtonsoft.Json.JsonConvert.DeserializeObject<Palisades.Plugins.FootballSettings>(SelectedWidget.CustomData);
                FootballFavTeams.Clear();
                foreach (var t in stored?.Teams ?? Enumerable.Empty<Palisades.Plugins.FootballFavTeam>())
                {
                    if (t == null || string.IsNullOrEmpty(t.Id)) continue;
                    FootballFavTeams.Add(new FootballFavTeam
                    {
                        Id = t.Id,
                        Name = t.Name ?? "",
                        Kind = string.IsNullOrEmpty(t.Kind) ? "team" : t.Kind,
                        LeagueSlug = t.LeagueSlug ?? ""
                    });
                }
            }
            catch { }
        }

        private void RefreshSelectedWidgetSettings()
        {
            if (SelectedWidget == null) return;

            if (SelectedWidgetIsClock)
            {
                try
                {
                    var settings = new ClockSettings();
                    if (!string.IsNullOrEmpty(SelectedWidget.CustomData))
                    {
                        settings = Newtonsoft.Json.JsonConvert.DeserializeObject<ClockSettings>(SelectedWidget.CustomData) ?? new ClockSettings();
                    }
                    _isRefreshingSettings = true;
                    ClockShowSeconds = settings.ShowSeconds;
                    ClockIs24Hour = settings.Is24Hour;
                    ClockColor = settings.Color;
                    ClockFontSize = settings.FontSize;
                    _isRefreshingSettings = false;
                }
                catch { _isRefreshingSettings = false; }
            }
            else if (SelectedWidgetIsSystemMonitor)
            {
                try
                {
                    var settings = new SysMonSettings();
                    if (!string.IsNullOrEmpty(SelectedWidget.CustomData))
                    {
                        settings = Newtonsoft.Json.JsonConvert.DeserializeObject<SysMonSettings>(SelectedWidget.CustomData) ?? new SysMonSettings();
                    }
                    _isRefreshingSettings = true;
                    SysMonShowCpu = settings.ShowCpu;
                    SysMonShowRam = settings.ShowRam;
                    SysMonInterval = settings.Interval;
                    _isRefreshingSettings = false;
                }
                catch { _isRefreshingSettings = false; }
            }
            else if (SelectedWidgetIsNowPlaying)
            {
                try
                {
                    var settings = new NowPlayingSettings();
                    if (!string.IsNullOrEmpty(SelectedWidget.CustomData))
                    {
                        settings = Newtonsoft.Json.JsonConvert.DeserializeObject<NowPlayingSettings>(SelectedWidget.CustomData) ?? new NowPlayingSettings();
                    }
                    _isRefreshingSettings = true;
                    NowPlayingLayout = settings.Layout;
                    NowPlayingShowSeekBar = settings.ShowSeekBar;
                    NowPlayingShowControls = settings.ShowControls;
                    NowPlayingShowAppLabel = settings.ShowAppLabel;
                    NowPlayingShowCover = settings.ShowCover;
                    NowPlayingAccentColor = string.IsNullOrEmpty(settings.AccentColor) ? "#FF7DD3FC" : settings.AccentColor;
                    NowPlayingButtonsColor = string.IsNullOrEmpty(settings.ButtonsColor) ? "#A0FFFFFF" : settings.ButtonsColor;
                    NowPlayingTextColor = string.IsNullOrEmpty(settings.TextColor) ? "#FFF0F0F0" : settings.TextColor;
                    NowPlayingDarkMode = settings.DarkMode;
                    _nowPlayingSourceId = settings.ForcedSourceAppId ?? "";
                    OnPropertyChanged(nameof(NowPlayingSourceId));
                    _ = RefreshNowPlayingSourcesAsync();
                    _isRefreshingSettings = false;
                }
                catch { _isRefreshingSettings = false; }
            }
            else if (SelectedWidgetIsPostIt)
            {
                try
                {
                    var settings = new PostItSettings();
                    if (!string.IsNullOrEmpty(SelectedWidget.CustomData))
                    {
                        settings = Newtonsoft.Json.JsonConvert.DeserializeObject<PostItSettings>(SelectedWidget.CustomData) ?? new PostItSettings();
                    }
                    _isRefreshingSettings = true;
                    PostItBackgroundColor = string.IsNullOrEmpty(settings.BackgroundColor) ? "#FFE39C" : settings.BackgroundColor;
                    PostItTextColor = string.IsNullOrEmpty(settings.TextColor) ? "#000000" : settings.TextColor;
                    _isRefreshingSettings = false;
                }
                catch { _isRefreshingSettings = false; }
            }
            else if (SelectedWidgetIsFootball)
            {
                try
                {
                    var settings = new FootballSettings();
                    if (!string.IsNullOrEmpty(SelectedWidget.CustomData))
                    {
                        settings = Newtonsoft.Json.JsonConvert.DeserializeObject<FootballSettings>(SelectedWidget.CustomData) ?? new FootballSettings();
                    }
                    _isRefreshingSettings = true;
                    FootballRefreshMinutes = settings.RefreshMinutes <= 0 ? 10 : settings.RefreshMinutes;
                    FootballMaxMatches = settings.MaxMatches <= 0 ? 8 : settings.MaxMatches;
                    FootballShowCrests = settings.ShowCrests;
                    FootballFinishedHours = settings.FinishedHours < 0 ? 24 : settings.FinishedHours;
                    FootballFinishedPosition = (settings.FinishedPosition ?? "").ToLowerInvariant() == "top" ? "top" : "bottom";
                    FootballFinishedTextColor = settings.FinishedTextColor ?? "";
                    FootballShowFinishedHeader = settings.ShowFinishedHeader;
                    FootballShowFinishedDates = settings.ShowFinishedDates;
                    FootballCardTheme = (settings.CardTheme ?? "").ToLowerInvariant() == "dark" ? "dark" : "classic";
                    string df = (settings.DateFormat ?? "").ToLowerInvariant();
                    FootballDateFormat = (df == "numeric" || df == "daynumeric") ? df : "text";
                    FootballCardScale = settings.CardScale <= 0 ? 1.0 : settings.CardScale;
                    FootballMatchClickAction = (settings.MatchClickAction ?? "").ToLowerInvariant() == "google" ? "google" : "details";
                    FootballShowLiveOnDiscord = settings.ShowLiveOnDiscord;
                    RefreshFootballFavTeamsFromStorage();
                    _isRefreshingSettings = false;
                }
                catch { _isRefreshingSettings = false; }
            }
            else if (SelectedWidgetIsRadio)
            {
                try
                {
                    var settings = new RadioSettings();
                    if (!string.IsNullOrEmpty(SelectedWidget.CustomData))
                    {
                        settings = Newtonsoft.Json.JsonConvert.DeserializeObject<RadioSettings>(SelectedWidget.CustomData) ?? new RadioSettings();
                    }
                    _isRefreshingSettings = true;
                    RadioVolume = settings.Volume <= 0 ? 0.8 : settings.Volume;
                    RadioShowInNowPlaying = settings.ShowInNowPlaying;
                    RadioShowOnDiscord = settings.ShowOnDiscord;
                    RadioAccentColor = string.IsNullOrEmpty(settings.AccentColor) ? "#7DD3FC" : settings.AccentColor;
                    RadioCardOpacity = settings.CardOpacity <= 0 ? 1.0 : settings.CardOpacity;
                    RadioArtworkSource = string.Equals(settings.ArtworkSource, "itunes", StringComparison.OrdinalIgnoreCase) ? "itunes" : "favicon";
                    _isRefreshingSettings = false;
                }
                catch { _isRefreshingSettings = false; }
            }
        }

        private void SaveSelectedWidgetCustomData()
        {
            if (SelectedWidget == null || _isRefreshingSettings) return;

            if (SelectedWidgetIsClock)
            {
                var settings = new ClockSettings
                {
                    ShowSeconds = ClockShowSeconds,
                    Is24Hour = ClockIs24Hour,
                    Color = ClockColor,
                    FontSize = ClockFontSize
                };
                SelectedWidget.CustomData = Newtonsoft.Json.JsonConvert.SerializeObject(settings);
            }
            else if (SelectedWidgetIsSystemMonitor)
            {
                var settings = new SysMonSettings
                {
                    ShowCpu = SysMonShowCpu,
                    ShowRam = SysMonShowRam,
                    Interval = SysMonInterval
                };
                SelectedWidget.CustomData = Newtonsoft.Json.JsonConvert.SerializeObject(settings);
            }
            else if (SelectedWidgetIsNowPlaying)
            {
                var settings = new NowPlayingSettings
                {
                    Layout = NowPlayingLayout,
                    ShowSeekBar = NowPlayingShowSeekBar,
                    ShowControls = NowPlayingShowControls,
                    ShowAppLabel = NowPlayingShowAppLabel,
                    ShowCover = NowPlayingShowCover,
                    AccentColor = NowPlayingAccentColor,
                    ButtonsColor = NowPlayingButtonsColor,
                    TextColor = NowPlayingTextColor,
                    ForcedSourceAppId = _nowPlayingSourceId,
                    DarkMode = NowPlayingDarkMode
                };
                SelectedWidget.CustomData = Newtonsoft.Json.JsonConvert.SerializeObject(settings);
            }
            else if (SelectedWidgetIsPostIt)
            {
                // Preserve XamlText/FontSize/FontFamily: only colors come from the dashboard.
                var settings = new PostItSettings();
                try
                {
                    if (!string.IsNullOrEmpty(SelectedWidget.CustomData))
                        settings = Newtonsoft.Json.JsonConvert.DeserializeObject<PostItSettings>(SelectedWidget.CustomData) ?? new PostItSettings();
                }
                catch { }
                settings.BackgroundColor = PostItBackgroundColor;
                settings.TextColor = PostItTextColor;
                SelectedWidget.CustomData = Newtonsoft.Json.JsonConvert.SerializeObject(settings);
            }
            else if (SelectedWidgetIsFootball)
            {
                // Merge with stored teams: favs added via the widget menu or the
                // Favorites dialog must survive a dashboard save (e.g. changing
                // the refresh interval). Leagues are preserved as stored — the
                // dashboard no longer edits them.
                var storedTeams = new List<Palisades.Plugins.FootballFavTeam>();
                var storedLeagues = new List<string>();
                try
                {
                    if (!string.IsNullOrEmpty(SelectedWidget.CustomData))
                    {
                        var stored = Newtonsoft.Json.JsonConvert.DeserializeObject<Palisades.Plugins.FootballSettings>(SelectedWidget.CustomData);
                        if (stored != null)
                        {
                            storedTeams = stored.Teams ?? new List<Palisades.Plugins.FootballFavTeam>();
                            storedLeagues = stored.Leagues ?? new List<string>();
                        }
                    }
                }
                catch { }
                var mergedTeams = new Dictionary<string, Palisades.Plugins.FootballFavTeam>(StringComparer.OrdinalIgnoreCase);
                foreach (var t in storedTeams)
                {
                    if (t == null || string.IsNullOrEmpty(t.Id)) continue;
                    mergedTeams[t.Id] = new Palisades.Plugins.FootballFavTeam
                    {
                        Id = t.Id,
                        Name = t.Name ?? "",
                        Kind = string.IsNullOrEmpty(t.Kind) ? "team" : t.Kind,
                        LeagueSlug = t.LeagueSlug ?? ""
                    };
                }
                foreach (var t in FootballFavTeams)
                {
                    if (t == null || string.IsNullOrEmpty(t.Id)) continue;
                    string kind = string.IsNullOrEmpty(t.Kind) ? "team" : t.Kind;
                    if (mergedTeams.TryGetValue(t.Id, out var cur))
                    {
                        cur.Name = t.Name ?? cur.Name;
                        cur.Kind = kind;
                        if (!string.IsNullOrEmpty(t.LeagueSlug)) cur.LeagueSlug = t.LeagueSlug;
                    }
                    else
                        mergedTeams[t.Id] = new Palisades.Plugins.FootballFavTeam { Id = t.Id, Name = t.Name ?? "", Kind = kind, LeagueSlug = t.LeagueSlug ?? "" };
                }
                var settings = new FootballSettings
                {
                    Leagues = storedLeagues.Count > 0 ? storedLeagues : new List<string> { "eng.1", "esp.1", "ita.1", "ger.1", "fra.1", "tur.1" },
                    Teams = mergedTeams.Values.Select(t => new FootballFavTeam { Id = t.Id, Name = t.Name, Kind = t.Kind, LeagueSlug = t.LeagueSlug }).ToList(),
                    RefreshMinutes = FootballRefreshMinutes,
                    MaxMatches = FootballMaxMatches,
                    ShowCrests = FootballShowCrests,
                    FinishedHours = FootballFinishedHours,
                    FinishedPosition = FootballFinishedPosition,
                    FinishedTextColor = FootballFinishedTextColor,
                    ShowFinishedHeader = FootballShowFinishedHeader,
                    ShowFinishedDates = FootballShowFinishedDates,
                    CardTheme = FootballCardTheme,
                    DateFormat = FootballDateFormat,
                    CardScale = FootballCardScale,
                    MatchClickAction = FootballMatchClickAction,
                    ShowLiveOnDiscord = FootballShowLiveOnDiscord
                };
                SelectedWidget.CustomData = Newtonsoft.Json.JsonConvert.SerializeObject(settings);
                // Football live presence needs its source id in the Discord priority list.
                if (FootballShowLiveOnDiscord && !DiscordSourcePriorityItems.Any(id => id == "football"))
                {
                    DiscordSourcePriorityItems.Add("football");
                    SaveDiscordPriority();
                }
            }
            else if (SelectedWidgetIsRadio)
            {
                // Preserve favorites/LastUuid: only volume comes from the dashboard.
                var settings = new RadioSettings();
                try
                {
                    if (!string.IsNullOrEmpty(SelectedWidget.CustomData))
                        settings = Newtonsoft.Json.JsonConvert.DeserializeObject<RadioSettings>(SelectedWidget.CustomData) ?? new RadioSettings();
                }
                catch { }
                settings.Volume = RadioVolume;
                settings.ShowInNowPlaying = RadioShowInNowPlaying;
                settings.ShowOnDiscord = RadioShowOnDiscord;
                settings.AccentColor = RadioAccentColor;
                settings.CardOpacity = RadioCardOpacity;
                settings.ArtworkSource = RadioArtworkSource;
                SelectedWidget.CustomData = Newtonsoft.Json.JsonConvert.SerializeObject(settings);
                // Radio presence needs its source id in the Discord priority list.
                if (RadioShowOnDiscord && !DiscordSourcePriorityItems.Any(id => id == "Radio"))
                {
                    DiscordSourcePriorityItems.Add("Radio");
                    SaveDiscordPriority();
                }
            }

            // Widget îlot sans équivalent bureau : persiste dans GadgetTypeDefaults.
            // Widget bureau dont le type est aussi dans l'îlot : propage tout de suite
            // pour que l'îlot reprenne les mêmes réglages.
            try
            {
                if (SelectedWidget != null
                    && (_selectedWidgetIsIsland || DynamicIslandService.Instance.IsPinned(SelectedWidget.GadgetType)))
                    GadgetTypeDefaults.Instance.Remember(SelectedWidget.GadgetType, SelectedWidget.CustomData);
            }
            catch { }

            PluginService.Instance.SaveGadgets(_activeWidgets.ToList());
        }

        public void LoadActiveWidgets()
        {
            var list = PluginService.Instance.LoadGadgets();

            // 1. Remove widgets that are no longer active
            for (int i = _activeWidgets.Count - 1; i >= 0; i--)
            {
                var w = _activeWidgets[i];
                if (!list.Any(item => item.Id == w.Id))
                {
                    w.PropertyChanged -= Widget_PropertyChanged;
                    _activeWidgets.RemoveAt(i);
                }
            }

            // 2. Add or update widgets
            foreach (var item in list)
            {
                var existing = _activeWidgets.FirstOrDefault(w => w.Id == item.Id);
                if (existing == null)
                {
                    item.PropertyChanged += Widget_PropertyChanged;
                    _activeWidgets.Add(item);
                }
                else
                {
                    // Update properties in-place, temporarily unsubscribing to avoid PropertyChanged recursion/save loop
                    existing.PropertyChanged -= Widget_PropertyChanged;
                    existing.Title = item.Title;
                    existing.X = item.X;
                    existing.Y = item.Y;
                    existing.Width = item.Width;
                    existing.Height = item.Height;
                    existing.HideHeader = item.HideHeader;
                    existing.CustomData = item.CustomData;
                    existing.Opacity = item.Opacity;
                    existing.MarginLeft = item.MarginLeft;
                    existing.MarginTop = item.MarginTop;
                    existing.MarginRight = item.MarginRight;
                    existing.MarginBottom = item.MarginBottom;
                    existing.PaddingLeft = item.PaddingLeft;
                    existing.PaddingTop = item.PaddingTop;
                    existing.PaddingRight = item.PaddingRight;
                    existing.PaddingBottom = item.PaddingBottom;
                    existing.BgColor = item.BgColor;
                    existing.BgOpacity = item.BgOpacity;
                    existing.BorderColor = item.BorderColor;
                    existing.BorderThicknessValue = item.BorderThicknessValue;
                    existing.CornerRadiusValue = item.CornerRadiusValue;
                    existing.HeaderBgColor = item.HeaderBgColor;
                    existing.HeaderBorderColor = item.HeaderBorderColor;
                    existing.TitleColor = item.TitleColor;
                    existing.TitleFontSize = item.TitleFontSize;
                    existing.IsLocked = item.IsLocked;
                    existing.DockToTaskbar = item.DockToTaskbar;
                    existing.BarLeft = item.BarLeft;
                    existing.BarTop = item.BarTop;
                    existing.BarShowResizeHandle = item.BarShowResizeHandle;
                    existing.BarFullWidth = item.BarFullWidth;
                    existing.BarHideFullscreen = item.BarHideFullscreen;
                    existing.PropertyChanged += Widget_PropertyChanged;
                }
            }

            // 3. Keep Selection if it still exists (skip island-only proxies:
            //    they aren't in ActiveWidgets and must not be cleared).
            if (SelectedWidget != null && !_selectedWidgetIsIsland)
            {
                var stillExists = _activeWidgets.FirstOrDefault(w => w.Id == SelectedWidget.Id);
                if (stillExists != null)
                {
                    if (SelectedWidget != stillExists)
                    {
                        SelectedWidget = stillExists;
                    }
                }
                else
                {
                    SelectedWidget = null;
                }
            }
        }

        private void Widget_PropertyChanged(object? sender, PropertyChangedEventArgs e)
        {
            PluginService.Instance.SaveGadgets(_activeWidgets.ToList());
            // A football widget saves its own CustomData when favs change via
            // the widget menu/dialog: mirror it into the dashboard list so the
            // next dashboard save can't wipe them.
            if (!_isRefreshingSettings
                && sender is PluginGadgetItem item && ReferenceEquals(item, SelectedWidget)
                && SelectedWidgetIsFootball
                && e.PropertyName == nameof(PluginGadgetItem.CustomData))
            {
                RefreshFootballFavTeamsFromStorage();
            }
        }

        public ICommand SetThemeCommand { get; }
        public ICommand ApplyThemeToAllContainersCommand { get; }
        public ICommand ApplyThemeToSpecificContainerCommand { get; }
        public ICommand CreateContainerCommand { get; }
        public ICommand DeleteContainerCommand { get; }
        public ICommand ToggleIconsCommand { get; }
        public ICommand ToggleAutoSortCommand { get; }
        public ICommand ToggleAutoSnapshotCommand { get; }
        public ICommand ExitCommand { get; }
        public ICommand SaveAllCommand { get; }
        public ICommand ResetThemeCommand { get; }
        public ICommand ShowAllContainersCommand { get; }
        public ICommand HideAllContainersCommand { get; }

        // Snapshot commands
        public ICommand CreateSnapshotCommand { get; }
        public ICommand RestoreSnapshotCommand { get; }
        public ICommand DeleteSnapshotCommand { get; }
        public ICommand RenameSnapshotCommand { get; }
        public ICommand ClearAllSnapshotsCommand { get; }

        // Sort commands
        public ICommand SortAllCommand { get; }
        public ICommand SortUnassignedCommand { get; }
        public ICommand RefreshAllContainersCommand { get; }

        // New feature commands
        public ICommand SyncAllFolderPortalsCommand { get; }
        public ICommand ApplyOptionsToAllCommand { get; }
        public ICommand CopyPropertiesFromCommand { get; }
        public ICommand ExportConfigCommand { get; }
        public ICommand ImportConfigCommand { get; }
        public ICommand HardResetCommand { get; }
        public ICommand ToggleStartupCommand { get; }

        // Plugin commands
        public ICommand TogglePluginCommand { get; }
        public ICommand SpawnGadgetCommand { get; }
        public ICommand RefreshPluginsCommand { get; }
        public ICommand DeleteGadgetCommand { get; }

        // Quick Actions commands
        public ICommand CreateNormalContainerCommand { get; }
        public ICommand CreateSvgContainerCommand { get; }
        public ICommand CreateFolderPortalCommand { get; }
        public ICommand CreateAndroidFolderContainerCommand { get; }
        public ICommand SpawnClockCommand { get; }
        public ICommand SpawnSysMonCommand { get; }
        public ICommand SpawnPostItCommand { get; }
        public bool IsStartupEnabled
        {
            get
            {
                try
                {
                    using var rk = Registry.CurrentUser.OpenSubKey(
                        @"Software\Microsoft\Windows\CurrentVersion\Run", false);
                    return rk?.GetValue("Palisades") != null;
                }
                catch { return false; }
            }
        }
        public ICommand ApplyDefaultsToContainerCommand { get; }
        public ICommand NavigateHomeCommand { get; }
        public ICommand SaveDefaultOptionsCommand { get; }
        public ICommand ImportDefaultsFromContainerCommand { get; }

        private ContainerViewModel? _importSourceContainer;
        public ContainerViewModel? ImportSourceContainer
        {
            get => _importSourceContainer;
            set { _importSourceContainer = value; OnPropertyChanged(); }
        }

        public ObservableCollection<DestinationOption> DestinationOptions { get; } = new();

        public void RefreshDestinationOptions()
        {
            var current = DefaultModel.AutoSortTargetIdentifier ?? "";
            DestinationOptions.Clear();
            DestinationOptions.Add(new DestinationOption(TranslationService.Instance["DestinationOption_Desktop"], ""));
            foreach (var c in Containers)
                DestinationOptions.Add(new DestinationOption(c.Name, c.Identifier));
            OnPropertyChanged(nameof(DestinationOptions));

            // Rebuilding the items resets the ComboBox selection; restore the
            // saved identifier and tell the binding to re-resolve it.
            if (!string.Equals(DefaultModel.AutoSortTargetIdentifier ?? "", current, StringComparison.Ordinal))
            {
                DefaultModel.AutoSortTargetIdentifier = current;
                ContainerManager.Instance.SaveDefaults(DefaultModel);
            }
            OnPropertyChanged(nameof(AutoSortTargetIdentifier));
        }

        public ObservableCollection<SnapshotModel> Snapshots { get; } = new();

        public ObservableCollection<ContributorModel> Contributors { get; } = new();

        public async Task FetchContributorsAsync()
        {
            try
            {
                using var client = new System.Net.Http.HttpClient();
                client.DefaultRequestHeaders.UserAgent.TryParseAdd("Palisades");
                client.Timeout = TimeSpan.FromSeconds(5);
                var json = await client.GetStringAsync("https://api.github.com/repos/Walkoud/Palisades/contributors");
                var list = Newtonsoft.Json.JsonConvert.DeserializeObject<List<ContributorModel>>(json);
                if (list == null) return;

                Contributors.Clear();
                foreach (var c in list.OrderByDescending(c => c.Contributions))
                    Contributors.Add(c);
                OnPropertyChanged(nameof(Contributors));
            }
            catch
            {
                // Silently fail — network issue or rate limit
            }
        }

        public event Action? RequestExit;
        public event Action<ContainerViewModel>? RequestEditContainer;
        public void InvokeRequestEditContainer(ContainerViewModel vm)
        {
            try
            {
                System.IO.File.AppendAllText(
                    System.IO.Path.Combine(System.IO.Path.GetTempPath(), "palisades-android-perf.log"),
                    $"{DateTime.Now:HH:mm:ss.fff} InvokeRequestEditContainer name='{vm?.Name}' android={vm?.IsAndroidFolderContainer} subscribers={(RequestEditContainer?.GetInvocationList().Length ?? 0)}{Environment.NewLine}");
            }
            catch { }
            RequestEditContainer?.Invoke(vm);
        }
        public event Action<ContainerViewModel>? RequestShowContainer;
        public event Action<ContainerViewModel>? RequestChangeFolderPortalPath;
        public event Action<ContainerViewModel>? RequestRecenter;
        public event Action? ThemeChanged;
        public event Action? RequestRebuildOverlay;
        public event Action? DefaultsImported;
        public event Action<double, double>? RequestCreateFolderPortal;
        public Func<List<NoteItem>>? GetNotesFromOverlay { get; set; }

        /// <summary>
        /// Show a container window by firing the RequestShowContainer event.
        /// Must be called from within MainViewModel since events can only be invoked by the declaring class.
        /// </summary>
        public void ShowContainerWindow(ContainerViewModel vm)
        {
            RequestShowContainer?.Invoke(vm);
        }

        /// <summary>Copies every appearance/behavior property from one container
        /// model to another via a JSON clone and reflection, so new model fields
        /// are included automatically. Identity, geometry, shortcuts, watch-folder
        /// target, per-resolution positions and password state stay with the target.</summary>
        private static void CopyContainerModelProperties(Palisades.Models.ContainerModel src, Palisades.Models.ContainerModel dst)
        {
            var clone = Newtonsoft.Json.JsonConvert.DeserializeObject<Palisades.Models.ContainerModel>(
                Newtonsoft.Json.JsonConvert.SerializeObject(src));
            if (clone == null) return;
            var excluded = new System.Collections.Generic.HashSet<string>
            {
                nameof(Palisades.Models.ContainerModel.Identifier),
                nameof(Palisades.Models.ContainerModel.Name),
                nameof(Palisades.Models.ContainerModel.X),
                nameof(Palisades.Models.ContainerModel.Y),
                nameof(Palisades.Models.ContainerModel.Width),
                nameof(Palisades.Models.ContainerModel.Height),
                nameof(Palisades.Models.ContainerModel.SortOrder),
                nameof(Palisades.Models.ContainerModel.Shortcuts),
                nameof(Palisades.Models.ContainerModel.FolderPortalPath),
                nameof(Palisades.Models.ContainerModel.ResolutionPositions),
                nameof(Palisades.Models.ContainerModel.PasswordHash),
                nameof(Palisades.Models.ContainerModel.EncryptedShortcuts),
                nameof(Palisades.Models.ContainerModel.IsPasswordLocked),
                nameof(Palisades.Models.ContainerModel.IsVisible),
                nameof(Palisades.Models.ContainerModel.IsExpanded),
                nameof(Palisades.Models.ContainerModel.IsAndroidFolderContainer),
                nameof(Palisades.Models.ContainerModel.IsSvgButtonContainer),
                nameof(Palisades.Models.ContainerModel.AutoSortTargetIdentifier),
                nameof(Palisades.Models.ContainerModel.DiscordClientId),
            };
            foreach (var prop in typeof(Palisades.Models.ContainerModel).GetProperties())
            {
                if (!prop.CanWrite || excluded.Contains(prop.Name)) continue;
                prop.SetValue(dst, prop.GetValue(clone));
            }
        }

        public MainViewModel()
        {
            _manager = ContainerManager.Instance;
            _theme = ThemeService.Instance;

            Containers.CollectionChanged += (_, _) => RefreshDestinationOptions();
            RefreshDestinationOptions();

            SetThemeCommand = new RelayCommand<string>(theme =>
            {
                if (theme != null)
                {
                    SelectedThemeName = theme;
                }
            });
            ApplyThemeToAllContainersCommand = new RelayCommand(() =>
            {
                if (!string.IsNullOrEmpty(SelectedThemeName))
                {
                    foreach (var c in Containers)
                        c.ContainerThemeName = SelectedThemeName;
                }
            });
            ApplyThemeToSpecificContainerCommand = new RelayCommand(() =>
            {
                if (ApplyTargetContainer != null && !string.IsNullOrEmpty(SelectedThemeName))
                {
                    ApplyTargetContainer.ContainerThemeName = SelectedThemeName;
                }
            });

            CreateContainerCommand = new RelayCommand(() => CreateContainer());
            DeleteContainerCommand = new RelayCommand<ContainerViewModel>(DeleteContainer);
            RefreshNowPlayingSourcesCommand = new RelayCommand(() => _ = RefreshNowPlayingSourcesAsync());
            FootballRemoveFavTeamCommand = new RelayCommand<FootballFavTeam>(fav =>
            {
                if (fav == null || SelectedWidget == null) return;
                var existing = FootballFavTeams.FirstOrDefault(t => t.Id == fav.Id);
                if (existing != null)
                    FootballFavTeams.Remove(existing);
                // Purge from storage too, otherwise the save-merge below
                // would resurrect it from the stored snapshot.
                try
                {
                    if (!string.IsNullOrEmpty(SelectedWidget.CustomData))
                    {
                        var stored = Newtonsoft.Json.JsonConvert.DeserializeObject<Palisades.Plugins.FootballSettings>(SelectedWidget.CustomData);
                        if (stored?.Teams != null && stored.Teams.RemoveAll(t => t != null && string.Equals(t.Id, fav.Id, StringComparison.OrdinalIgnoreCase)) > 0)
                            SelectedWidget.CustomData = Newtonsoft.Json.JsonConvert.SerializeObject(stored);
                    }
                }
                catch { }
                SaveSelectedWidgetCustomData();
            });
            FootballOpenFavoritesCommand = new RelayCommand(() =>
            {
                if (SelectedWidget == null || !SelectedWidgetIsFootball) return;
                try
                {
                    var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                        .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                    var view = overlay?.GetGadgetChildView(SelectedWidget.Id) as Palisades.Plugins.FootballView;
                    if (view == null) return;
                    new Palisades.Plugins.FootballTeamSearchWindow(view).Show();
                }
                catch { }
            });
            DiscordPriorityAddCommand = new RelayCommand(() =>
            {
                string id = (DiscordPriorityAddId ?? "").Trim();
                if (!string.IsNullOrEmpty(id) && !DiscordSourcePriorityItems.Contains(id))
                {
                    DiscordSourcePriorityItems.Add(id);
                    SaveDiscordPriority();
                }
            });
            DiscordPriorityRemoveCommand = new RelayCommand(() =>
            {
                if (!string.IsNullOrEmpty(DiscordPrioritySelected) && DiscordSourcePriorityItems.Contains(DiscordPrioritySelected))
                {
                    DiscordSourcePriorityItems.Remove(DiscordPrioritySelected);
                    SaveDiscordPriority();
                }
            });
            DiscordPriorityUpCommand = new RelayCommand(() =>
            {
                int i = !string.IsNullOrEmpty(DiscordPrioritySelected) ? DiscordSourcePriorityItems.IndexOf(DiscordPrioritySelected) : -1;
                if (i > 0)
                {
                    DiscordSourcePriorityItems.Move(i, i - 1);
                    SaveDiscordPriority();
                }
            });
            DiscordPriorityDownCommand = new RelayCommand(() =>
            {
                int i = !string.IsNullOrEmpty(DiscordPrioritySelected) ? DiscordSourcePriorityItems.IndexOf(DiscordPrioritySelected) : -1;
                if (i >= 0 && i < DiscordSourcePriorityItems.Count - 1)
                {
                    DiscordSourcePriorityItems.Move(i, i + 1);
                    SaveDiscordPriority();
                }
            });

            // Quick Actions commands
            CreateNormalContainerCommand = new RelayCommand(() => {
                var vm = CreateContainer();
                if (vm != null)
                {
                    vm.IsSvgButtonContainer = false;
                    ContainerManager.Instance.Save();
                }
            });
            CreateSvgContainerCommand = new RelayCommand(() => {
                var vm = CreateContainer();
                if (vm != null)
                {
                    vm.IsSvgButtonContainer = true;
                    ContainerManager.Instance.Save();
                }
            });
            CreateFolderPortalCommand = new RelayCommand(() => RequestCreateFolderPortal?.Invoke(100, 100));
            CreateAndroidFolderContainerCommand = new RelayCommand(() =>
            {
                var model = _manager.CreateContainer(TranslationService.Instance["Db_AndroidFolder"]);
                model.IsAndroidFolderContainer = true;
                model.Width = ContainerModel.AndroidFolderTileSize;
                model.Height = ContainerModel.AndroidFolderTileSize;
                model.CornerRadius = 24;
                model.AutoHide = false;
                model.Shortcuts.Clear();
                _manager.Save();
                var vm = CreateContainerVm(model);
                Containers.Add(vm);
                RequestShowContainer?.Invoke(vm);
            });

            SpawnClockCommand = new RelayCommand(() => SpawnBuiltInGadget("com.palisades.plugin.clock", "Clock"));
            SpawnSysMonCommand = new RelayCommand(() => SpawnBuiltInGadget("com.palisades.plugin.sysmon", "SysMon"));
            SpawnPostItCommand = new RelayCommand(() => SpawnBuiltInGadget("com.palisades.plugin.postit", "PostIt"));
            ToggleIconsCommand = new RelayCommand(ToggleIcons);
            ToggleAutoSortCommand = new RelayCommand(() => IsAutoSortEnabled = !IsAutoSortEnabled);
            ToggleAutoSnapshotCommand = new RelayCommand(() => IsAutoSnapshotEnabled = !IsAutoSnapshotEnabled);
            ExitCommand = new RelayCommand(() => Application.Current.Shutdown());
            SaveAllCommand = new RelayCommand(_manager.Save);
            ResetThemeCommand = new RelayCommand(ResetTheme);
            ShowAllContainersCommand = new RelayCommand(() => { foreach (var c in Containers) c.IsVisible = true; });
            HideAllContainersCommand = new RelayCommand(() => { foreach (var c in Containers) c.IsVisible = false; });

            // Snapshot commands
            CreateSnapshotCommand = new RelayCommand(() =>
            {
                var count = Snapshots.Count(s => s.Type == "Manual") + 1;
                var name = $"{TranslationService.Instance["Snapshots_Title"]} {count}";
                SnapshotManager.Instance.CreateSnapshot(name, "Manual");
            });
            RestoreSnapshotCommand = new RelayCommand<string>(id =>
            {
                var snap = SnapshotManager.Instance.RestoreSnapshot(id);
                if (snap != null)
                {
                    RefreshContainers();
                    RequestRebuildOverlay?.Invoke();
                    var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                        .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                    overlay?.RebuildNotes();
                    overlay?.RebuildGadgets();
                }
            });

            GetNotesFromOverlay = () =>
            {
                var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                    .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                return overlay?.GetNotes() ?? new List<NoteItem>();
            };
            DeleteSnapshotCommand = new RelayCommand<string>(id =>
            {
                SnapshotManager.Instance.DeleteSnapshot(id);
                var existing = Snapshots.FirstOrDefault(s => s.Identifier == id);
                if (existing != null) Snapshots.Remove(existing);
            });
            RenameSnapshotCommand = new RelayCommand<string>(id =>
            {
                var snap = Snapshots.FirstOrDefault(s => s.Identifier == id);
                if (snap == null) return;
                // Triggered from XAML via a rename dialog — handled in code-behind
            });

            ClearAllSnapshotsCommand = new RelayCommand(() =>
            {
                var result = MessageBox.Show(
                    TranslationService.Instance["Dialog_ClearSnapshotsConfirm"],
                    TranslationService.Instance["Snapshots_Title"],
                    MessageBoxButton.YesNo, MessageBoxImage.Question);
                if (result == MessageBoxResult.Yes)
                {
                    SnapshotManager.Instance.ClearAllSnapshots();
                }
            });

            // Sort commands
            SortAllCommand = new RelayCommand(() =>
            {
                string? selectedId = SelectedContainer?.Identifier;
                _manager.SortAllShortcuts(false);
                RefreshContainers();
                if (selectedId != null)
                    SelectedContainer = Containers.FirstOrDefault(vm => vm.Identifier == selectedId);
                RequestRebuildOverlay?.Invoke();
            });
            SortUnassignedCommand = new RelayCommand(() =>
            {
                if (SelectedContainer == null) return;
                string? selectedId = SelectedContainer.Identifier;
                _manager.CollectDesktopItemsIntoContainer(SelectedContainer.Model);
                RefreshContainers();
                if (selectedId != null)
                    SelectedContainer = Containers.FirstOrDefault(vm => vm.Identifier == selectedId);
                RequestRebuildOverlay?.Invoke();
            });
            RefreshAllContainersCommand = new RelayCommand(() =>
            {
                foreach (var vm in Containers)
                    vm.RefreshHeader();
            });

            SyncAllFolderPortalsCommand = new RelayCommand(() =>
            {
                foreach (var vm in Containers)
                {
                    if (!string.IsNullOrEmpty(vm.FolderPortalPath))
                    {
                        var container = ContainerManager.Instance.GetContainer(vm.Identifier);
                        if (container != null)
                        {
                            container.Shortcuts.Clear();
                            var dir = new System.IO.DirectoryInfo(vm.FolderPortalPath);
                            if (dir.Exists)
                            {
                                foreach (var subDir in dir.EnumerateDirectories())
                                {
                                    try
                                    {
                                        container.Shortcuts.Add(new ShortcutItem
                                        {
                                            Name = subDir.Name,
                                            TargetPath = subDir.FullName,
                                            WorkingDirectory = vm.FolderPortalPath,
                                            IconPath = subDir.FullName
                                        });
                                    }
                                    catch { }
                                }
                                foreach (var file in dir.EnumerateFiles())
                                {
                                    try
                                    {
                                        if (file.Extension.Equals(".lnk", StringComparison.OrdinalIgnoreCase))
                                        {
                                            var item = ShortcutItem.FromLnk(file.FullName);
                                            if (item != null) container.Shortcuts.Add(item);
                                        }
                                        else if (file.Extension.Equals(".url", StringComparison.OrdinalIgnoreCase))
                                        {
                                            var item = ShortcutItem.FromUrl(file.FullName);
                                            if (item != null) container.Shortcuts.Add(item);
                                        }
                                        else
                                        {
                                            container.Shortcuts.Add(new ShortcutItem
                                            {
                                                Name = System.IO.Path.GetFileNameWithoutExtension(file.Name),
                                                TargetPath = file.FullName,
                                                WorkingDirectory = vm.FolderPortalPath,
                                                IconPath = file.FullName
                                            });
                                        }
                                    }
                                    catch { }
                                }
                            }
                            ContainerManager.Instance.Save();
                            vm.RefreshHeader();
                        }
                    }
                }
                RequestRebuildOverlay?.Invoke();
            });

            NavigateHomeCommand = new RelayCommand(() => SelectedContainer = null);

            SaveDefaultOptionsCommand = new RelayCommand(() =>
            {
                if (_defaultModel != null)
                    ContainerManager.Instance.SaveDefaults(_defaultModel);
            });

            ImportDefaultsFromContainerCommand = new RelayCommand(() =>
            {
                var src = ImportSourceContainer;
                if (src == null) return;
                ContainerManager.Instance.ApplyModelTo(DefaultModel, src.Model);
                DefaultsImported?.Invoke();
            }, () => ImportSourceContainer != null);

            ApplyDefaultsToContainerCommand = new RelayCommand(() =>
            {
                var target = SelectedContainer;
                if (target == null) return;
                ContainerManager.Instance.ApplyDefaults(target.Model);
                target.RefreshAllBindings();
                ContainerManager.Instance.Save();
            }, () => SelectedContainer != null);

            ApplyOptionsToAllCommand = new RelayCommand(() =>
            {
                bool useDefaults = SelectedContainer == null;
                var src = SelectedContainer ?? new ContainerViewModel(DefaultModel);

                var t = TranslationService.Instance;
                var result = MessageBox.Show(
                    useDefaults
                        ? t["Dialog_ApplyDefaultsToAll"]
                        : t["Dialog_ApplySelectedToAll"],
                    t["Dialog_Confirmation"], MessageBoxButton.YesNo, MessageBoxImage.Question);
                if (result != MessageBoxResult.Yes) return;

                foreach (var c in Containers)
                {
                    if (!useDefaults && c == src) continue;
                    CopyContainerModelProperties(src.Model, c.Model);
                    c.Save();
                    c.RefreshAllBindings();
                }

                ContainerManager.Instance.SaveDefaults(DefaultModel);
            });

            CopyPropertiesFromCommand = new RelayCommand(() =>
            {
                var src = CopySourceContainer;
                var target = SelectedContainer;
                if (src == null || target == null || src == target) return;

                var t = TranslationService.Instance;
                var result = MessageBox.Show(
                    string.Format(t["Dialog_CopyContainerProperties"], src.Name, target.Name),
                    t["Dialog_Confirmation"], MessageBoxButton.YesNo, MessageBoxImage.Question);
                if (result != MessageBoxResult.Yes) return;

                // Full model-level copy (see CopyContainerModelProperties).
                CopyContainerModelProperties(src.Model, target.Model);
                target.Save();
                target.RefreshAllBindings();
            }, () => SelectedContainer != null && CopySourceContainer != null && CopySourceContainer != SelectedContainer);

            ExportConfigCommand = new RelayCommand(() =>
            {
                try
                {
                    var dialog = new Microsoft.Win32.SaveFileDialog
                    {
                        Filter = "JSON files (*.json)|*.json",
                        FileName = $"Palisades_config_{DateTime.Now:yyyyMMdd}.json"
                    };
                    if (dialog.ShowDialog() == true)
                    {
                        var config = new
                        {
                            AppVersion = AppVersion,
                            Containers = _manager.Containers.Select(c => c),
                            Defaults = ContainerManager.Instance.LoadDefaults(),
                            Notes = GetNotesFromOverlay?.Invoke() ?? ContainerManager.Instance.LoadNotes(),
                            Plugins = PluginService.Instance.Plugins.ToDictionary(p => p.Plugin.Id, p => p.IsEnabled),
                            Gadgets = PluginService.Instance.LoadGadgets(),
                            Snapshots = SnapshotManager.Instance.Snapshots.ToList()
                        };
                        File.WriteAllText(dialog.FileName,
                            Newtonsoft.Json.JsonConvert.SerializeObject(config,
                                Newtonsoft.Json.Formatting.Indented));
                        MessageBox.Show(TranslationService.Instance["Dialog_ExportSuccess"], TranslationService.Instance["Dialog_Export"],
                            MessageBoxButton.OK, MessageBoxImage.Information);
                    }
                }
                catch (Exception ex)
                {
                    MessageBox.Show(string.Format(TranslationService.Instance["Dialog_ExportError"], ex.Message), TranslationService.Instance["Dialog_Export"],
                        MessageBoxButton.OK, MessageBoxImage.Error);
                }
            });

            ImportConfigCommand = new RelayCommand(() =>
            {
                try
                {
                    var dialog = new Microsoft.Win32.OpenFileDialog
                    {
                        Filter = "JSON files (*.json)|*.json"
                    };
                    if (dialog.ShowDialog() == true)
                    {
                        var t2 = TranslationService.Instance;
                        var json = File.ReadAllText(dialog.FileName);

                        // Version check: warn when the backup comes from an
                        // older, newer, or unknown app version.
                        string backupVersion = "";
                        try
                        {
                            var ver = Newtonsoft.Json.JsonConvert.DeserializeAnonymousType(json,
                                new { AppVersion = "" });
                            backupVersion = (ver?.AppVersion ?? "").Trim();
                        }
                        catch { }
                        string currentVersion = AppVersion;
                        string title;
                        string message;
                        if (string.IsNullOrEmpty(backupVersion))
                        {
                            title = t2["Dialog_VersionMismatch"];
                            message = t2["Dialog_ImportVersionUnknown"];
                        }
                        else if (CompareVersions(backupVersion, currentVersion) == 0)
                        {
                            title = t2["Dialog_Confirmation"];
                            message = t2["Dialog_ImportWarning"];
                        }
                        else if (CompareVersions(backupVersion, currentVersion) < 0)
                        {
                            title = t2["Dialog_VersionMismatch"];
                            message = string.Format(t2["Dialog_ImportVersionOlder"], backupVersion, currentVersion);
                        }
                        else
                        {
                            title = t2["Dialog_VersionMismatch"];
                            message = string.Format(t2["Dialog_ImportVersionNewer"], backupVersion, currentVersion);
                        }
                        var result = MessageBox.Show(message, title, MessageBoxButton.YesNo, MessageBoxImage.Warning);
                        if (result != MessageBoxResult.Yes) return;

                        var data = Newtonsoft.Json.JsonConvert.DeserializeAnonymousType(json,
                            new {
                                Containers = new List<ContainerModel>(),
                                Defaults = (ContainerModel?)null,
                                Notes = new List<NoteItem>(),
                                Plugins = (Dictionary<string, bool>?)null,
                                Gadgets = (List<PluginGadgetItem>?)null,
                                Snapshots = (List<SnapshotModel>?)null
                            });

                        if (data?.Containers == null) return;

                        if (data.Plugins != null)
                        {
                            foreach (var p in PluginService.Instance.Plugins)
                            {
                                if (data.Plugins.TryGetValue(p.Plugin.Id, out bool isEnabled))
                                    p.IsEnabled = isEnabled;
                            }
                            PluginService.Instance.SaveSettings();
                        }

                        if (data.Gadgets != null)
                        {
                            PluginService.Instance.SaveGadgets(data.Gadgets);
                        }

                        // Restore snapshots if present (replaces current ones)
                        if (data.Snapshots != null)
                            SnapshotManager.Instance.ImportSnapshots(data.Snapshots);

                        foreach (var c in _manager.Containers.ToList())
                            _manager.DeleteContainer(c.Identifier);

                        foreach (var model in data.Containers)
                        {
                            var created = _manager.CreateContainer(model.Name);
                            ContainerManager.Instance.ApplyModelTo(created, model);
                        }

                        // Restore notes if present
                        if (data.Notes?.Count > 0)
                            ContainerManager.Instance.SaveNotes(data.Notes);

                        _manager.Save();
                        LoadContainers();
                        OnPropertyChanged(nameof(Containers));

                        var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                            .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                        overlay?.RebuildNotes();

                        MessageBox.Show(TranslationService.Instance["Dialog_ImportSuccess"],
                            TranslationService.Instance["Dialog_Import"], MessageBoxButton.OK, MessageBoxImage.Information);

                        if (Application.Current is App app)
                            app.RestartApplication();
                        else
                            Application.Current.Shutdown();
                    }
                }
                catch (Exception ex)
                {
                    MessageBox.Show(string.Format(TranslationService.Instance["Dialog_ExportError"], ex.Message), TranslationService.Instance["Dialog_Import"],
                        MessageBoxButton.OK, MessageBoxImage.Error);
                }
            });

            HardResetCommand = new RelayCommand(() =>
            {
                try
                {
                    var t = TranslationService.Instance;
                    var result = MessageBox.Show(
                        t["Dialog_HardResetWarning"],
                        t["Dialog_HardResetTitle"], MessageBoxButton.YesNo, MessageBoxImage.Warning);
                    if (result != MessageBoxResult.Yes) return;

                    string appData = Path.Combine(
                        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Palisades");

                    if (Directory.Exists(appData))
                        foreach (var file in Directory.GetFiles(appData, "*.json"))
                            try { File.Delete(file); } catch { }

                    string backupDir = Path.Combine(appData, "backups");
                    if (Directory.Exists(backupDir))
                        try { Directory.Delete(backupDir, true); } catch { }

                    foreach (var c in Containers.ToList())
                        _manager.DeleteContainer(c.Identifier);
                    Containers.Clear();
                    OnPropertyChanged(nameof(Containers));
                    RefreshDestinationOptions();

                    var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                        .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                    if (overlay != null)
                    {
                        foreach (var n in overlay.GetNotes().ToList())
                            overlay.RemoveNote(n);
                        overlay.RebuildContainers(Containers);
                    }

                    foreach (var s in SnapshotManager.Instance.Snapshots.ToList())
                        SnapshotManager.Instance.DeleteSnapshot(s.Identifier);

                    try { DesktopService.ShowDesktopIcons(); } catch { }

                    var exePath = System.Diagnostics.Process.GetCurrentProcess().MainModule!.FileName;
                    try { System.Diagnostics.Process.Start(exePath); } catch { }
                    System.Windows.Application.Current.Shutdown();
                }
                catch (Exception ex)
                {
                    MessageBox.Show(string.Format(TranslationService.Instance["Dialog_ExportError"], ex.Message), TranslationService.Instance["Dialog_HardResetTitle"],
                        MessageBoxButton.OK, MessageBoxImage.Error);
                }
            });

            ToggleStartupCommand = new RelayCommand(() =>
            {
                try
                {
                    const string key = @"Software\Microsoft\Windows\CurrentVersion\Run";
                    const string appName = "Palisades";
                    using var rk = Registry.CurrentUser.OpenSubKey(key, true);
                    if (rk == null) return;
                    var current = rk.GetValue(appName) as string;
                    if (current != null)
                    {
                        rk.DeleteValue(appName);
                        MessageBox.Show(TranslationService.Instance["Dialog_StartupDisabled"],
                            TranslationService.Instance["Dialog_Startup"], MessageBoxButton.OK, MessageBoxImage.Information);
                    }
                    else
                    {
                        string exePath = System.Diagnostics.Process.GetCurrentProcess().MainModule!.FileName;
                        rk.SetValue(appName, $"\"{exePath}\" --autostart");
                        MessageBox.Show(TranslationService.Instance["Dialog_StartupEnabled"],
                            TranslationService.Instance["Dialog_Startup"], MessageBoxButton.OK, MessageBoxImage.Information);
                    }
                    OnPropertyChanged(nameof(IsStartupEnabled));
                }
                catch (Exception ex)
                {
                    MessageBox.Show(string.Format(TranslationService.Instance["Dialog_ExportError"], ex.Message), TranslationService.Instance["Dialog_Startup"],
                        MessageBoxButton.OK, MessageBoxImage.Error);
                }
            });

            // Load existing snapshots
            foreach (var snap in SnapshotManager.Instance.Snapshots.OrderBy(s => s.Type == "Auto" ? 1 : 0))
                Snapshots.Add(snap);

            SnapshotManager.Instance.SnapshotsChanged += () =>
            {
                Snapshots.Clear();
                foreach (var snap in SnapshotManager.Instance.Snapshots.OrderBy(s => s.Type == "Auto" ? 1 : 0))
                    Snapshots.Add(snap);
                OnPropertyChanged(nameof(Snapshots));
            };

            // Load default options
            var loaded = ContainerManager.Instance.LoadDefaults();
            if (loaded != null)
                DefaultModel = loaded;

            // Backfill the default Discord Client ID for configs saved before it existed.
            if (string.IsNullOrWhiteSpace(DefaultModel.DiscordClientId))
            {
                DefaultModel.DiscordClientId = "1545537283749318669";
                ContainerManager.Instance.SaveDefaults(DefaultModel);
            }

            ApplyDiscordSettings();
            ReloadDiscordPriority();
            _ = RefreshNowPlayingSourcesAsync();

            if (DefaultModel.IsAutoSortEnabled)
                AutoSortManager.Instance.Start();
            else
                AutoSortManager.Instance.Stop();

            TogglePluginCommand = new RelayCommand<PluginWrapper>(wrapper =>
            {
                if (wrapper == null) return;
                var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                    .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                if (overlay != null)
                {
                    PluginService.Instance.TogglePlugin(wrapper.Plugin.Id, !wrapper.IsEnabled, this, overlay);
                    OnPropertyChanged(nameof(Plugins));
                    OnPropertyChanged(nameof(SelectedPluginHasGadgets));
                    OnPropertyChanged(nameof(SelectedPluginGadgets));
                }
            });

            SpawnGadgetCommand = new RelayCommand<PluginGadget>(gadget =>
            {
                if (gadget == null || SelectedPlugin == null) return;
                var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                    .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                overlay?.SpawnGadget(SelectedPlugin.Plugin.Id, gadget.GadgetType);
            });

            RefreshPluginsCommand = new RelayCommand(() =>
            {
                var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                    .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                if (overlay != null)
                {
                    PluginService.Instance.Initialize(this, overlay);
                    OnPropertyChanged(nameof(Plugins));
                    if (SelectedPlugin != null)
                    {
                        SelectedPlugin = Plugins.FirstOrDefault(p => p.Plugin.Id == SelectedPlugin.Plugin.Id);
                    }
                }
            });

            DeleteGadgetCommand = new RelayCommand<PluginGadgetItem>(item =>
            {
                if (item == null) return;
                var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                    .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
                overlay?.RemoveGadget(item.Id);
                if (SelectedWidget?.Id == item.Id)
                    SelectedWidget = null;
            });

            PluginService.Instance.GadgetsChanged += LoadActiveWidgets;
            LoadActiveWidgets();

            IslandWidgetUpCommand = new RelayCommand<IslandWidgetOption>(opt =>
            {
                if (opt == null) return;
                DynamicIslandService.Instance.MovePinned(opt.GadgetType, -1);
            });
            IslandWidgetDownCommand = new RelayCommand<IslandWidgetOption>(opt =>
            {
                if (opt == null) return;
                DynamicIslandService.Instance.MovePinned(opt.GadgetType, +1);
            });
            DynamicIslandService.Instance.Changed += OnIslandServiceChanged;
            PluginService.Instance.PluginsChanged += RefreshIslandWidgets;
            RefreshIslandWidgets();

            LoadContainers();
        }

        public void LoadContainers()
        {
            Containers.Clear();

            foreach (var container in _manager.Containers)
            {
                var vm = CreateContainerVm(container);
                Containers.Add(vm);
            }

            OnPropertyChanged(nameof(Containers));
            RefreshDestinationOptions();
        }

        private ContainerViewModel CreateContainerVm(ContainerModel container)
        {
            var vm = new ContainerViewModel(container);
            vm.RequestClose += () => DeleteContainer(vm);
            vm.RequestEdit += () => RequestEditContainer?.Invoke(vm);
            vm.RequestDuplicate += () => DuplicateContainer(vm);
            vm.FolderPortalPathChanged += _ => RequestChangeFolderPortalPath?.Invoke(vm);
            vm.RequestRecenter += () => RequestRecenter?.Invoke(vm);
            return vm;
        }

        public void RefreshContainers()
        {
            LoadContainers();
        }

        public ContainerViewModel? CreateContainer(string? name = null)
        {
            var model = _manager.CreateContainer(name ?? TranslationService.Instance["Menu_NewContainer"]);
            _theme.ApplyPresetToContainer(model);
            var vm = CreateContainerVm(model);
            Containers.Add(vm);

            // Show the new container
            RequestShowContainer?.Invoke(vm);

            return vm;
        }

        public void DeleteContainer(ContainerViewModel? vm)
        {
            if (vm == null) return;
            _manager.DeleteContainer(vm.Identifier);
            Containers.Remove(vm);
        }

        public void DuplicateContainer(ContainerViewModel? source)
        {
            if (source == null) return;
            var model = _manager.DuplicateContainer(source.Model);
            var vm = CreateContainerVm(model);
            Containers.Add(vm);
            RequestShowContainer?.Invoke(vm);
        }

        private void ToggleIcons()
        {
            if (DesktopService.AreIconsHidden)
                DesktopService.ShowDesktopIcons();
            else
                DesktopService.HideDesktopIcons();

            IconsHidden = DesktopService.AreIconsHidden;
        }

        private void ResetTheme()
        {
            _theme.ResetToDefaults();
            OnPropertyChanged(nameof(IsDarkMode));
            OnPropertyChanged(nameof(SelectedThemeName));
            ApplyOldTheme();
        }

        private void ApplyOldTheme()
        {
            ThemeChanged?.Invoke();
        }

        private void ApplyThemeColorsToAll()
        {
            var preset = _theme.CurrentPreset;
            if (preset == null) return;
            foreach (var c in Containers)
            {
                c.HeaderColor = (Color)ColorConverter.ConvertFromString(preset.HeaderColor);
                c.BodyColor = (Color)ColorConverter.ConvertFromString(preset.BodyColor);
                c.TitleColor = (Color)ColorConverter.ConvertFromString(preset.TitleColor);
                c.LabelsColor = (Color)ColorConverter.ConvertFromString(preset.LabelsColor);
            }
            ThemeChanged?.Invoke();
        }

        public void NotifyRebuildOverlay()
        {
            RequestRebuildOverlay?.Invoke();
        }

        private void SpawnBuiltInGadget(string pluginId, string gadgetType)
        {
            var overlay = System.Windows.Application.Current.Windows.OfType<Window>()
                .FirstOrDefault(w => w is DesktopOverlayWindow) as DesktopOverlayWindow;
            if (overlay == null) return;

            // Auto-enable the plugin if it's currently disabled
            var plugin = PluginService.Instance.Plugins.FirstOrDefault(p => p.Plugin.Id == pluginId);
            if (plugin != null && !plugin.IsEnabled)
            {
                PluginService.Instance.TogglePlugin(pluginId, true, this, overlay);
            }

            overlay.SpawnGadget(pluginId, gadgetType);
        }

        /// <summary>Spawns any registered gadget (used by the dynamic New+ widgets menu).</summary>
        public void SpawnGadget(string pluginId, string gadgetType)
        {
            SpawnBuiltInGadget(pluginId, gadgetType);
        }

        public event PropertyChangedEventHandler? PropertyChanged;
        protected void OnPropertyChanged([CallerMemberName] string? name = null)
        {
            PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(name));
        }
    }

    public class DestinationOption
    {
        public string Name { get; set; }
        public string Identifier { get; set; }
        public bool IsDesktop => string.IsNullOrEmpty(Identifier);

        public DestinationOption(string name, string identifier)
        {
            Name = name;
            Identifier = identifier;
        }
    }
}
