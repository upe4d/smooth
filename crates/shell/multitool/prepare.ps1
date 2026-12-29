$ErrorActionPreference='Stop'
# Подготовка проверенной версии SDK для сборки окна на Windows.
$d=Join-Path $PSScriptRoot '../../../target/webview-sdk'
New-Item -ItemType Directory -Force $d|Out-Null
$zip=Join-Path $d '../wv.zip'
if(!(Test-Path $zip)){Invoke-WebRequest 'https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/1.0.2903.40/microsoft.web.webview2.1.0.2903.40.nupkg' -OutFile $zip}
if((Get-FileHash $zip).Hash -ne 'EF128016DD1E51C59178C827ED5B8AA3322C57AFA8675D930F8109505542AD74'){throw 'SDK checksum'}
Add-Type -AssemblyName System.IO.Compression.FileSystem
$z=[IO.Compression.ZipFile]::OpenRead((Resolve-Path $zip))
try{foreach($name in 'lib/net462/Microsoft.Web.WebView2.Core.dll','lib/net462/Microsoft.Web.WebView2.WinForms.dll','build/native/x64/WebView2Loader.dll','LICENSE.txt','NOTICE.txt'){
$entry=$z.GetEntry($name)
[IO.Compression.ZipFileExtensions]::ExtractToFile($entry,(Join-Path $d $entry.Name),$true)
}}finally{$z.Dispose()}
