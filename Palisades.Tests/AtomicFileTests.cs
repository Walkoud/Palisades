using System;
using System.IO;
using Palisades.Services;
using Xunit;

namespace Palisades.Tests
{
    public class AtomicFileTests
    {
        private static string NewTempDir()
        {
            string dir = Path.Combine(Path.GetTempPath(), "palisades-tests-" + Guid.NewGuid().ToString("N"));
            Directory.CreateDirectory(dir);
            return dir;
        }

        [Fact]
        public void Writes_content_and_replaces_previous()
        {
            string dir = NewTempDir();
            try
            {
                string path = Path.Combine(dir, "config.json");
                Assert.True(AtomicFile.TryWriteAllText(path, "{\"v\":1}"));
                Assert.Equal("{\"v\":1}", File.ReadAllText(path));
                Assert.False(File.Exists(path + ".tmp"));

                Assert.True(AtomicFile.TryWriteAllText(path, "{\"v\":2}"));
                Assert.Equal("{\"v\":2}", File.ReadAllText(path));
            }
            finally { try { Directory.Delete(dir, true); } catch { } }
        }

        [Fact]
        public void Creates_missing_directory()
        {
            string dir = NewTempDir();
            try
            {
                string path = Path.Combine(dir, "a", "b", "config.json");
                Assert.True(AtomicFile.TryWriteAllText(path, "x"));
                Assert.Equal("x", File.ReadAllText(path));
            }
            finally { try { Directory.Delete(dir, true); } catch { } }
        }

        [Fact]
        public void Locked_target_keeps_original_content()
        {
            string dir = NewTempDir();
            string path = Path.Combine(dir, "config.json");
            try
            {
                File.WriteAllText(path, "original");
                using (new FileStream(path, FileMode.Open, FileAccess.ReadWrite, FileShare.None))
                {
                    Assert.False(AtomicFile.TryWriteAllText(path, "replacement", retries: 2));
                }
                Assert.Equal("original", File.ReadAllText(path));
                Assert.False(File.Exists(path + ".tmp"));
            }
            finally { try { Directory.Delete(dir, true); } catch { } }
        }
    }
}
