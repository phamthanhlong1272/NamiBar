# Build the standalone Windows x64 app. Never include profiles, caches or model files.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $root
try {
    $hostLine = rustc -vV | Select-String '^host: '
    if ($hostLine.Line -ne 'host: x86_64-pc-windows-msvc') { throw 'Use the x64 Windows MSVC toolchain.' }
    cargo build --release --locked --bin namibar
    if ($LASTEXITCODE -ne 0) { throw 'NamiBar build failed.' }
    $binary = Get-Item -LiteralPath (Join-Path $root 'target\release\namibar.exe')
    $version = $binary.VersionInfo.ProductVersion
    if ($binary.VersionInfo.ProductName -ne 'NamiBar' -or $version -notmatch '^\d+\.\d+\.\d+$') {
        throw 'Unexpected Windows version resource.'
    }
    $folder = Join-Path $root "dist\NamiBar-$version-x64"
    $zip = "$folder.zip"
    $files = [ordered]@{
        'NamiBar.exe' = $binary.FullName
        'LICENSE.txt' = 'LICENSE'
        'THIRD-PARTY-NOTICES.txt' = 'THIRD-PARTY-NOTICES.txt'
        'NAMIBAR.md' = 'NAMIBAR.md'
    }
    foreach ($picture in 'office', 'clipboard', 'compact', 'controls', 'controls-bottom', 'sessions') {
        $key = "docs\namibar\$picture.png"
        $files[$key] = $key
    }
    New-Item -ItemType Directory -Force -Path (Join-Path $folder 'docs\namibar') | Out-Null
    foreach ($entry in $files.GetEnumerator()) {
        Copy-Item -LiteralPath $entry.Value -Destination (Join-Path $folder $entry.Key) -Force
    }

    # Zip an explicit allowlist, even when a previous build directory contains other files.
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $outFile = [System.IO.File]::Create($zip)
    try {
        $archive = [System.IO.Compression.ZipArchive]::new($outFile, [System.IO.Compression.ZipArchiveMode]::Create)
        try {
            foreach ($key in $files.Keys) {
                [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                    $archive, (Join-Path $folder $key), $key.Replace('\','/')
                ) | Out-Null
            }
        } finally { $archive.Dispose() }
    } finally { $outFile.Dispose() }
    Get-FileHash -LiteralPath $zip -Algorithm SHA256
} finally { Pop-Location }
