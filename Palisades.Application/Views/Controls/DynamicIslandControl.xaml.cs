using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Threading;
using Palisades.Services;
using WinForms = System.Windows.Forms;
using Palisades.ViewModels;

namespace Palisades.Views.Controls
{
    public partial class DynamicIslandControl : UserControl
    {
        public DynamicIslandViewModel IslandVm => DynamicIslandViewModel.Instance;

        /// <summary>False inside the taskbar bar window (the bar drags as a whole).</summary>
        public bool EnableFreeDrag { get; set; } = true;
        /// <summary>True inside the taskbar bar window (card grows upward).</summary>
        public bool ForceExpandUp { get; set; }
        /// <summary>True for the taskbar bar host (owns the shared views when pinned).</summary>
        public bool IsBarHost { get; set; }

        // Free placement : glisser le fond de la pilule, ou ALT + glisser depuis n'importe oÃ¹
        private bool _dragArmed;
        private bool _dragging;
        private Point _dragStartScreen;
        private double _dragStartLeft;
        private double _dragStartTop;

        // Survol : ouvre aprÃ¨s dÃ©lai, referme au dÃ©part (seulement si ouvert par survol)
        private readonly DispatcherTimer _hoverOpenTimer;
        private readonly DispatcherTimer _hoverCloseTimer;
        private bool _hoverOpened;
        private bool _animating;
        private DispatcherTimer _hoverPoll = null!;

        // Easings partagÃ©s + gelÃ©s : zÃ©ro alloc par frame d'anim
        private static readonly CubicEase EaseOut;
        private static readonly CubicEase EaseIn;

        static DynamicIslandControl()
        {
            EaseOut = new CubicEase { EasingMode = EasingMode.EaseOut };
            EaseIn = new CubicEase { EasingMode = EasingMode.EaseIn };
            try { EaseOut.Freeze(); EaseIn.Freeze(); } catch { }
        }

        private System.ComponentModel.PropertyChangedEventHandler? _vmHandler;
        private Action? _serviceHandler;
        private bool _subscribed;

        private void SubscribeToShared()
        {
            if (_subscribed) return;
            _subscribed = true;
            IslandVm.PropertyChanged += _vmHandler;
            DynamicIslandService.Instance.Changed += _serviceHandler;
        }

        private void UnsubscribeFromShared()
        {
            if (!_subscribed) return;
            _subscribed = false;
            try { IslandVm.PropertyChanged -= _vmHandler; } catch { }
            try { DynamicIslandService.Instance.Changed -= _serviceHandler; } catch { }
            try { _hoverPoll?.Stop(); } catch { }
            try { _hoverOpenTimer?.Stop(); } catch { }
            try { _hoverCloseTimer?.Stop(); } catch { }
        }

