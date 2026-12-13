# Regenerate the Studio lighting layers with Windows PowerShell.
Add-Type -AssemblyName System.Drawing
if (-not ('StudioLighting' -as [type])) {
    Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @"
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class StudioLighting {
    static double Bell(double x, double y) {
        return Math.Exp(-0.5 * (x*x + y*y));
    }

    static byte Channel(double value) {
        return (byte)Math.Max(0, Math.Min(255, Math.Round(value)));
    }

    public static void Render(string folder, string layer, int width, int height) {
        var noise = new Random(42);
        var pixels = new byte[width * height * 4];
        for (int row = 0; row < height; row++) {
            for (int col = 0; col < width; col++) {
                double u = (col + 0.5) / width, v = (row + 0.5) / height;
                double x = 2*u - 1, y = 2*v - 1;
                double grain = noise.NextDouble() + noise.NextDouble() - 1;
                double r, g, b, a;
                if (layer == "backdrop") {
                    double wash = Bell((u-.68)/.42, (v-.65)/.64);
                    double floor = Bell((u-.66)/.38, (v-.915)/.078);
                    double light = 36*wash + 18*floor + 3*grain;
                    r = 13 + light; g = 37 + 1.23*light; b = 32 + 1.11*light;
                    a = 255;
                } else if (layer == "glow") {
                    // Feather to zero before the edge, even when the glow moves.
                    double edge = Math.Max(0, 1 - x*x - y*y);
                    r = 165; g = 193; b = 151;
                    a = 175 * edge * edge * Bell(x/.53, y/.65) + grain;
                } else {
                    r = 4; g = 16; b = 13;
                    a = 105 * Bell(x/.29, y/.17) + 100 * Bell(x/.24, y/.08)
                        + 42 * Bell(x/.32, y/.31);
                }
                int i = 4 * (row * width + col);
                pixels[i] = Channel(b);
                pixels[i+1] = Channel(g);
                pixels[i+2] = Channel(r);
                pixels[i+3] = Channel(a);
            }
        }
        using (var bitmap = new Bitmap(width, height, PixelFormat.Format32bppArgb)) {
            var data = bitmap.LockBits(new Rectangle(0,0,width,height),
                ImageLockMode.WriteOnly, bitmap.PixelFormat);
            Marshal.Copy(pixels, 0, data.Scan0, pixels.Length);
            bitmap.UnlockBits(data);
            bitmap.Save(System.IO.Path.Combine(folder, layer + ".png"), ImageFormat.Png);
        }
    }
}
"@
}
$folder = Join-Path $PSScriptRoot '../assets/studio'
[StudioLighting]::Render($folder, 'backdrop', 1920, 1040)
[StudioLighting]::Render($folder, 'glow', 1280, 1280)
[StudioLighting]::Render($folder, 'shadow', 1024, 256)
