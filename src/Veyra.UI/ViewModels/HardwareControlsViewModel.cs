using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using Veyra.Core.Models;
using Veyra.UI.Infrastructure;
using Veyra.UI.Services;

namespace Veyra.UI.ViewModels;

/// <summary>
/// The monitor's own brightness and contrast over DDC/CI, shown on the Display page.
/// The values the monitor reported before Veyra first touched them are remembered per display
/// so Restore original can put them back.
/// </summary>
public sealed class HardwareControlsViewModel : ObservableObject
{
    private readonly Dictionary<string, (double Brightness, double Contrast)> _originals = new();
    private DisplayInfo? _display;
    private bool _hasBrightness;
    private bool _hasContrast;
    private double _brightness = 50;
    private double _contrast = 50;
    private string _status = string.Empty;
    private bool _suppress;
    private CancellationTokenSource? _timer;

    public bool HasBrightness { get => _hasBrightness; private set { if (Set(ref _hasBrightness, value)) OnPropertyChanged(nameof(IsAvailable)); } }
    public bool HasContrast { get => _hasContrast; private set { if (Set(ref _hasContrast, value)) OnPropertyChanged(nameof(IsAvailable)); } }
    public bool IsAvailable => HasBrightness || HasContrast;
    public string Status { get => _status; private set => Set(ref _status, value); }

    public double Brightness
    {
        get => _brightness;
        set { if (Set(ref _brightness, value) && !_suppress) Schedule(false); }
    }

    public double Contrast
    {
        get => _contrast;
        set { if (Set(ref _contrast, value) && !_suppress) Schedule(true); }
    }

    public void Load(DisplayInfo display)
    {
        _display = display;
        using var ddc = MonitorDdc.TryOpen(display);
        _suppress = true;
        try
        {
            HasBrightness = ddc?.HasBrightness == true;
            HasContrast = ddc?.HasContrast == true;
            Brightness = ddc?.BrightnessPercent ?? 50;
            Contrast = ddc?.ContrastPercent ?? 50;
        }
        finally
        {
            _suppress = false;
        }

        if (IsAvailable && !_originals.ContainsKey(display.GdiDeviceName))
            _originals[display.GdiDeviceName] = (Brightness, Contrast);

        Status = IsAvailable
            ? "Sent to the monitor over DDC/CI. Other apps can read the same controls."
            : string.Empty;
    }

    public void Restore()
    {
        if (_display is null || !_originals.TryGetValue(_display.GdiDeviceName, out var original)) return;

        _timer?.Cancel();
        using var ddc = MonitorDdc.TryOpen(_display);
        if (ddc is not null)
        {
            if (ddc.HasBrightness) ddc.SetBrightnessPercent(original.Brightness);
            // Some monitors report 0 for contrast on a bad read; writing that back would
            // blank the picture, so a zero reading is never restored.
            if (ddc.HasContrast && original.Contrast > 0) ddc.SetContrastPercent(original.Contrast);
        }

        _suppress = true;
        try
        {
            Brightness = original.Brightness;
            Contrast = original.Contrast;
        }
        finally
        {
            _suppress = false;
        }
    }

    private void Schedule(bool contrast)
    {
        if (!IsAvailable || _display is null) return;

        _timer?.Cancel();
        var cts = new CancellationTokenSource();
        _timer = cts;
        _ = ApplyAfterDelayAsync(contrast, cts.Token);
    }

    private async Task ApplyAfterDelayAsync(bool contrast, CancellationToken token)
    {
        try { await Task.Delay(220, token); }
        catch (OperationCanceledException) { return; }

        if (_display is null || token.IsCancellationRequested) return;

        using var ddc = MonitorDdc.TryOpen(_display);
        if (ddc is null) { Status = "The monitor's DDC handle could not be opened."; return; }

        var ok = contrast ? ddc.SetContrastPercent(Contrast) : ddc.SetBrightnessPercent(Brightness);
        Status = ok ? "Sent to the monitor over DDC/CI. Other apps can read the same controls."
                    : "The monitor refused that DDC write.";
    }
}
