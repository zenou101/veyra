using System;
using System.Globalization;
using System.IO;
using System.Linq;
using Veyra.Core.Models;
using Veyra.Display.Recovery;
using Xunit;

namespace Veyra.Display.Tests;

/// <summary>
/// Golden snapshots shared with the Rust guard (native/veyra-guard/tests/golden). The C# store seals
/// them; the Rust guard must accept exactly these files. Set VEYRA_WRITE_GOLDEN=1 to regenerate.
/// </summary>
public sealed class GuardGoldenSnapshotTests
{
    private static string GoldenDir()
    {
        var dir = new DirectoryInfo(AppContext.BaseDirectory);
        while (dir is not null && !File.Exists(Path.Combine(dir.FullName, "Veyra.slnx"))) dir = dir.Parent;
        Assert.NotNull(dir);
        return Path.Combine(dir!.FullName, "native", "veyra-guard", "tests", "golden");
    }

    private static DisplayRecoverySnapshot Make(string token, params DisplayState[] displays) =>
        new() { Token = token, Displays = displays };

    private static (string Name, string Culture, DisplayRecoverySnapshot Snapshot)[] Cases() =>
    [
        ("two-displays", "", Make("token",
            new DisplayState("display-1", "\\\\.\\DISPLAY1", 1920, 1080, 165, 32, 0, 0, 0, 0, 0),
            new DisplayState("display-2", "\\\\.\\DISPLAY2", 1200, 1920, 60, 32, 90, 1920, 0, 0, 0))),
        ("negative-position", "", Make("a1b2c3",
            new DisplayState("d-left", "\\\\.\\DISPLAY2", 2560, 1440, 144, 32, 0, -2560, -120, 0, 0),
            new DisplayState("d-main", "\\\\.\\DISPLAY1", 1920, 1080, 60, 32, 270, 0, 0, 1, 2))),
        ("unicode-and-empty", "", Make("",
            new DisplayState("détecteur ✓ \"q\" \\ /", "", 800, 600, 75, 16, 180, 5, -7, 2, 0))),
        ("negative-swedish-culture", "sv-SE", Make("sv",
            new DisplayState("d1", "\\\\.\\DISPLAY1", 1920, 1080, 120, 32, 0, -1920, -1, 0, 0))),
    ];

    [Fact]
    public void Golden_snapshots_are_sealed_by_the_csharp_store()
    {
        var dir = GoldenDir();
        var write = Environment.GetEnvironmentVariable("VEYRA_WRITE_GOLDEN") == "1";
        Directory.CreateDirectory(dir);

        foreach (var (name, culture, snapshot) in Cases())
        {
            var path = Path.Combine(dir, name + ".json");
            var saved = CultureInfo.CurrentCulture;
            try
            {
                if (culture.Length > 0) CultureInfo.CurrentCulture = new CultureInfo(culture);
                if (write) DisplaySnapshotStore.Save(path, snapshot);
                Assert.True(DisplaySnapshotStore.TryLoad(path, out var loaded, out var error), name + ": " + error);
                Assert.Equal(snapshot.Displays.Count, loaded!.Displays.Count);
            }
            finally
            {
                CultureInfo.CurrentCulture = saved;
            }
        }
    }

    [Fact]
    public void Golden_files_exist_for_every_case()
    {
        var dir = GoldenDir();
        foreach (var (name, _, _) in Cases())
        {
            Assert.True(File.Exists(Path.Combine(dir, name + ".json")), name + ".json is missing; run with VEYRA_WRITE_GOLDEN=1");
        }
        Assert.True(Directory.GetFiles(dir, "*.json").Length >= Cases().Length);
    }
}
