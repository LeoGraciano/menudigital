# Setup build environment for Rust with GNU toolchain
$env:PATH = "C:\msys64\mingw64\bin;C:\msys64\usr\bin;$env:PATH"
Write-Host "Build environment configured. You can now run: cargo build --release"