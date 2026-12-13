using System;
using System.IO;

namespace Palisades.Services
{
    /// <summary>Trace DIAG du Dynamic Island : %LocalAppData%/Palisades/island_hover.log.
    /// Partage service + VM + vues (un seul fichier).
    /// DISABLED by default: every call used to stat + open/append/close the file
    /// on the UI thread (per hover decision, per settings tick, per NP change).
    /// Enable with env var PALISADES_ISLAND_DEBUG=1 or by creating the marker
    /// file "island_debug.on" next to the log. </summary>
    internal static class IslandDiag
    {
        private static readonly string Path = System.IO.Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "Palisades", "island_hover.log");

        private static readonly object _lock = new();
        private static int _writes;

        public static bool Enabled { get; } = ComputeEnabled();

        private static bool ComputeEnabled()
        {
            try
            {
                string? v = Environment.GetEnvironmentVariable("PALISADES_ISLAND_DEBUG");
                if (string.Equals(v, "1", StringComparison.OrdinalIgnoreCase) ||
                    string.Equals(v, "true", StringComparison.OrdinalIgnoreCase))
                    return true;
                string marker = System.IO.Path.Combine(
                    Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                    "Palisades", "island_debug.on");
                return File.Exists(marker);
            }
            catch { return false; }
        }

        public static void Log(string msg)
        {
            if (!Enabled) return;
            lock (_lock)
            {
                try
                {
                    if (++_writes % 200 == 0)
                    {
                        var f = new FileInfo(Path);
                        if (f.Exists && f.Length > 300 * 1024)
                            f.Delete();
                    }
                    File.AppendAllText(Path, "[" + DateTime.Now.ToString("HH:mm:ss.fff") + "] " + msg + Environment.NewLine);
                }
                catch { }
            }
        }
    }
}
