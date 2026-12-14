param([Parameter(Mandatory)][string]$Output,[switch]$Checks)
$ErrorActionPreference='Stop'
$out=(New-Item -ItemType Directory -Path $Output -Force).FullName
$temp=(New-Item -ItemType Directory -Path build\ribbon -Force).FullName
$zig=if($env:ZIG_EXE){$env:ZIG_EXE}elseif(Test-Path .\build\toolchain33\ziglang\zig.exe){(Resolve-Path .\build\toolchain33\ziglang\zig.exe).Path}else{'zig'}
$xml=[IO.File]::ReadAllText((Resolve-Path ribbon\customUI.xml))
$wpsXml=$xml.Replace('FileOpen','Copy').Replace('EquationInsertNew','FileOpen').Replace('ScreenClipping','PictureInsertFromFile').Replace('ZoomOnePage','WindowNew').Replace('FontDialog','Italic')
[IO.File]::WriteAllText("$temp\ribbon_xml.h",'static constexpr wchar_t xml[]=LR"QF('+$xml+')QF";'+
  'static constexpr wchar_t wpsXml[]=LR"QF('+$wpsXml+')QF";')
foreach($arch in 'x86','x86_64'){
  $bits=if($arch -eq 'x86'){32}else{64}
  & $zig c++ -target "$arch-windows-gnu" -std=c++17 -Os -s -fno-exceptions -fno-rtti -nostdlib++ -shared "-I$temp" ribbon/Connect.cpp ribbon/exports.def -o "$out\QingFormula.Office$bits.dll" -loleaut32 -luuid -luser32
  if($LASTEXITCODE){throw "Native ribbon $bits failed"}
  if($Checks){
    & $zig c++ -target "$arch-windows-gnu" -std=c++17 -Os -s -fno-exceptions -fno-rtti -nostdlib++ "-I$temp" ribbon/check.cpp -o "$out\check-$arch.exe" -loleaut32 -luuid -luser32
    if($LASTEXITCODE){throw "Ribbon test build failed ($bits)"}
    & "$out\check-$arch.exe"
    if($LASTEXITCODE){throw "Ribbon test failed ($bits)"}
  }
}
& "$env:WINDIR\Microsoft.NET\Framework\v4.0.30319\csc.exe" /nologo /codepage:65001 /optimize+ /platform:anycpu /target:winexe "/out:$out\功能区管理.exe" /win32icon:icon.ico ribbon\Setup.cs
if($LASTEXITCODE){throw 'Ribbon setup build failed'}
