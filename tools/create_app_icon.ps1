Add-Type -AssemblyName System.Drawing

$outDir = Join-Path $PSScriptRoot '..\assets'
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$icoPath = Join-Path $outDir 'app.ico'
$sizes = @(16, 32, 48, 64, 128, 256)
$pngs = @()

function New-PointF([float]$x, [float]$y) {
    New-Object System.Drawing.PointF -ArgumentList @($x, $y)
}

foreach ($size in $sizes) {
    $bmp = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.Clear([System.Drawing.Color]::FromArgb(10, 13, 19))

    $pad = [float]($size * 0.08)
    $rect = New-Object System.Drawing.RectangleF -ArgumentList @([float]$pad, [float]$pad, [float]($size - 2*$pad), [float]($size - 2*$pad))
    $bg = New-Object System.Drawing.SolidBrush -ArgumentList ([System.Drawing.Color]::FromArgb(18, 25, 33))
    $g.FillEllipse($bg, $rect)
    $bg.Dispose()

    $cx = $size / 2.0
    $shield = New-Object System.Drawing.Drawing2D.GraphicsPath
    $shield.AddPolygon([System.Drawing.PointF[]]@(
        (New-PointF ($size*0.22) ($size*0.19)),
        (New-PointF ($size*0.78) ($size*0.19)),
        (New-PointF ($size*0.72) ($size*0.68)),
        (New-PointF $cx ($size*0.87)),
        (New-PointF ($size*0.28) ($size*0.68))
    ))
    $shieldBrush = New-Object System.Drawing.SolidBrush -ArgumentList ([System.Drawing.Color]::FromArgb(32, 42, 51))
    $g.FillPath($shieldBrush, $shield)
    $shieldBrush.Dispose()
    $pen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(210, 177, 77), [Math]::Max(1, $size*0.035))
    $g.DrawPath($pen, $shield)
    $pen.Dispose()

    $flame = New-Object System.Drawing.Drawing2D.GraphicsPath
    $flame.AddPolygon([System.Drawing.PointF[]]@(
        (New-PointF $cx ($size*0.29)),
        (New-PointF ($size*0.40) ($size*0.51)),
        (New-PointF ($size*0.43) ($size*0.67)),
        (New-PointF $cx ($size*0.75)),
        (New-PointF ($size*0.59) ($size*0.67)),
        (New-PointF ($size*0.61) ($size*0.48))
    ))
    $flameBrush = New-Object System.Drawing.SolidBrush -ArgumentList ([System.Drawing.Color]::FromArgb(44, 190, 183))
    $g.FillPath($flameBrush, $flame)
    $flameBrush.Dispose()

    $inner = New-Object System.Drawing.Drawing2D.GraphicsPath
    $inner.AddPolygon([System.Drawing.PointF[]]@(
        (New-PointF $cx ($size*0.43)),
        (New-PointF ($size*0.48) ($size*0.58)),
        (New-PointF $cx ($size*0.67)),
        (New-PointF ($size*0.54) ($size*0.57))
    ))
    $g.FillPath((New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(224, 188, 74))), $inner)

    $pngStream = New-Object System.IO.MemoryStream
    $bmp.Save($pngStream, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngs += ,$pngStream.ToArray()
    $pngStream.Dispose(); $inner.Dispose(); $flame.Dispose(); $shield.Dispose(); $g.Dispose(); $bmp.Dispose()
}

$fs = [System.IO.File]::Open($icoPath, [System.IO.FileMode]::Create)
$bw = New-Object System.IO.BinaryWriter($fs)
$bw.Write([uint16]0); $bw.Write([uint16]1); $bw.Write([uint16]$sizes.Count)
$offset = 6 + (16 * $sizes.Count)
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $dim = if ($sizes[$i] -ge 256) { 0 } else { $sizes[$i] }
    $bw.Write([byte]$dim); $bw.Write([byte]$dim); $bw.Write([byte]0); $bw.Write([byte]0)
    $bw.Write([uint16]1); $bw.Write([uint16]32); $bw.Write([uint32]$pngs[$i].Length); $bw.Write([uint32]$offset)
    $offset += $pngs[$i].Length
}
foreach ($png in $pngs) { $bw.Write($png) }
$bw.Dispose(); $fs.Dispose()
Write-Output $icoPath
