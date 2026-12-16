using System;
using System.Windows;
using System.Windows.Media;
using Veyra.Core.Models;
using Color = System.Windows.Media.Color;

namespace Veyra.UI.Infrastructure;

/// <summary>
/// Applies the Customize page's panel transparency to the shared card fill. Text stays
/// fully opaque: only the panel background's alpha changes, matching the original glass cards.
/// </summary>
public static class AppearanceService
{
    public static event Action? Changed;

    public static void Apply()
    {
        if (Application.Current is null) return;

        var settings = AppServices.Settings;
        var slate = string.Equals(settings.AppearanceMode, "Slate", StringComparison.OrdinalIgnoreCase);
        var opacity = SettingsOpacity(settings) * (slate ? 0.82 : 1.0);

        // Flat neutral panel tone (matches SurfaceColor); Slate is a touch deeper. Only alpha varies.
        var tone = slate ? Color.FromRgb(18, 18, 20) : Color.FromRgb(22, 22, 24);

        // Theme brushes are frozen by WPF, so mutating the shared instance silently does
        // nothing. Replace the resource instead; every Card uses DynamicResource and updates.
        var alpha = (byte)Math.Round(opacity * 255);
        var card = new SolidColorBrush(Color.FromArgb(alpha, tone.R, tone.G, tone.B));
        card.Freeze();
        Application.Current.Resources["CardGradientBrush"] = card;

        Changed?.Invoke();
    }

    private static double SettingsOpacity(AppSettings settings) =>
        double.IsFinite(settings.PanelOpacity) ? Math.Clamp(settings.PanelOpacity, 0.55, 1.0) : 0.92;
}
