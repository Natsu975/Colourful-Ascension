Add-Type -AssemblyName PresentationCore
$n=(Get-ChildItem img\*.webp).Count;$o=[IO.File]::Create("$PWD\img\tutte.bin")
for($i=0;$i -lt $n;$i++){$s=[IO.File]::OpenRead("$PWD\img\$i.webp");$f=[Windows.Media.Imaging.BitmapDecoder]::Create($s,'PreservePixelFormat','OnLoad').Frames[0];$c=New-Object Windows.Media.Imaging.FormatConvertedBitmap $f,([Windows.Media.PixelFormats]::Bgra32),$null,0
$w=$c.PixelWidth;$h=$c.PixelHeight;$b=New-Object byte[] ($w*$h*4);$c.CopyPixels($b,$w*4,0);$o.Write([BitConverter]::GetBytes([int]$w),0,4);$o.Write([BitConverter]::GetBytes([int]$h),0,4);$o.Write($b,0,$b.Length);$s.Close();if($i -lt 2){"$w x $h"}}
$o.Close()
