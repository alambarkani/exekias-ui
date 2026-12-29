# Run from the workspace root using PowerShell 7. No registry uploads.
$ErrorActionPreference = 'Stop'
$metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$packages = @($metadata.packages | Where-Object { $null -eq $_.publish })
$versions = @($packages.version | Sort-Object -Unique)
if ($versions.Count -ne 1) { throw 'Expected a single workspace release version.' }
$version = $versions[0]

& ./scripts/check-packages.ps1
if ($LASTEXITCODE) { exit $LASTEXITCODE }

$destination = New-Item -ItemType Directory -Path "target/releases/$version" -Force
$archives = foreach ($package in $packages) {
    Get-Item "target/package/$($package.name)-$version.crate"
}
$archives | ForEach-Object {
    $hash = (Get-FileHash -Algorithm SHA256 $_.FullName).Hash.ToLowerInvariant()
    "$hash  $($_.Name)"
} | Set-Content -Encoding ascii "$destination/SHA256SUMS"

$bundle = Join-Path $destination "Exekias-UI-$version.zip"
$sources = @('crates', 'gallery/src', 'gallery/examples', 'gallery/Cargo.toml', 'gallery/index.html',
    'docs', 'scripts', 'Cargo.toml', 'Cargo.lock', 'README.md', 'CHANGELOG.md',
    'THIRD-PARTY.md', 'LICENSE-MIT', 'LICENSE-APACHE', '.github/workflows/ci.yml', '.gitignore')
$staging = New-Item -ItemType Directory -Path ("target/bundle-" + [guid]::NewGuid())
foreach ($source in $sources) {
    $parent = Split-Path $source -Parent
    $folder = New-Item -ItemType Directory -Force -Path (Join-Path $staging $parent)
    Copy-Item -LiteralPath $source -Destination $folder.FullName -Recurse -Force
}
Copy-Item -LiteralPath $archives.FullName -Destination $staging.FullName
Copy-Item -LiteralPath "$destination/SHA256SUMS" -Destination $staging.FullName
$temporary = "$staging.zip"
[System.IO.Compression.ZipFile]::CreateFromDirectory($staging.FullName, $temporary)
$zip = [System.IO.Compression.ZipFile]::OpenRead($temporary)
try {
    foreach ($archive in $archives) {
        $stream = $zip.GetEntry($archive.Name).Open()
        try {
            if ((Get-FileHash -InputStream $stream).Hash -ne (Get-FileHash $archive.FullName).Hash) {
                throw "Checksum mismatch for $($archive.Name)"
            }
        } finally { $stream.Dispose() }
    }
} finally { $zip.Dispose() }
Move-Item -LiteralPath $temporary -Destination $bundle -Force
$hash = (Get-FileHash -Algorithm SHA256 $bundle).Hash.ToLowerInvariant()
"$hash  $(Split-Path $bundle -Leaf)" | Set-Content -Encoding ascii "$bundle.sha256"
Write-Output "Verified $($archives.Count) packages in $bundle"
