param([switch]$Checks,[string]$Runtime,[string]$Output)
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot)
if(!$Output){$Output=if($Checks){'build\checks'}else{'build\QingFormula'}}
$flags=@('build','--release','--locked')
if($Checks){$flags+='--features';$flags+='checks'}
& cargo @flags
if($LASTEXITCODE){throw 'Rust compilation failed'}
$metadata=cargo metadata --format-version 1 --locked --offline --filter-platform x86_64-pc-windows-gnu | ConvertFrom-Json
if($LASTEXITCODE){throw 'Cargo metadata unavailable'}
$exe=Join-Path $metadata.target_directory 'release\qingformula.exe'
$sys=($metadata.packages | Where-Object name -eq 'webview2-com-sys').manifest_path
$loader=Join-Path (Split-Path $sys) 'x64\WebView2Loader.dll'
$out=(New-Item -ItemType Directory -Path $Output -Force).FullName
if(!$Checks -and (Test-Path (Join-Path $out 'ui\checks.js'))){throw 'Choose a separate output directory for release builds.'}
Copy-Item -LiteralPath $exe -Destination (Join-Path $out '轻公式.exe') -Force
Copy-Item -LiteralPath $loader -Destination $out -Force
foreach($folder in 'ui','licenses'){
  $dest=New-Item -ItemType Directory -Path (Join-Path $out $folder) -Force
  Copy-Item "$folder\*" -Destination $dest.FullName -Recurse -Force
}
if($Checks){
  Copy-Item tools\checks.js (Join-Path $out 'ui\checks.js') -Force
  if($env:CHECK_MODELS -eq '1'){
    $src=(Get-Content -Raw tools\check-models.js)+[Environment]::NewLine+(Get-Content -Raw tools\checks.js)
    [IO.File]::WriteAllText((Join-Path $out 'ui\checks.js'),$src)
  }
  $html=Join-Path $out 'ui\index.html'
  $text=[IO.File]::ReadAllText($html).Replace('</body>','<script defer src="checks.js"></script></body>')
  [IO.File]::WriteAllText($html,$text)
}
if($Runtime){
   if(!(Test-Path (Join-Path $Runtime 'msedgewebview2.exe'))){throw 'Expected fixed WebView2 runtime folder'}
   $dest=New-Item -ItemType Directory -Path (Join-Path $out 'WebView2') -Force
   Copy-Item (Join-Path $Runtime '*') -Destination $dest.FullName -Recurse -Force
}
if(Test-Path '使用说明.txt'){ Copy-Item '使用说明.txt' -Destination $out -Force }
if(!$Checks){
  & "$PSScriptRoot\build-ribbon.ps1" -Output $out
}
Write-Output $out

