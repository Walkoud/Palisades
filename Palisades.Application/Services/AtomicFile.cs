using System;
using System.IO;
using System.Threading;

namespace Palisades.Services
{
    /// <summary>
    /// Atomic-ish text write: content goes to a ".tmp" file in the same folder,
    /// then replaces the target with File.Move. A sharing violation (e.g. the
    /// 5-minute backup copying every *.json) or a crash mid-write can therefore
    /// never truncate the real file. Retries a few times with backoff.
    /// Same pattern already proven in ContainerManager.SaveJsonAtomic and
    /// DynamicIslandService.Save.
    /// </summary>
    public static class AtomicFile
    {
        public static bool TryWriteAllText(string path, string contents, int retries = 6)
        {
            string tmp = path + ".tmp";
            int attempts = Math.Max(1, retries);
            for (int attempt = 0; attempt < attempts; attempt++)
            {
                try
                {
                    string? dir = Path.GetDirectoryName(Path.GetFullPath(path));
                    if (!string.IsNullOrEmpty(dir)) Directory.CreateDirectory(dir);
                    File.WriteAllText(tmp, contents);
                    File.Move(tmp, path, true);
                    return true;
                }
                catch
                {
                    if (attempt + 1 < attempts) Thread.Sleep(50 * (attempt + 1));
                }
            }
            try { File.Delete(tmp); } catch { }
            return false;
        }
    }
}
