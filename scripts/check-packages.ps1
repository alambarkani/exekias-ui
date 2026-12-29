# Resolve unpublished dependencies from the packaged sources.
$ErrorActionPreference = 'Stop'
cargo package --locked --workspace --exclude exekias-gallery --allow-dirty --all-features --no-verify
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$directory = New-Item -ItemType Directory -Path ("target/unpacked-" + [guid]::NewGuid())
$manifest = Join-Path $directory.FullName Cargo.toml
@"
[workspace]
resolver = "3"
members = ["egui_exekias*"]

[profile.dev]
debug = 0

[patch.crates-io]
"@ | Set-Content -Encoding utf8 $manifest
$packages = (cargo metadata --no-deps --locked --format-version 1 | ConvertFrom-Json).packages
if ($LASTEXITCODE) { exit $LASTEXITCODE }
foreach ($package in $packages) {
    if ($package.name -eq 'exekias-gallery') { continue }
    $name = $package.name
    $archive = "$name-$($package.version)"
    tar -xf "target/package/$archive.crate" -C $directory.FullName
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    foreach ($file in 'LICENSE-APACHE','LICENSE-MIT','README.md','Cargo.toml','src/lib.rs') {
        if (!(Test-Path "$directory/$archive/$file")) { throw "Missing $archive/$file" }
    }
    "$name = { path = `"$archive`" }" | Add-Content -Encoding utf8 $manifest
    Write-Output "Checked $archive contents"
}
cargo test --manifest-path $manifest --workspace --all-features --target-dir target/archive-tests --quiet
exit $LASTEXITCODE
