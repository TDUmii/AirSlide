$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
    if (Get-Command rtk -ErrorAction SilentlyContinue) { rtk cargo build --release --locked } else { cargo build --release --locked }
    if ($LASTEXITCODE) {throw 'Cargo failed'}
    $name='mediapipe-1.5.0-py3-none-win_amd64.whl'
    $hash='7E259EE37DDBDFA3ACF9F76F45D30BA366C78AC22C31093A0EEAAF05113EADA7'
    if (!(Test-Path "target/$name")) {
        $meta=Invoke-RestMethod https://pypi.org/pypi/mediapipe/1.5.0/json
        $url=($meta.urls | Where-Object filename -eq $name).url
        Invoke-WebRequest $url -OutFile "target/$name"
    }
    if ((Get-FileHash "target/$name").Hash -ne $hash) {throw 'Unexpected MediaPipe wheel'}
    $out='target/AirSlide-Rust-0.2.1-win64'
    New-Item -ItemType Directory -Force $out | Out-Null
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip=[IO.Compression.ZipFile]::OpenRead((Resolve-Path "target/$name").Path)
    try {
        $files=@{'mediapipe/tasks/c/libmediapipe.dll'='libmediapipe.dll';'mediapipe-1.5.0.dist-info/licenses/NOTICE'='NOTICE';'mediapipe-1.5.0.dist-info/licenses/LICENSE'='LICENSE-MediaPipe'}
        foreach($key in $files.Keys){
            [IO.Compression.ZipFileExtensions]::ExtractToFile($zip.GetEntry($key), (Join-Path (Resolve-Path $out).Path $files[$key]), $true)
        }
    } finally {$zip.Dispose()}
    Copy-Item target/release/airslide.exe,README.vi.md,../LICENSE -Destination $out
    $paths='airslide.exe','README.vi.md','LICENSE','LICENSE-MediaPipe','NOTICE','libmediapipe.dll' | ForEach-Object { Join-Path $out $_ }
    Compress-Archive -LiteralPath $paths -DestinationPath "$out.zip" -Force
    Get-FileHash "$out.zip"
} finally {Pop-Location}
