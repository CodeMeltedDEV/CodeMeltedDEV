#!/usr/bin/pwsh
# =============================================================================
$ABOUT_SCRIPT = @{
author = "mark.shaffer@codemelted.com / codemelted.dev"
copyright = "© 2025 - 2026 Mark Shaffer. All Rights Reserved."
license = @"
MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to
deal in the Software without restriction, including without limitation the
rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
IN THE SOFTWARE.
"@
history = @"
- [2026-SEP-30]: Added make_cli and make_rust options to the script.
- [2026-SEP-19]: Initial release of the build script to support the
  new codemelted_js project.
"@
todos = @"
1. Add a setup function to download and install all necessary items for the
   project.
2. Add a help function to display information about how to utilize this script
   for builds of this project.
"@
}
# =============================================================================
function main {
  # ---------------------------------------------------------------------------
  # [Helper Functions] --------------------------------------------------------
  # ---------------------------------------------------------------------------
  function help {
    Write-Host $ABOUT_SCRIPT.author
  }

  function message([string]$msg) {
    Write-Host
    Write-Host "MESSAGE: $msg"
    Write-Host
  }

  # ---------------------------------------------------------------------------
  # [MAKE FUNCTIONS] ----------------------------------------------------------
  # ---------------------------------------------------------------------------

  # Takes care of deploying the full build of the project to the
  # codemelted.com/dev domain.
  function deploy {
    message "Now uploading codemelted.com/dev content."
    Compress-Archive -Path dev -DestinationPath dev.zip -Force
    $hostService = $env:CODEMELTEDDEV_USER_AND_IP + $env:CODEMELTEDDEV_HOME
    scp dev.zip $hostService
    ssh $env:CODEMELTEDDEV_USER_AND_IP
    Remove-Item -Path dev.zip
    Remove-Item -Path dev -Recurse -Force
    message "Upload completed."
  }

  function make_js {
    message "Now building codemelted_js module."

    # Build the documentation
    Remove-Item -Path $PSScriptRoot/dev -Force -Recurse `
      -ErrorAction SilentlyContinue
    npx typedoc --skipErrorChecking
    if ($LASTEXITCODE -ne 0) {
      throw "make_js - 'typedoc --skipErrorChecking' failed."
    }

    # Finish up the the prepping of the documentation
    Copy-Item $PSScriptRoot/app $PSScriptRoot/dev -Force -Recurse `
      -ErrorAction Stop
    Copy-Item $PSScriptRoot/assets $PSScriptRoot/dev -Force -Recurse `
      -ErrorAction Stop
    Copy-Item $PSScriptRoot/codemelted_js/ $PSScriptRoot/dev/ -Force -Recurse `
      -ErrorAction Stop
    message "codemelted_js module build completed."
  }

function make_rust {
    message "Now building the codemelted_rs crate and dynamic library."
    Push-Location $PSScriptRoot/codemelted_rs
    try {
      # Build documentation (includes tauri module via #[cfg(any(feature = "tauri", doc))])
      cargo doc --no-deps
      if ($LASTEXITCODE -ne 0) {
        throw "make_rust - 'cargo doc --no-deps' failed."
      }

      # Run unit & doc tests across both default and tauri feature sets
      cargo test --all-features
      if ($LASTEXITCODE -ne 0) {
        throw "make_rust - 'cargo test --all-features' failed."
      }

      # Build release rlib + cdylib
      cargo build --release
      if ($LASTEXITCODE -ne 0) {
        throw "make_rust - 'cargo build --release' failed."
      }

      # Stage documentation
      New-Item -Path "$PSScriptRoot/dev" -ItemType Directory -Force | Out-Null
      Remove-Item -Path "$PSScriptRoot/dev/codemelted_rs" -Force -Recurse `
        -ErrorAction SilentlyContinue
      Copy-Item -Path "target/doc" -Destination "$PSScriptRoot/dev/codemelted_rs" `
        -Force -Recurse -ErrorAction Stop

      # Stage native dynamic library (cdylib) for PowerShell / FFI consumers
      $libDir = "$PSScriptRoot/dev/lib"
      New-Item -Path $libDir -ItemType Directory -Force | Out-Null
      Get-ChildItem -Path "target/release" -File |
        Where-Object { $_.Name -match '^(lib)?codemelted\.(dylib|so|dll)$' } |
        Copy-Item -Destination $libDir -Force -ErrorAction Stop
    } finally {
      Pop-Location
    }
    message "codemelted_rs build completed."
  }

  # ---------------------------------------------------------------------------
  # [MAIN ENTRY] --------------------------------------------------------------
  # ---------------------------------------------------------------------------
  try {
    [string]$action = $args[0] ?? ""
    switch ($action) {
      "--deploy" { deploy }
      "--make-js" { make_js }
      "--make-rust" { make_rust }
      "" {
        make_js
        make_rust
      }
      default { throw "build.ps1 - invalid parameter specified" }
    }
  } catch {
    Write-Host "ERROR: $($_.Exception.Message)" -ForegroundColor Red
    Set-Location $PSScriptRoot
    exit 1
  }
}
main @args
