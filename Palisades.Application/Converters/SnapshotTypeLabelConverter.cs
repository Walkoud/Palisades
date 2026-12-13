using System;
using System.Globalization;
using System.Windows.Data;
using Palisades.Services;

namespace Palisades.Converters
{
    /// <summary>Maps a snapshot Type ("Manual"/"Auto") to its localized category label.</summary>
    public class SnapshotTypeLabelConverter : IValueConverter
    {
        public object Convert(object value, Type targetType, object parameter, CultureInfo culture)
        {
            var t = value as string;
            if (string.Equals(t, "Auto", StringComparison.OrdinalIgnoreCase))
                return TranslationService.Instance["Db_SnapshotsAuto"];
            return TranslationService.Instance["Db_SnapshotsManual"];
        }

        public object ConvertBack(object value, Type targetType, object parameter, CultureInfo culture)
            => throw new NotImplementedException();
    }
}
