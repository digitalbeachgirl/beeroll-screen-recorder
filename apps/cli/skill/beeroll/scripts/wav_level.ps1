# Loudness of a WAV file (16, 24 or 32 bit PCM). Prints length, peak and average level in dBFS.
# Windows PowerShell only, no other program needed.
param([Parameter(Mandatory = $true)][string]$Path)

Add-Type -TypeDefinition @"
using System;
using System.IO;
public static class WavLevel {
    public static string Measure(string path) {
        byte[] b = File.ReadAllBytes(path);
        int pos = 12, bits = 0, rate = 0, ch = 0, dataStart = -1, dataLen = 0;
        while (pos + 8 <= b.Length) {
            string id = System.Text.Encoding.ASCII.GetString(b, pos, 4);
            int size = BitConverter.ToInt32(b, pos + 4);
            if (id == "fmt ") { ch = BitConverter.ToInt16(b, pos + 10); rate = BitConverter.ToInt32(b, pos + 12); bits = BitConverter.ToInt16(b, pos + 22); }
            if (id == "data") { dataStart = pos + 8; dataLen = Math.Min(size, b.Length - dataStart); break; }
            pos += 8 + size + (size % 2);
        }
        if (dataStart < 0 || bits == 0) throw new Exception("not a PCM WAV file");
        int width = bits / 8; double full = Math.Pow(2, bits - 1);
        long count = dataLen / width; double peak = 0, sum = 0;
        for (long i = 0; i < count; i++) {
            int o = dataStart + (int)(i * width); double v;
            if (width == 2) v = BitConverter.ToInt16(b, o);
            else if (width == 3) v = (b[o] | (b[o + 1] << 8) | ((sbyte)b[o + 2] << 16));
            else if (width == 4) v = BitConverter.ToInt32(b, o);
            else throw new Exception("sample width " + width + " not handled");
            double a = Math.Abs(v); if (a > peak) peak = a; sum += v * v;
        }
        Func<double, string> db = x => x > 0 ? (20 * Math.Log10(x)).ToString("0.0", System.Globalization.CultureInfo.InvariantCulture) : "-inf";
        double seconds = (double)count / ch / rate;
        return seconds.ToString("0.0", System.Globalization.CultureInfo.InvariantCulture) + " s, peak " + db(peak / full) +
            " dBFS, average " + db(Math.Sqrt(sum / Math.Max(count, 1)) / full) + " dBFS";
    }
}
"@
[WavLevel]::Measure((Resolve-Path -LiteralPath $Path).Path)