        public DynamicIslandControl()
        {
            InitializeComponent();
            DataContext = IslandVm;
            _vmHandler = (_, e) =>
            {
                if (e.PropertyName == nameof(DynamicIslandViewModel.State))
                    AnimateExpand();
                else                 if (e.PropertyName == nameof(DynamicIslandViewModel.CurrentWidget))
                {
                    AnimateWidgetSwitch();
                    ScrollSelectedIntoView();
                    LogSnapshot("select");
                }
            };
            _serviceHandler = () => Dispatcher.Invoke(() =>
            {
                ApplyExpandDirection();
                ClearFixedWidth();
                ApplyTimingSettings();
                SyncWidgetHost();
                var svc = DynamicIslandService.Instance;
                try
                {
                    if (svc.Enabled) _hoverPoll?.Start();
                    else _hoverPoll?.Stop();
                }
                catch { }
                if (svc.Enabled && !_warmedUp)
                {
                    _warmedUp = true;
                    Dispatcher.BeginInvoke(new Action(WarmupLayout), DispatcherPriority.Background);
                }
            });
            SubscribeToShared();
            Unloaded += (_, _) => UnsubscribeFromShared();
            ExpandedPanel.SizeChanged += OnExpandedSizeChanged;
            // Pastille centrÃ©e FIXE : en alignement Left/Right, un changement de
            // largeur du contenu dÃ©calerait la pastille (en Center c'est stable).
            // On compense la marge pour garder le CENTRE (pas de boucle sondage).
            SizeChanged += (_, e) =>
            {
                try
                {
                    if (IsBarHost) return; // la barre gÃ¨re sa fenÃªtre elle-mÃªme
                    if (!e.WidthChanged || e.PreviousSize.Width <= 0 || ActualWidth <= 0) return;
                    double dW = e.PreviousSize.Width - ActualWidth;
                    if (Math.Abs(dW) < 2.0) return;
                    if (HorizontalAlignment == HorizontalAlignment.Left)
                        Margin = new Thickness(Margin.Left + dW / 2, Margin.Top, Margin.Right, Margin.Bottom);
                    else if (HorizontalAlignment == HorizontalAlignment.Right)
                        Margin = new Thickness(Margin.Left, Margin.Top, Margin.Right + dW / 2, Margin.Bottom);
                }
                catch { }
            };
            Loaded += (_, _) =>
            {
                _animating = false;
                try { IslandVm.IsClosing = false; } catch { }
                SubscribeToShared();
                if (DynamicIslandService.Instance.Enabled) { try { _hoverPoll?.Start(); } catch { } }
                ApplyExpandDirection();
                ClearFixedWidth();
                ApplyTimingSettings();
                SyncWidgetHost();
                // Replié = Collapsed = taille 0 (les vues restent chargées quand même)
                ExpandedPanel.Visibility = IslandVm.IsExpanded ? Visibility.Visible : Visibility.Collapsed;
                // Warmup : un vrai passage layout (Visible + measure) en fond pour que
                // la 1re ouverture n'ait rien Ã  mesurer sur le thread UI (fini le freeze)
                if (DynamicIslandService.Instance.Enabled)
                {
                    _warmedUp = true;
                    Dispatcher.BeginInvoke(new Action(WarmupLayout),
                        DispatcherPriority.Background);
                }
            };

            _hoverOpenTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(250) };
            _hoverOpenTimer.Tick += (_, _) =>
            {
                _hoverOpenTimer.Stop();
                _openPending = false;
                DoHoverOpen(IslandVm.IsClosing);
            };
            _hoverCloseTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(700) };
            _hoverCloseTimer.Tick += (_, _) =>
            {
                _hoverCloseTimer.Stop();
                _hoverCloseTimer.Interval = TimeSpan.FromMilliseconds(Math.Max(100, DynamicIslandService.Instance.HoverCloseDelayMs));
                DoHoverClose();
            };
            _hoverPoll = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(40) };
            _hoverPoll.Tick += (_, _) => HoverPollTick();
            if (DynamicIslandService.Instance.Enabled) _hoverPoll.Start();
        }

        private bool _hoverInside;
        private bool _openPending;
        private bool _closePending;
        private DateTime _closeDueAt = DateTime.MinValue;
        private Point _lastPollMouse;
        private bool _hasLastPollMouse;
        private bool _blockedLogged;
        private DateTime _retryOpenUntil = DateTime.MinValue;

        /// <summary>True pendant un drag de la barre : gèle l'ouverture/fermeture
        /// par survol (sinon l'îlot se rouvre/ferme pendant qu'on le déplace).</summary>
        public bool SuppressHover { get; set; }

        /// <summary>Présence souris évaluée sur géométrie live + hystérésis 8px :
        /// les bornes qui bougent sous un curseur fixe ne génèrent aucun flip.</summary>
        /// <summary>Mouse-hook entry (see DesktopOverlayWindow.LowLevelMouseProc):
        /// poll timers in this background process are subject to OS timer
        /// coalescing, hook move messages are not. Queues the same entry logic
        /// as the poll transition at Input priority; poll remains the fallback
        /// and still owns exit/occlusion handling.</summary>
        public void NotifyHookEnter()
        {
            try
            {
                Dispatcher.BeginInvoke(new Action(() =>
                {
                    try
                    {
                        if (!DynamicIslandService.Instance.Enabled) return;
                        if (IslandVm.State != IslandState.Compact) return;
                        _hoverInside = true;
                        _retryOpenUntil = DateTime.UtcNow.AddMilliseconds(600);
                        HLog("HOOK-ENTER");
                        TryStartOpen();
                    }
                    catch { }
                }), System.Windows.Threading.DispatcherPriority.Input);
            }
            catch { }
        }

        private static bool SegmentIntersectsRect(Point a, Point b, double x, double y, double w, double h)
        {
            // Liang-Barsky clip of segment [a,b] against the rect.
            double dx = b.X - a.X, dy = b.Y - a.Y;
            double t0 = 0, t1 = 1;
            if (Math.Abs(dx) < 1e-9) { if (a.X < x || a.X > x + w) return false; }
            else
            {
                double ta = (x - a.X) / dx, tb = (x + w - a.X) / dx;
                if (ta > tb) (ta, tb) = (tb, ta);
                t0 = Math.Max(t0, ta); t1 = Math.Min(t1, tb);
                if (t0 > t1) return false;
            }
            if (Math.Abs(dy) < 1e-9) { if (a.Y < y || a.Y > y + h) return false; }
            else
            {
                double ta = (y - a.Y) / dy, tb = (y + h - a.Y) / dy;
                if (ta > tb) (ta, tb) = (tb, ta);
                t0 = Math.Max(t0, ta); t1 = Math.Min(t1, tb);
                if (t0 > t1) return false;
            }
            return true;
        }

        private void HoverPollTick()
        {
            try
            {
                if (!DynamicIslandService.Instance.Enabled) return;
                if (Visibility != Visibility.Visible) return;
                if (SuppressHover) return;
                // Suspended (fullscreen auto-pause) / host window hidden: the
                // poll used to keep doing PointToScreen on an invisible window.
                var hostWin = Window.GetWindow(this);
                if (hostWin == null || !hostWin.IsVisible) return;
                if (hostWin is DesktopOverlayWindow dov && dov.IsSuspended) return;
                if (_pillMenuOpen) return;
                if (_dragging || _dragArmed) return;
                double w = ActualWidth, h = ActualHeight;
                if (w <= 0 || h <= 0) return;
                Point origin;
                try
                {
                    origin = PointToScreen(new Point(0, 0));
                    // PointToScreen ne voit pas le RenderTransform d'un descendant :
                    // en expand-up, RootShift (GPU) sort le visuel de la boîte layout.
                    origin.X += RootShift.X;
                    origin.Y += RootShift.Y;
                }
                catch { return; }
                var dpi = VisualTreeHelper.GetDpi(this);
                double dx = dpi.DpiScaleX > 0 ? dpi.DpiScaleX : 1;
                double dy = dpi.DpiScaleY > 0 ? dpi.DpiScaleY : 1;
                System.Drawing.Point mp;
                try { mp = WinForms.Control.MousePosition; }
                catch { return; }
                double mx = mp.X / dx, my = mp.Y / dy;
                bool inside = mx >= origin.X && mx <= origin.X + w
                    && my >= origin.Y && my <= origin.Y + h;
                bool outside = mx < origin.X - 8 || mx > origin.X + w + 8
                    || my < origin.Y - 8 || my > origin.Y + h + 8;
                // Fast flicks cross the 44px pill entirely between two polls:
                // no tick ever samples the cursor inside and the hover is
                // simply missed. A segment crossing counts as an entry (the
                // open tick re-checks live state anyway).
                bool crossed = _hasLastPollMouse
                    && SegmentIntersectsRect(_lastPollMouse, new Point(mx, my), origin.X, origin.Y, w, h);
                _lastPollMouse = new Point(mx, my);
                _hasLastPollMouse = true;
                // Occultation : une vraie fenÃªtre par-dessus avec curseur fixe ne
                // gÃ©nÃ¨re ni event ni changement gÃ©o -> sans ce test l'Ã®lot reste
                // ouvert sous l'app ("se ferme plus") ou ne s'ouvre pas au
                // dÃ©soccultage ("s'ouvre pas"). MÃªme processus = dedans (menusâ€¦).
                bool blocked = false;
                if (inside)
                {
                    try { blocked = IsOccludedByForeignWindow(mp.X, mp.Y); } catch { blocked = false; }
                }
                if (inside && blocked && !_blockedLogged)
                {
                    _blockedLogged = true;
                    HLog($"HOVER-BLOCKED mouse=({mx:0},{my:0})");
                }
                else if (!blocked) _blockedLogged = false;
                // Lazy: formatting this every 120ms tick was pure waste; it is
                // only consumed by the HOVER-IN/OUT log lines below.
                string Geo() => $"rect=({origin.X:0},{origin.Y:0},{w:0}x{h:0}) mouse=({mx:0},{my:0}) occ={blocked} shift={RootShift.Y:0} panelH={ExpandedPanel.ActualHeight:0}";
                if ((inside || crossed) && !blocked)
                {
                    if (!_hoverInside)
                    {
                        _hoverInside = true;
                        HLog($"HOVER-IN state={IslandVm.State} anim={_animating} synth={crossed && !inside} {Geo()}");
                        _hoverCloseTimer.Stop();
                        _closePending = false;
                        TryStartOpen();
                        // If the entry landed during the previous animation's tail,
                        // the _animating gate above drops the open: arm a short
                        // retry window instead of missing the hover entirely.
                        _retryOpenUntil = DateTime.UtcNow.AddMilliseconds(600);
                    }
                    else if (!_openPending && IslandVm.State == IslandState.Compact && DateTime.UtcNow < _retryOpenUntil)
                    {
                        TryStartOpen();
                    }
                }
                else if (outside || blocked)
                {
                    if (_hoverInside)
                    {
                        _hoverInside = false;
                        HLog($"HOVER-OUT hoverOpened={_hoverOpened} state={IslandVm.State} anim={_animating} {Geo()}");
                        _hoverOpenTimer.Stop();
                        _openPending = false;
                        TryStartClose();
                    }
                }
                if (_closePending && !_hoverInside && DateTime.UtcNow >= _closeDueAt)
                    DoHoverClose();

                // Bande morte 0-8px non occultÃ©e : garde l'Ã©tat (pas de flip sur micro-jitter)
            }
            catch { }
        }

        private void DoHoverClose()
        {
            bool flap = HoverFlapGuard();
            HLog($"CLOSE-TICK hoverOpened={_hoverOpened} over={_hoverInside} state={IslandVm.State} anim={_animating} flapOk={flap}");
            if (!flap)
            {
                // Flap-guard calm: retry at expiry instead of dropping the close
                // (dropping it here left the island stuck open after spam).
                _closePending = true;
                _closeDueAt = _hoverCalmUntil.AddMilliseconds(50);
                try
                {
                    double waitMs = Math.Clamp((_hoverCalmUntil - DateTime.UtcNow).TotalMilliseconds + 50, 200, 10500);
                    _hoverCloseTimer.Interval = TimeSpan.FromMilliseconds(waitMs);
                    _hoverCloseTimer.Start();
                }
                catch { }
                return;
            }
            if (_hoverOpened && !_hoverInside && IslandVm.State == IslandState.Expanded && !_animating)
            {
                _closePending = false;
                IslandVm.State = IslandState.Compact;
            }
            // else: mouse back inside (pending cleared at HOVER-IN) or still
            // animating - the poll re-checks the due close every tick.
        }

        private void DoHoverOpen(bool interruptClose)
        {
            var svc = DynamicIslandService.Instance;
            bool flap = HoverFlapGuard();
            HLog($"OPEN-TICK hover={svc.ExpandOnHover} over={_hoverInside} state={IslandVm.State} drag={_dragging} armed={_dragArmed} anim={_animating} alt={IsAltHeld()} flapOk={flap}");
            if (!flap)
            {
                // Retry at calm expiry instead of dropping the open; the poll
                // retry window (600ms) is far shorter than the calm (10s).
                _openPending = true;
                try
                {
                    double waitMs = Math.Clamp((_hoverCalmUntil - DateTime.UtcNow).TotalMilliseconds + 50, 200, 10500);
                    _hoverOpenTimer.Interval = TimeSpan.FromMilliseconds(waitMs);
                    _hoverOpenTimer.Start();
                }
                catch { }
                return;
            }
            // Seulement depuis l'etat replie, jamais en drag/ALT : pas de boucle.
            // interruptClose: re-hover during the closing fold reopens at once
            // instead of waiting for the fold to finish (PlayOpenAnim resets
            // the close transforms/clip).
            if (svc.ExpandOnHover
                && _hoverInside && IslandVm.State == IslandState.Compact
                && !_dragging && !_dragArmed && (!_animating || interruptClose) && !IsAltHeld())
            {
                _hoverOpened = true;
                IslandVm.State = IslandState.Expanded;
            }
        }

        private void TryStartOpen()
        {
            try
            {
                var svc = DynamicIslandService.Instance;
                bool interruptClose = IslandVm.IsClosing;
                if (svc.ExpandOnHover && !_openPending
                    && IslandVm.State == IslandState.Compact
                    && !_dragging && !_dragArmed && (!_animating || interruptClose) && !IsAltHeld())
                {
                    HLog($"TIMER-OPEN start ({svc.HoverOpenDelayMs}ms)");
                    _openPending = true;
                    if (svc.HoverOpenDelayMs <= 0)
                    {
                        // A zero-interval DispatcherTimer is at the mercy of OS
                        // timer coalescing for background windows (measured
                        // 271-878ms delays on a 0ms timer). Open synchronously.
                        _openPending = false;
                        DoHoverOpen(interruptClose);
                    }
                    else
                    {
                        _hoverOpenTimer.Interval = TimeSpan.FromMilliseconds(Math.Max(1, svc.HoverOpenDelayMs));
                        _hoverOpenTimer.Start();
                    }
                }
            }
            catch { }
        }

        private void TryStartClose()
        {
            try
            {
                if (_hoverOpened && IslandVm.State == IslandState.Expanded)
                {
                    _hoverCloseTimer.Interval = TimeSpan.FromMilliseconds(Math.Max(100, DynamicIslandService.Instance.HoverCloseDelayMs));
                    _closePending = true;
                    _closeDueAt = DateTime.UtcNow.AddMilliseconds(Math.Max(100, DynamicIslandService.Instance.HoverCloseDelayMs));
                    HLog($"TIMER-CLOSE start ({DynamicIslandService.Instance.HoverCloseDelayMs}ms)");
                    _hoverCloseTimer.Start();
                }
            }
            catch { }
        }

        private static bool IsAltHeld()
            => (Keyboard.Modifiers & ModifierKeys.Alt) != 0;

        [System.Runtime.InteropServices.DllImport("user32.dll")]
        private static extern IntPtr WindowFromPoint(POINT pt);

        [System.Runtime.InteropServices.DllImport("user32.dll")]
        private static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);

        [System.Runtime.InteropServices.DllImport("user32.dll", EntryPoint = "GetWindow")]
        private static extern IntPtr GetWindowNative(IntPtr hWnd, uint uCmd);

        [System.Runtime.InteropServices.DllImport("user32.dll")]
        private static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);

        private static readonly IntPtr HWND_TOPMOST = new(-1);
        private const uint SWP_NOSIZE_ = 0x0001, SWP_NOMOVE_ = 0x0002, SWP_NOACTIVATE_ = 0x0010;

        /// <summary>Le ContextMenu vit dans un popup sÃ©parÃ© : quand l'Ã®lot est Ã©pinglÃ©
        /// (fenÃªtre Topmost), le menu passait DERRIÃˆRE. On force le popup topmost Ã 
        /// l'ouverture.</summary>
        public static void EnsureMenuTopmost(ContextMenu menu)
        {
            try
            {
                menu.Opened += (_, _) =>
                {
                    try
                    {
                        var src = System.Windows.PresentationSource.FromVisual(menu)
                            as System.Windows.Interop.HwndSource;
                        if (src != null)
                            SetWindowPos(src.Handle, HWND_TOPMOST, 0, 0, 0, 0,
                                SWP_NOMOVE_ | SWP_NOSIZE_ | SWP_NOACTIVATE_);
                    }
                    catch { }
                };
            }
            catch { }
        }

        [System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
        private struct POINT { public int X; public int Y; }

        /// <summary>True si une fenÃªtre d'un AUTRE processus recouvre le point
        /// (pixels Ã©cran). Nos propres fenÃªtres/popups = dedans.</summary>
        private bool IsOccludedByForeignWindow(int x, int y)
        {
            try
            {
                var h = WindowFromPoint(new POINT { X = x, Y = y });
                if (h == IntPtr.Zero) return true;
                uint pid = 0;
                GetWindowThreadProcessId(h, out pid);
                if (pid == 0) return true;
                try
                {
                    using var me = System.Diagnostics.Process.GetCurrentProcess();
                    if (pid == (uint)me.Id) return false;
                }
                catch { return true; }
                // Foreign window at the point: occluding only if it sits ABOVE
                // us in z-order. WindowFromPoint also returns windows BELOW us
                // (e.g. the taskbar under the pinned bar) wherever our pixels
                // are transparent - the pill's rounded ends. Those cannot
                // occlude us; treating them as blockers made corner hovers
                // silently never open.
                try
                {
                    if (PresentationSource.FromVisual(this) is System.Windows.Interop.HwndSource src && src.Handle != IntPtr.Zero && h != src.Handle)
                    {
                        IntPtr cur = src.Handle;
                        for (int i = 0; i < 300; i++)
                        {
                            cur = GetWindowNative(cur, 2); // GW_HWNDNEXT
                            if (cur == IntPtr.Zero) break;
                            if (cur == h) return false; // h is below us
                        }
                    }
                }
                catch { }
                return true;
            }
            catch { return true; }
        }

        // Coupe-circuit anti-boucle : rafale de bascules RAPPROCHÃ‰ES (< 500 ms
        // d'intervalle) = events fantÃ´mes qui s'auto-entretiennent -> pause 3 s.
        // L'usage humain normal (rythme lent) ne dÃ©clenche jamais.
        private int _hoverStreak;
        private DateTime _hoverLastFlip = DateTime.MinValue;
        private DateTime _hoverCalmUntil = DateTime.MinValue;

        /// <summary>Trace DIAG du survol : %LocalAppData%/Palisades/island_hover.log.
        /// Chaque dÃ©cision loggÃ©e avec ses gardes (pourquoi Ã§a ouvre / pas).</summary>
        // Hover trace file handling lives in IslandDiag (gated, no per-call IO).

        private static void HLog(string msg)
        {
            try { IslandDiag.Log(msg); } catch { }
        }

        private bool HoverFlapGuard()
        {
            try
            {
                var now = DateTime.UtcNow;
                if (now < _hoverCalmUntil) return false;
                bool rapid = (now - _hoverLastFlip).TotalMilliseconds < 500;
                _hoverLastFlip = now;
                _hoverStreak = rapid ? _hoverStreak + 1 : 1;
                if (_hoverStreak >= 8)
                {
                    _hoverStreak = 0;
                    _hoverCalmUntil = now.AddSeconds(3);
                    HLog("FLAP-GUARD automation paused 3s");
                    try { App.Log("[Island] hover flap guard: automation paused 3s"); } catch { }
                    return false;
                }
                return true;
            }
            catch { return true; }
        }

        private bool _pillMenuOpen;

        // NOTE : plus de logique hover dans Enter/Leave (events de bordure
        // faussÃ©s par les bornes qui bougent). Tout passe par HoverPollTick.

        protected override void OnPreviewKeyUp(KeyEventArgs e)
        {
            base.OnPreviewKeyUp(e);
            // ALT relÃ¢chÃ© en survol : relance l'ouverture auto
            if (e.Key is Key.LeftAlt or Key.RightAlt or Key.System
                && DynamicIslandService.Instance.ExpandOnHover && _hoverInside
                && IslandVm.State != IslandState.Expanded && !_dragging && !_hoverOpened)
            {
                _hoverOpenTimer.Stop();
                _hoverOpenTimer.Start();
            }
        }

        /// <summary>Grip du panneau : glisser vertical = hauteur du widget (savÃ©e).
        /// Expand-up : le grip est le bord HAUT -> tirer vers le haut agrandit
        /// (VerticalChange nÃ©gatif), donc on inverse le signe.</summary>
        private void ResizeGrip_Drag(object sender, DragDeltaEventArgs e)
        {
            var type = IslandVm.CurrentWidget?.GadgetType;
            if (string.IsNullOrEmpty(type)) return;
            double delta = EffectiveExpandUp ? -e.VerticalChange : e.VerticalChange;
            DynamicIslandService.Instance.SetWidgetHeight(type, IslandVm.CurrentWidgetHeight + delta);
        }

        /// <summary>Clic droit pilule : accÃ¨s direct pin + sens + survol.
        /// Clic droit sur un widget dÃ©pliÃ© : rÃ©glages du widget (comme le desktop).</summary>
        protected override void OnPreviewMouseRightButtonUp(MouseButtonEventArgs e)
        {
            base.OnPreviewMouseRightButtonUp(e);
            try
            {
                var svc = DynamicIslandService.Instance;
                var tr = TranslationService.Instance;
                var menu = new ContextMenu();

                var widget = IslandVm.CurrentWidget;
                if (widget != null
                    && IsInsideExpandedPanel(e.OriginalSource as DependencyObject)
                    && !string.IsNullOrEmpty(widget.GadgetType))
                {
                    // --- Menu rÃ©glages widget (partagÃ© desktop / Ã®lot) ---
                    string type = widget.GadgetType;
                    WidgetSettingsMenu.Build(menu, type, GadgetTypeDefaults.Instance.Get(type),
                        widget.ExpandedView,
                        json => GadgetTypeDefaults.Instance.Remember(type, json));
                    menu.Items.Add(new Separator());
                    var remove = new MenuItem { Header = tr["Db_Island_RemoveWidget"] ?? "Remove from island" };
                    remove.Click += (_, _) =>
                    {
                        try { DynamicIslandService.Instance.SetPinned(type, false); } catch { }
                    };
                    menu.Items.Add(remove);
                    var editW = new MenuItem { Header = tr["Widget_Ctx_EditProperties"] ?? "Edit Properties..." };
                    editW.Click += (_, _) => OpenIslandWidgetDashboard(type);
                    menu.Items.Add(editW);
                    ClosePillMenuOnOutside(menu);
                    EnsureMenuTopmost(menu);
                    HLog($"MENU-OPEN widget {type}");
                    menu.IsOpen = true;
                    e.Handled = true;
                    return;
                }

                var edit = new MenuItem { Header = tr["Widget_Ctx_EditProperties"] ?? "Edit Properties..." };
                edit.Click += (_, _) => OpenIslandDashboard();
                menu.Items.Add(edit);
                menu.Items.Add(new Separator());
                AddPillCheck(menu, tr["Db_Island_PinTaskbar"] ?? "Pin to taskbar", svc.PinToTaskbar,
                    v => svc.PinToTaskbar = v);
                AddPillCheck(menu, tr["Db_Island_ExpandUp"] ?? "Expand upwards", svc.ExpandUp,
                    v => svc.ExpandUp = v);
                AddPillCheck(menu, tr["Db_Island_ExpandOnHover"] ?? "Expand on hover", svc.ExpandOnHover,
                    v => svc.ExpandOnHover = v);
                ClosePillMenuOnOutside(menu);
                EnsureMenuTopmost(menu);
                HLog("MENU-OPEN pastille");
                menu.IsOpen = true;
                e.Handled = true;
            }
            catch { }
        }

        private int _openMenuDepth;
        /// <summary>True tant qu'un menu de l'Ã®lot est ouvert. La barre Ã©pinglÃ©e s'en
        /// sert pour suspendre sa rÃ©affirmation Topmost (sinon elle repasse au-dessus).</summary>
        public bool IsMenuOpen => _openMenuDepth > 0;

        /// <summary>Menu ouvert = hover ignorÃ©, rÃ©Ã©valuÃ© Ã  la fermeture.</summary>
        private void ClosePillMenuOnOutside(ContextMenu menu)
        {
            _pillMenuOpen = true;
            _openMenuDepth++;
            menu.Closed += (_, _) =>
            {
                _openMenuDepth = Math.Max(0, _openMenuDepth - 1);
                _pillMenuOpen = false;
                try
                {
                    if (!_hoverOpened || !DynamicIslandService.Instance.ExpandOnHover) return;
                    if (IslandVm.State == IslandState.Expanded && !_hoverInside)
                        _hoverCloseTimer.Start();
                }
                catch { }
            };
        }

        /// <summary>Ouvre le dashboard Palisades sur la page Dynamic Island.</summary>
        private static void OpenIslandDashboard()
        {
            try
            {
                if (Application.Current is Palisades.App app)
                {
                    var win = app.GetDashboardWindow();
                    if (win != null)
                    {
                        win.ShowIslandProperties();
                        if (win.WindowState == WindowState.Minimized)
                            win.WindowState = WindowState.Normal;
                        win.Activate();
                    }
                }
            }
            catch { }
        }

        /// <summary>Ouvre le dashboard et sÃ©lectionne le widget Ã®lot pour personnalisation.</summary>
        private static void OpenIslandWidgetDashboard(string gadgetType)
        {
            try
            {
                if (Application.Current is Palisades.App app)
                {
                    var win = app.GetDashboardWindow();
                    if (win != null)
                    {
                        win.ShowIslandWidgetProperties(gadgetType);
                        if (win.WindowState == WindowState.Minimized)
                            win.WindowState = WindowState.Normal;
                        win.Activate();
                    }
                }
            }
            catch { }
        }

        private static void AddPillCheck(ContextMenu menu, string header, bool isChecked, Action<bool> set)
        {
            var item = new MenuItem { Header = header, IsCheckable = true, IsChecked = isChecked };
            item.Click += (_, _) => { try { HLog($"MENU-CLICK [{header}] {isChecked}->{!isChecked}"); set(!isChecked); } catch { } };
            menu.Items.Add(item);
        }

        private bool EffectiveExpandUp => ForceExpandUp || DynamicIslandService.Instance.ExpandUp;

        /// <summary>L'Ã®lot s'ouvre vers le haut ou vers le bas (rÃ©ordonne le panneau
        /// + contenu miroir : sÃ©lecteur collÃ© Ã  la pastille, grip au bord externe).
        /// Seuls scroller/grip bougent (lÃ©gers) : WidgetHost et ses vues lourdes
        /// (radio en cours !) ne sont jamais dÃ©tachÃ©s.</summary>
        public void ApplyExpandDirection()
        {
            try
            {
                bool up = EffectiveExpandUp;
                int want = up ? 0 : 1;
                int have = MainStack.Children.IndexOf(ExpandedPanel);
                if (have != want && have >= 0)
                {
                    MainStack.Children.Remove(ExpandedPanel);
                    MainStack.Children.Insert(Math.Min(want, MainStack.Children.Count), ExpandedPanel);
                    HLog($"DIRECTION panel {(up ? "haut" : "bas")}");
                }
                // Ordre voulu : bas=[scroller,header,media,host,grip],
                // haut=[grip,header,media,host,scroller]
                bool scrollerFirst = ExpandedStack.Children.IndexOf(WidgetScroller) == 0;
                if (up == scrollerFirst)
                {
                    HLog($"DIRECTION contenu miroir {(up ? "haut" : "bas")}");
                    ExpandedStack.Children.Remove(WidgetScroller);
                    ExpandedStack.Children.Remove(ResizeGrip);
                    if (up)
                    {
                        ExpandedStack.Children.Insert(0, ResizeGrip);
                        ExpandedStack.Children.Add(WidgetScroller);
                    }
                    else
                    {
                        ExpandedStack.Children.Insert(0, WidgetScroller);
                        ExpandedStack.Children.Add(ResizeGrip);
                    }
                }
            }
            catch { }
        }

        private int _expandGen;

        private void ApplyTimingSettings()
        {
            try
            {
                var svc = DynamicIslandService.Instance;
                _hoverOpenTimer.Interval = TimeSpan.FromMilliseconds(Math.Max(0, svc.HoverOpenDelayMs));
                _hoverCloseTimer.Interval = TimeSpan.FromMilliseconds(Math.Max(100, svc.HoverCloseDelayMs));
            }
            catch { }
        }

        /// <summary>Un visuel = un seul parent : quand l'Ã®lot est Ã©pinglÃ©, l'hÃ´te
        /// overlay dÃ©tache ses vues et la barre les adopte (aucun conflit).</summary>
        private void SyncWidgetHost()
        {
            try
            {
                var svc = DynamicIslandService.Instance;
                bool detached = !IsBarHost && svc.Enabled && svc.PinToTaskbar;
                WidgetHost.ItemsSource = (!svc.Enabled || detached)
                    ? null
                    : IslandVm.Widgets;
                HLog($"HOST bar={IsBarHost} detached={detached} views={IslandVm.Widgets.Count}");
            }
            catch { }
        }

        /// <summary>Warmup : crÃ©e les vues + un vrai passage layout une fois, pour que
        /// la 1re ouverture n'ait rien de lourd Ã  faire sur le thread UI.</summary>
        private int _warmupTries;
        private bool _warmedUp;

        private void WarmupLayout()
        {
            try
            {
                foreach (var w in IslandVm.Widgets)
                {
                    try
                    {
                        var v = w.ExpandedView;
                        v.Measure(new Size(IslandVm.CompactMaxWidth, IslandVm.CurrentWidgetHeight));
                    }
                    catch { }
                }
                if (!IslandVm.IsExpanded && ExpandedPanel.Visibility != Visibility.Visible)
                {
                    ExpandedPanel.Visibility = Visibility.Visible;
                    ExpandedPanel.UpdateLayout();
                    ExpandedPanel.Visibility = Visibility.Collapsed;
                }
                HLog($"WARMUP views={IslandVm.Widgets.Count} panelH={ExpandedPanel.ActualHeight:0}");
                // Contenu pas prÃªt (0px) : rÃ©essaie en fond, 3 fois max
                if (!IslandVm.IsExpanded && ExpandedPanel.ActualHeight <= 1 && _warmupTries < 3)
                {
                    _warmupTries++;
                    Dispatcher.BeginInvoke(new Action(WarmupLayout), DispatcherPriority.Background);
                }
            }
            catch { }
        }

        /// <summary>Pastille fixe en expand-up : le shift suit la hauteur rÃ©elle
        /// du panneau (switch widget, resize grip) une fois l'anim terminÃ©e.</summary>
        private void OnExpandedSizeChanged(object sender, SizeChangedEventArgs e)
        {
            // Suivi continu SANS exception anim : le contenu arrive en async
            // (pochettes, textes) et change la hauteur aprÃ¨s l'ouverture.
            // Si le shift ne suit pas, la pastille saute en vers-le-haut.
            // SizeChanged part pendant le layout, avant le rendu = aucun saut visible.
            try
            {
                if (IsBarHost) return;
                if (!EffectiveExpandUp) return;
                // Suit aussi pendant l'anim de fermeture (State dÃ©jÃ  Compact) :
                // le contenu async tasse encore la hauteur, shift pÃ©rimÃ© = saut.
                if (!IslandVm.IsExpanded && !_animating) return;
                SnapUpShift();
            }
            catch { }
        }

        /// <summary>Recale le shift sur la hauteur rÃ©elle du panneau (pastille fixe).
        /// InstantanÃ© : appelÃ© au mÃªme tick que le changement layout.</summary>
        private void SnapUpShift()
        {
            try
            {
                if (IsBarHost || !EffectiveExpandUp) return;
                if (!IslandVm.IsExpanded && !_animating) return;
                // Hauteur + marges du panneau : tout ce qui pousse la pastille
                double want = -(Math.Max(0, ExpandedPanel.ActualHeight)
                    + ExpandedPanel.Margin.Top + ExpandedPanel.Margin.Bottom);
                if (Math.Abs(RootShift.Y - want) > 0.5)
                {
                    RootShift.BeginAnimation(TranslateTransform.YProperty, null);
                    RootShift.Y = want;
                    HLog($"SHIFT y={want:0} (panelH={ExpandedPanel.ActualHeight:0})");
                    RefreshIslandHitRect();
                }
            }
            catch { }
        }

        private void RefreshIslandHitRect()
        {
            try
            {
                if (Window.GetWindow(this) is Views.DesktopOverlayWindow o)
                    o.CacheIslandRect();
            }
            catch { }
        }

        /// <summary>Bornes visuelles rÃ©elles du panneau dÃ©pliÃ© (inclut le shift
        /// GPU expand-up via RenderTransform) dans le repÃ¨re de la fenÃªtre hÃ´te.
        /// Le hook souris overlay s'en sert : sans Ã§a, les clics dans la zone
        /// dÃ©pliÃ©e hors rect layout sont avalÃ©s comme clics bureau.</summary>
        public Rect GetVisualHitRect()
        {
            try
            {
                var win = Window.GetWindow(this);
                if (win == null || ExpandedPanel.Visibility != Visibility.Visible) return Rect.Empty;
                var tl = ExpandedPanel.TranslatePoint(new Point(0, 0), win);
                return new Rect(tl.X, tl.Y,
                    Math.Max(0, ExpandedPanel.ActualWidth),
                    Math.Max(0, ExpandedPanel.ActualHeight));
            }
            catch { return Rect.Empty; }
        }

        /// <summary>Ouverture faÃ§on iOS : dÃ©pliage vers hauteur rÃ©elle + slide + fade.
        /// Fermeture : repli + fade puis collapse (toutes durÃ©es rÃ©glables).</summary>
        private void AnimateExpand()
        {
            // HÃ´te masquÃ© (Ã®lot Ã©pinglÃ© : c'est la barre qui anime) : inerte,
            // sinon double automation sur le VM partagÃ© + double logs.
            if (Visibility != Visibility.Visible)
            {
                HLog($"ANIM skip (hÃ´te masquÃ©) state={IslandVm.State}");
                return;
            }
            ClearFixedWidth();
            int gen = ++_expandGen;
            HLog($"ANIM state={IslandVm.State} gen={gen}");
            if (IslandVm.IsExpanded) PlayOpenAnim(gen);
            else PlayCloseAnim(gen);
        }

        private int _lastWidgetIndex = -1;

        /// <summary>Transition entre widgets : fade + slide latÃ©ral (sens du scroll)
        /// sur le host de la vue widget. Pas de layout animÃ© : opacitÃ© + transform.</summary>
        private void AnimateWidgetSwitch()
        {
            try
            {
                int idx = IslandVm.SelectedIndex;
                int dir = idx >= _lastWidgetIndex ? 1 : -1;
                _lastWidgetIndex = idx;
                if (Visibility != Visibility.Visible) return; // hÃ´te masquÃ© (barre)
                if (IslandVm.State != IslandState.Expanded) return;

                if (WidgetHost.RenderTransform is not TranslateTransform tt)
                {
                    tt = new TranslateTransform();
                    WidgetHost.RenderTransform = tt;
                }
                int ms = Math.Clamp(DynamicIslandService.Instance.ExpandDurationMs / 2, 120, 260);
                WidgetHost.BeginAnimation(OpacityProperty, null);
                WidgetHost.Opacity = 0;
                var fade = new DoubleAnimation(0, 1, TimeSpan.FromMilliseconds(ms)) { EasingFunction = EaseOut };
                WidgetHost.BeginAnimation(OpacityProperty, fade);
                tt.BeginAnimation(TranslateTransform.XProperty, null);
                tt.X = dir * 24;
                var slide = new DoubleAnimation(dir * 24, 0, TimeSpan.FromMilliseconds(ms)) { EasingFunction = EaseOut };
                tt.BeginAnimation(TranslateTransform.XProperty, slide);

                // Hauteur fluide dans les DEUX sens : on anime la hauteur rÃ©elle du
                // host (MaxHeight n'est qu'un plafond -> en grand->petit le contenu
                // rÃ©trÃ©cissait instantanÃ©ment). Cible = hauteur naturelle du nouveau
                // widget, plafonnÃ©e par son rÃ©glage.
                double fromH = WidgetHost.ActualHeight;
                double toH = IslandVm.CurrentWidgetHeight;
                try
                {
                    var v = IslandVm.CurrentWidget?.ExpandedView;
                    if (v != null)
                    {
                        double w = WidgetHost.ActualWidth > 1 ? WidgetHost.ActualWidth : 300;
                        v.Measure(new Size(w, double.PositiveInfinity));
                        if (v.DesiredSize.Height > 1)
                            toH = Math.Min(v.DesiredSize.Height, IslandVm.CurrentWidgetHeight);
                    }
                }
                catch { }
                // La barre Ã©pinglÃ©e est une fenÃªtre SizeToContent : animer la hauteur
                // = resize de fenÃªtre par frame => la barre bouge. LÃ  on snappe.
                // Barre = fenêtre SizeToContent : on ne l'anime pas (sinon resize
                // fenêtre par frame = la barre bouge). Îlot non épinglé : fluide.
                if (!IsBarHost && fromH > 1 && Math.Abs(fromH - toH) > 1)
                {
                    WidgetHost.ClipToBounds = true;
                    var hAnim = new DoubleAnimation(fromH, toH, TimeSpan.FromMilliseconds(ms))
                    {
                        EasingFunction = EaseOut
                    };
                    hAnim.Completed += (_, _) =>
                    {
                        try { WidgetHost.BeginAnimation(FrameworkElement.HeightProperty, null); } catch { }
                    };
                    WidgetHost.BeginAnimation(FrameworkElement.HeightProperty, hAnim);
                }
            }
            catch { }
        }

        /// <summary>Resync aprÃ¨s (dÃ©)pin : l'hÃ´te masquÃ© n'anime pas, son panneau
        /// peut Ãªtre dÃ©synchro du VM partagÃ©. No-op si dÃ©jÃ  synchro (ne tue
        /// jamais une anim en cours).</summary>
        public void SyncPanelToVm()
        {
            try
            {
                // Filet de sécurité après (dé)pin : un contrôle reparenté peut garder
                // une anim "en cours" orpheline -> l'îlot ne se fermait plus.
                _animating = false;
                try { IslandVm.IsClosing = false; } catch { }
                bool wantExpanded = IslandVm.IsExpanded;
                bool haveExpanded = ExpandedPanel.Visibility == Visibility.Visible;
                if (wantExpanded == haveExpanded) return;
                Dispatcher.Invoke(() =>
                {
                    ResetPanelTransforms();
                    ExpandedPanel.BeginAnimation(FrameworkElement.MaxHeightProperty, null);
                    ExpandedPanel.ClearValue(FrameworkElement.MaxHeightProperty);
                    ExpandedPanel.Visibility = wantExpanded ? Visibility.Visible : Visibility.Collapsed;
                    if (wantExpanded && Visibility == Visibility.Visible)
                    {
                        ExpandedPanel.UpdateLayout();
                        SnapUpShift();
                    }
                    RefreshIslandHitRect();
                });
                HLog($"RESYNC panel -> {(wantExpanded ? "Visible" : "Collapsed")}");
            }
            catch { }
        }

        private void PlayOpenAnim(int gen)
        {
            try
            {
                long t0 = System.Diagnostics.Stopwatch.GetTimestamp();
                var svc = DynamicIslandService.Instance;
                bool up = EffectiveExpandUp;
                _animating = true;
                try { IslandVm.IsClosing = false; } catch { }
                _hoverOpenTimer.Stop();
                ExpandedPanel.RenderTransformOrigin = new Point(0.5, up ? 1 : 0);
                // Visible AVANT l'anim : le contenu (dÃ©jÃ  prÃ©-chargÃ©) est lÃ  dÃ¨s la 1re frame,
                // sans anim propre â€” seul le conteneur bouge
                ExpandedPanel.Visibility = Visibility.Visible;
                ResetPanelTransforms();
                // Largeur gelÃ©e sur la pastille repliÃ©e : le contenu large Ã©cartait
                // l'Ã®lot Ã  chaque ouverture (344<->503) et le placement oscillait.
                // (Un binding MaxWidth<-CompactRow.ActualWidth ne marche pas : dans
                // un StackPanel la rangÃ©e s'Ã©tire dÃ©jÃ  Ã  la largeur finale.)
                // Moins les chrome (marges panneau + padding racine) sinon la
                // racine dÃ©passe quand mÃªme de 16px.
                double chrome = ExpandedPanel.Margin.Left + ExpandedPanel.Margin.Right
                    + IslandRoot.Padding.Left + IslandRoot.Padding.Right
                    + IslandRoot.BorderThickness.Left + IslandRoot.BorderThickness.Right;
                ExpandedPanel.MaxWidth = Math.Max(180, IslandRoot.ActualWidth - chrome);
                double prepMs = (System.Diagnostics.Stopwatch.GetTimestamp() - t0) * 1000.0 / System.Diagnostics.Stopwatch.Frequency;
                HLog($"OPEN-START up={up} bar={IsBarHost} expandMs={svc.ExpandDurationMs} fadeMs={svc.ExpandFadeMs} capW={ExpandedPanel.MaxWidth:0} prepMs={prepMs:0}");
                // Ombre constante pendant les anims : le on/off crÃ©ait un pop
                // visible (mesurÃ© Ã  op=0.10 en pleine fermeture = 2e temps).

                // 100 % GPU (transform + opacitÃ©), zÃ©ro layout par frame, partout :
                // le layout animÃ© par frame faisait scintiller la barre (resize
                // fenÃªtre + repasse layout Ã  chaque frame). La fenÃªtre transparente
                // ne montre rien au resize, seul le contenu fade/slide.
                // Expand-up : shift INSTANTANÃ‰ (jamais animÃ©) sinon la pastille
                // descend d'abord puis remonte = elle "bouge".
                if (up && !IsBarHost)
                {
                    long tLayout = System.Diagnostics.Stopwatch.GetTimestamp();
                    ExpandedPanel.UpdateLayout();
                    HLog($"OPEN-LAYOUT ms={(System.Diagnostics.Stopwatch.GetTimestamp() - tLayout) * 1000.0 / System.Diagnostics.Stopwatch.Frequency:0}");
                    if (ExpandedPanel.ActualHeight <= 1)
                    {
                        // Contenu pas encore mesurÃ© : repli de sÃ©cu, le suivi
                        // SizeChanged recalera dÃ¨s la mesure rÃ©elle
                        RootShift.BeginAnimation(TranslateTransform.YProperty, null);
                        RootShift.Y = -320;
                    }
                    SnapUpShift();
                    RefreshIslandHitRect();
                }
                var grow = new DoubleAnimation(0.97, 1, TimeSpan.FromMilliseconds(svc.ExpandDurationMs))
                {
                    EasingFunction = EaseOut
                };
                    grow.Completed += (_, _) =>
                    {
                        HLog($"OPEN-DONE gen={gen} cur={_expandGen}");
                        if (gen == _expandGen)
                        {
                            _animating = false;
                            // La hauteur a pu changer pendant l'anim (contenu async) :
                            // recale une fois, la pastille ne bouge pas
                            SnapUpShift();
                            // Leave ratÃ© pendant l'ouverture (guard _animating) :
                            // la souris est dÃ©jÃ  partie -> referme
                            if (_hoverOpened && !_hoverInside && IslandVm.State == IslandState.Expanded)
                                _hoverCloseTimer.Start();
                        }
                        RefreshIslandHitRect();
                        LogSnapshot("open");
                    };
                ExpandScale.BeginAnimation(ScaleTransform.ScaleYProperty, grow);

                var slide = new DoubleAnimation(up ? 14 : -14, 0, TimeSpan.FromMilliseconds(svc.ExpandDurationMs))
                {
                    EasingFunction = EaseOut
                };
                ExpandSlide.BeginAnimation(TranslateTransform.YProperty, slide);

                var fade = new DoubleAnimation(0, 1, TimeSpan.FromMilliseconds(svc.ExpandFadeMs)) { EasingFunction = EaseOut };
                ExpandedPanel.BeginAnimation(OpacityProperty, fade);
                // Diagnostic: OPEN-START -> first rendered frame (layout, bar-window
                // resize and DWM composition all hide in this gap).
                System.Windows.Media.CompositionTarget.Rendering += OpenFirstFrame;
                void OpenFirstFrame(object? s, EventArgs e)
                {
                    System.Windows.Media.CompositionTarget.Rendering -= OpenFirstFrame;
                    double ffMs = (System.Diagnostics.Stopwatch.GetTimestamp() - t0) * 1000.0 / System.Diagnostics.Stopwatch.Frequency;
                    HLog($"OPEN-FIRSTFRAME gen={gen} ms={ffMs:0}");
                }
            }
            catch (Exception ex)
            {
                try
                {
                    _animating = false;
                    ExpandedPanel.Visibility = Visibility.Visible;
                    System.Diagnostics.Debug.WriteLine("[Island] PlayOpenAnim: " + ex.Message);
                }
                catch { }
            }
        }

        private void ResetPanelTransforms()
        {
            try
            {
                ExpandScale.BeginAnimation(ScaleTransform.ScaleYProperty, null);
                ExpandScale.ScaleY = 1;
                ExpandedPanel.BeginAnimation(OpacityProperty, null);
                ExpandedPanel.Opacity = 1;
                ExpandSlide.BeginAnimation(TranslateTransform.YProperty, null);
                ExpandSlide.Y = 0;
                RootShift.BeginAnimation(TranslateTransform.YProperty, null);
                RootShift.Y = 0;
                IslandRoot.Clip = null;
            }
            catch { }
        }

        private void PlayCloseAnim(int gen)
        {
            try
            {
                var svc = DynamicIslandService.Instance;
                if (ExpandedPanel.Visibility != Visibility.Visible)
                    return;
                _animating = true;
                // Fige la hauteur du panneau pendant le repli (rÃ©sumÃ© NP + mÃ©dia
                // restent visibles) : le clip cible la pastille, pas une zone vide.
                try { IslandVm.IsClosing = true; } catch { }
                _hoverCloseTimer.Stop();

                // C'est la RACINE noire (IslandRoot) qui se replie, pas le panneau
                // intÃ©rieur : sinon le fond noir restait grand puis se snapait au
                // collapse. Le clip ne dÃ©clenche aucun layout = 100 % fluide, et
                // le contenu reste figÃ© (ni slide ni scale vers la pastille).
                // Shift gardÃ© tel quel pendant le repli (pastille fixe), reset pile
                // au collapse dans FinishClose (mÃªme tick = aucun saut).
                bool up = EffectiveExpandUp;
                double fullW = Math.Max(1, IslandRoot.ActualWidth);
                double fullH = Math.Max(1, IslandRoot.ActualHeight);
                HLog($"CLOSE-START up={up} bar={IsBarHost} root={fullW:0}x{fullH:0} panelH={ExpandedPanel.ActualHeight:0}");
                double panelSpace = Math.Max(0, ExpandedPanel.ActualHeight
                    + ExpandedPanel.Margin.Top + ExpandedPanel.Margin.Bottom);
                double pillH = Math.Max(1, fullH - panelSpace);
                int foldMs = Math.Max(svc.ExpandDurationMs, svc.ExpandFadeMs);
                var from = new Rect(0, 0, fullW, fullH);
                var to = up ? new Rect(0, fullH - pillH, fullW, pillH) : new Rect(0, 0, fullW, pillH);
                var clip = new RectangleGeometry(from);
                // Garde l'arrondi utilisateur pendant le repli (sinon coins carrÃ©s)
                try
                {
                    double r = DynamicIslandService.Instance.CornerRadius;
                    clip.RadiusX = r;
                    clip.RadiusY = r;
                }
                catch { }
                IslandRoot.Clip = clip;
                var fold = new RectAnimation(from, to, TimeSpan.FromMilliseconds(foldMs))
                {
                    EasingFunction = EaseOut
                };
                fold.Completed += (_, _) => FinishClose(gen);
                clip.BeginAnimation(RectangleGeometry.RectProperty, fold);

                var fade = new DoubleAnimation(1, 0, TimeSpan.FromMilliseconds(svc.ExpandFadeMs));
                ExpandedPanel.BeginAnimation(OpacityProperty, fade);
            }
            catch (Exception ex)
            {
                try
                {
                    _animating = false;
                    ExpandedPanel.Visibility = Visibility.Collapsed;
                    System.Diagnostics.Debug.WriteLine("[Island] PlayCloseAnim: " + ex.Message);
                }
                catch { }
            }
        }

        /// <summary>Effondrement synchrone (drop barre) : tue les anims, retire le
        /// panneau du layout DANS LE MÃŠME tick. Un fondu seul ne suffit pas :
        /// le contenu reste mesurÃ© et le dÃ©gel SizeToContent remesure grand
        /// (= ballon). Ã‰tat final identique Ã  FinishClose.</summary>
        public void CollapseInstant()
        {
            try
            {
                HLog("COLLAPSE-INSTANT (drop)");
                _animating = false;
                try { IslandVm.IsClosing = false; } catch { }
                ResetPanelTransforms();
                ExpandedPanel.BeginAnimation(FrameworkElement.MaxHeightProperty, null);
                ExpandedPanel.ClearValue(FrameworkElement.MaxHeightProperty);
                ExpandedPanel.ClearValue(FrameworkElement.MaxWidthProperty);
                ExpandedPanel.Visibility = Visibility.Collapsed;
                RefreshIslandHitRect();
                try { CollapseCompleted?.Invoke(); } catch { }
            }
            catch { }
        }

        /// <summary>Fired quand l'îlot est réellement replié (pour que la barre
        /// épinglée restaure sa fenêtre en SizeToContent après l'anim).</summary>
        public event Action? CollapseCompleted;

        private void FinishClose(int gen)
        {
            RefreshIslandHitRect();
            HLog($"FINISH-CLOSE gen={gen} cur={_expandGen} over={_hoverInside} hoverOpened={_hoverOpened}");
            if (gen != _expandGen) return;
            // Enter ratÃ© pendant la fermeture : la souris est (re)venue alors
            // que c'Ã©tait pilotÃ© par survol -> rouvre au lieu de collapse.
            // Clic manuel : _hoverOpened est false -> reste fermÃ©.
            var svc = DynamicIslandService.Instance;
            if (_hoverOpened && _hoverInside && IslandVm.State == IslandState.Compact
                && svc.ExpandOnHover && !IsAltHeld() && !_dragging && !_dragArmed)
            {
                _animating = false;
                IslandVm.State = IslandState.Expanded;
                return;
            }
                    try
                    {
                        try { IslandVm.IsClosing = false; } catch { }
                        ResetPanelTransforms();
                        ExpandedPanel.BeginAnimation(FrameworkElement.MaxHeightProperty, null);
                        ExpandedPanel.ClearValue(FrameworkElement.MaxHeightProperty);
                        ExpandedPanel.ClearValue(FrameworkElement.MaxWidthProperty);
                        // Collapsed = taille 0 (vues toujours chargÃ©es, pas de lag suivant)
                        ExpandedPanel.Visibility = Visibility.Collapsed;
                        LogSnapshot("close");
                    }
                    catch { }
                    finally { _animating = false; }
            try { CollapseCompleted?.Invoke(); } catch { }
        }

        private void ClearFixedWidth()
        {
            IslandRoot.BeginAnimation(WidthProperty, null);
            double w = IslandVm.CompactMinWidth;
            if (w > 0)
            {
                // Longueur = largeur FIXE : le contenu (noms longs) ne fait plus
                // grandir l'Ã®lot.
                IslandRoot.Width = w;
                IslandRoot.MaxWidth = w;
            }
            else
            {
                IslandRoot.Width = double.NaN;
                IslandRoot.MaxWidth = IslandVm.CompactMaxWidth;
            }
        }

        /// <summary>Molette verticale -> scroll horizontal (sans Shift).</summary>
        private void WidgetScroller_Wheel(object sender, MouseWheelEventArgs e)
        {
            var sv = (ScrollViewer)sender;
            e.Handled = true;

            // Pagine entre widgets au scroll franc : la carte sélectionnée est
            // ramenée en vue (sinon wrap dernier->premier laisse le viewport au
            // bout et le premier bouton n'est visible qu'à moitié).
            if (Math.Abs(e.Delta) >= 100)
            {
                if (e.Delta < 0) IslandVm.NextWidgetCommand.Execute(null);
                else IslandVm.PrevWidgetCommand.Execute(null);
                ScrollSelectedIntoView();
            }
            else
            {
                double next = sv.HorizontalOffset - Math.Sign(e.Delta) * 48;
                sv.ScrollToHorizontalOffset(Math.Max(0, next));
            }
        }

        /// <summary>Ramène la carte du widget sélectionné entièrement en vue,
        /// centrée si possible. Couvre le wrap (dernier -> premier) où le
        /// viewport resterait sinon calé au bout du scroller.</summary>
        private void ScrollSelectedIntoView()
        {
            try
            {
                Dispatcher.BeginInvoke(() =>
                {
                    try
                    {
                        var container = WidgetItems.ItemContainerGenerator
                            .ContainerFromIndex(IslandVm.SelectedIndex) as FrameworkElement;
                        if (container == null)
                        {
                            // Conteneur pas encore généré (rebuild) : borne franche.
                            if (IslandVm.SelectedIndex <= 0)
                                WidgetScroller.ScrollToLeftEnd();
                            else if (IslandVm.SelectedIndex >= IslandVm.Widgets.Count - 1)
                                WidgetScroller.ScrollToRightEnd();
                            return;
                        }
                        // Centre la carte dans le viewport (borné aux extrêmes).
                        var toItem = container.TransformToAncestor(WidgetScroller)
                            .Transform(new Point(0, 0));
                        double itemCenter = toItem.X + container.ActualWidth / 2;
                        double viewCenter = WidgetScroller.ViewportWidth / 2;
                        double target = WidgetScroller.HorizontalOffset + itemCenter - viewCenter;
                        double max = Math.Max(0, WidgetScroller.ExtentWidth - WidgetScroller.ViewportWidth);
                        WidgetScroller.ScrollToHorizontalOffset(Math.Clamp(target, 0, max));
                    }
                    catch { }
                }, DispatcherPriority.Loaded);
            }
            catch { }
        }

        private void WidgetCard_Click(object sender, MouseButtonEventArgs e)
        {
            if (sender is Border b && b.Tag is IslandWidget w)
            {
                HLog($"CARD-CLICK {w.GadgetType} clicks={e.ClickCount}");
                IslandVm.SelectWidgetCommand.Execute(w);
                HLog($"CARD-SELECTED idx={IslandVm.SelectedIndex}");
                if (e.ClickCount == 2)
                    IslandVm.ToggleExpandCommand.Execute(null);
            }
            else
            {
                HLog($"CARD-CLICK IGNORED src={ElDesc((sender as DependencyObject) ?? e.OriginalSource as DependencyObject)}");
            }
        }

        /// <summary>Bouton chevron (tout Ã  droite) : toggle manuel. Coupe le pilotage
        /// survol sinon FinishClose rouvre car la souris est encore dessus.</summary>
        private void ToggleButton_Click(object sender, RoutedEventArgs e)
        {
            _hoverOpened = false;
            _retryOpenUntil = DateTime.MinValue;
            _openPending = false;
            _hoverOpenTimer.Stop();
            _hoverCloseTimer.Stop();
            HLog("TOGGLE-BTN manual (hover drive off)");
        }

        private void CompactRow_Click(object sender, MouseButtonEventArgs e)
        {
            // Clic zone vide : expand/collapse. Les boutons et cartes gÃ¨rent dÃ©jÃ  leurs clics.
            if (e.OriginalSource is TextBlock or System.Windows.Shapes.Ellipse)
            {
                HLog($"PILL-CLICK src={ElDesc(e.OriginalSource as DependencyObject)}");
                // Toggle pilule = pilotage manuel : plus de refermeture survol
                _hoverOpened = false;
                IslandVm.ToggleExpandCommand.Execute(null);
                HLog($"PILL-TOGGLED state={IslandVm.State}");
            }
        }

        private void SeekSlider_Released(object sender, MouseButtonEventArgs e)
        {
            if (sender is Slider s)
            {
                HLog($"SEEK {s.Value:0}s");
                IslandVm.SeekCommand.Execute(s.Value);
            }
        }

        private void ResizeGrip_Done(object sender, DragCompletedEventArgs e)
        {
            try
            {
                HLog($"GRIP height={IslandVm.CurrentWidgetHeight:0} widget={IslandVm.CurrentWidget?.GadgetType}");
            }
            catch { }
        }

        // --- Free placement : glisser le fond, ou ALT + glisser depuis n'importe oÃ¹ ---

        protected override void OnPreviewMouseLeftButtonDown(MouseButtonEventArgs e)
        {
            base.OnPreviewMouseLeftButtonDown(e);
            HLog($"DOWN @{e.GetPosition(this)} src={ElDesc(e.OriginalSource as DependencyObject)} alt={IsAltHeld()} clicks={e.ClickCount}");
            if (!EnableFreeDrag) return;
            if ((Keyboard.Modifiers & ModifierKeys.Alt) != 0)
            {
                BeginDrag(e);
                e.Handled = true;
                return;
            }
            // Clic sur fond de la pastille uniquement : arme un drag, simple clic = expand.
            // Cartes widgets, slider, grip, boutons : jamais de drag (sinon clic mangÃ©).
            // Zone dÃ©pliÃ©e : jamais de drag (vues plugins custom = clics avalÃ©s sinon).
            if (e.OriginalSource is Border
                && !IsInteractiveElement(e.OriginalSource as DependencyObject)
                && !IsInsideExpandedPanel(e.OriginalSource as DependencyObject))
            {
                _dragArmed = true;
                _dragStartScreen = PointToScreen(e.GetPosition(this));
                CaptureActualPos();
            }
        }

        protected override void OnPreviewMouseMove(MouseEventArgs e)
        {
            base.OnPreviewMouseMove(e);
            if (!EnableFreeDrag) { _dragArmed = false; return; }
            if (_dragging)
            {
                MoveDragVisual(e);
                return;
            }
            if (_dragArmed)
            {
                var cur = PointToScreen(e.GetPosition(this));
                if ((cur - _dragStartScreen).Length > 4)
                {
                    _dragArmed = false;
                    _dragging = true;
                    SuppressHover = true;
                    // Déplacer ferme l'îlot : il agit comme fermé pendant le drag.
                    try { if (IslandVm.State == IslandState.Expanded) IslandVm.State = IslandState.Compact; } catch { }
                    try { CollapseInstant(); } catch { }
                    CaptureMouse();
                }
            }
        }

        protected override void OnPreviewMouseLeftButtonUp(MouseButtonEventArgs e)
        {
            base.OnPreviewMouseLeftButtonUp(e);
            _dragArmed = false;
            if (!_dragging)
            {
                HLog($"UP src={ElDesc(e.OriginalSource as DependencyObject)} (click-through)");
                return;
            }
            _dragging = false;
            ReleaseMouseCapture();
            SuppressHover = false;
            HLog($"DRAG-END persist=({Margin.Left:0},{Margin.Top:0})");
            // Persiste la position visuelle de la pastille (= layout top : le shift
            // expand-up s'annule avec l'offset panneau dans la pastille).
            var svc = DynamicIslandService.Instance;
            svc.SetCustomPosition(Math.Max(0, Margin.Left), Math.Max(0, Margin.Top));
            svc.Placement = "Custom";
            e.Handled = true;
        }

        protected override void OnLostMouseCapture(MouseEventArgs e)
        {
            base.OnLostMouseCapture(e);
            // Sécurité : si la capture est perdue (drag interrompu), on rend la main
            // au survol sinon l'îlot resterait figé (ne se ferme plus).
            _dragArmed = false;
            _dragging = false;
            SuppressHover = false;
        }

        private void BeginDrag(MouseButtonEventArgs e)
        {
            HLog($"DRAG-BEGIN alt={IsAltHeld()} @{e.GetPosition(this)} src={ElDesc(e.OriginalSource as DependencyObject)}");
            _dragArmed = false;
            _dragging = true;
            _dragStartScreen = PointToScreen(e.GetPosition(this));
            CaptureActualPos();
            CaptureMouse();
        }

        private void CaptureActualPos()
        {
            try
            {
                var win = Window.GetWindow(this);
                var p = win != null ? TranslatePoint(new Point(0, 0), win) : new Point(Margin.Left, Margin.Top);
                // TranslatePoint sur `this` NE voit PAS le RootShift (transform d'un
                // descendant) : p = layout top. Or la pastille visuelle = layout top
                // dans les 2 sens (up: offset panneau + shift s'annulent). Donc direct.
                _dragStartLeft = p.X;
                _dragStartTop = p.Y;
            }
            catch { _dragStartLeft = Margin.Left; _dragStartTop = Margin.Top; }
        }

        private void MoveDragVisual(MouseEventArgs e)
        {
            var cur = PointToScreen(e.GetPosition(this));
            double dx = (cur.X - _dragStartScreen.X) / DpiScaleX();
            double dy = (cur.Y - _dragStartScreen.Y) / DpiScaleX();
            // Visuel direct (pas de Notify pendant le drag : Ã©vite rebuild + save Ã  chaque pixel)
            HorizontalAlignment = HorizontalAlignment.Left;
            VerticalAlignment = VerticalAlignment.Top;
            Margin = new Thickness(Math.Max(0, _dragStartLeft + dx), Math.Max(0, _dragStartTop + dy), 0, 0);
        }

        /// <summary>True si l'Ã©lÃ©ment est dans la carte dÃ©pliÃ©e (WidgetHost, sÃ©lecteur,
        /// vues plugins). Le drag libre ne s'arme jamais lÃ  : les contrÃ´les custom
        /// (Border + MouseDown) seraient avalÃ©s.</summary>
        private bool IsInsideExpandedPanel(DependencyObject? elt)
        {
            try
            {
                while (elt != null)
                {
                    if (ReferenceEquals(elt, ExpandedPanel)) return true;
                    elt = System.Windows.Media.VisualTreeHelper.GetParent(elt);
                }
            }
            catch { }
            return false;
        }

        /// <summary>True si l'Ã©lÃ©ment (ou un ancÃªtre) est interactif :
        /// bouton, carte widget (Tag), slider, grip, scroller. Le drag libre
        /// ne s'arme jamais dessus pour ne pas manger les clics.</summary>
        private static bool IsInteractiveElement(DependencyObject? elt)
        {
            try
            {
                while (elt != null)
                {
                    if (elt is Button or Thumb or Slider or ScrollViewer) return true;
                    if (elt is Border b && b.Tag is IslandWidget) return true;
                    if (elt is UserControl) return false;
                    elt = System.Windows.Media.VisualTreeHelper.GetParent(elt);
                }
            }
            catch { }
            return false;
        }

        private double DpiScaleX()
        {
            try
            {
                var src = PresentationSource.FromVisual(this);
                return src?.CompositionTarget?.TransformToDevice.M11 ?? 1.0;
            }
            catch { return 1.0; }
        }

        /// <summary>Description compacte d'une source d'event (qui a Ã©tÃ© cliquÃ©).</summary>
        private static string ElDesc(object? o)
        {
            try
            {
                if (o == null) return "null";
                if (o is FrameworkElement fe)
                {
                    string extra = "";
                    if (!string.IsNullOrEmpty(fe.Name)) extra += "#" + fe.Name;
                    if (fe.Tag is IslandWidget iw) extra += "[card:" + iw.GadgetType + "]";
                    else if (fe.Tag != null) extra += "[tag]";
                    if (fe is Button b) extra += "[btn:" + (b.Content?.ToString() ?? "") + "]";
                    if (fe is TextBlock t) extra += "[txt:" + ((t.Text?.Length ?? 0) > 24 ? t.Text!.Substring(0, 24) + "â€¦" : t.Text) + "]";
                    if (fe is Thumb) extra += "[grip]";
                    if (fe is Slider) extra += "[seek]";
                    return o.GetType().Name + extra;
                }
                return o.GetType().Name;
            }
            catch { return "?"; }
        }

        /// <summary>Photo complÃ¨te de l'Ã®lot : position, tailles, contenu, Ã©tat.</summary>
        private void LogSnapshot(string why)
        {
            try
            {
                double pwx = double.NaN, pwy = double.NaN, scx = 0, scy = 0;
                try
                {
                    var win = Window.GetWindow(this);
                    if (win != null)
                    {
                        var p = CompactRow.TranslatePoint(new Point(0, 0), win);
                        pwx = p.X; pwy = p.Y;
                    }
                    var s = PointToScreen(new Point(0, 0));
                    scx = s.X; scy = s.Y;
                }
                catch { }
                var cur = IslandVm.CurrentWidget;
                Palisades.Services.IslandDiag.Log($"SNAP-{why} state={IslandVm.State} pillWin=({pwx:0},{pwy:0}) scr=({scx:0},{scy:0}) root={IslandRoot.ActualWidth:0}x{IslandRoot.ActualHeight:0} panel={ExpandedPanel.ActualWidth:0}x{ExpandedPanel.ActualHeight:0}/{ExpandedPanel.Visibility} widget={cur?.GadgetType} np=[{IslandVm.NpTitle}]/[{IslandVm.NpArtist}]/{IslandVm.NpPlaying}");
            }
            catch { }
        }
    }
}

