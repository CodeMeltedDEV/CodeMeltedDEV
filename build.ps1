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

    # 1. Stage documents/articles/index.md (stripped of YAML frontmatter) as root landing page
    $devReadmePath = "$PSScriptRoot/dev-readme.md"
    $articlesRaw = Get-Content -Path "$PSScriptRoot/documents/articles/index.md" -Raw
    $articlesBody = $articlesRaw -replace '(?s)^---\r?\n.*?\r?\n---\r?\n?', ''
    Set-Content -Path $devReadmePath -Value $articlesBody -NoNewline

    # 2. Inject root README.md into documents/about/project/index.md at <!-- README_CONTENT -->
    $projectIndexPath = "$PSScriptRoot/documents/about/project/index.md"
    $originalProjectMd = Get-Content -Path $projectIndexPath -Raw
    $readmeRaw = (Get-Content -Path "$PSScriptRoot/README.md" -Raw) `
      -replace '(?s)^---\r?\n.*?\r?\n---\r?\n?', '' `
      -replace '^\s*!\[[^\]]*\]\((?:https://codemelted\.dev)?/assets/images/logo-codemelted-dev\.png\)\s*\r?\n?', '' `
      -replace 'src="documents/', 'src="../../'
    $mergedProjectMd = $originalProjectMd -replace '<!-- README_CONTENT -->', $readmeRaw
    Set-Content -Path $projectIndexPath -Value $mergedProjectMd -NoNewline

    try {
      # Build the documentation
      Remove-Item -Path $PSScriptRoot/dev -Force -Recurse `
        -ErrorAction SilentlyContinue
      npx typedoc --skipErrorChecking
      if ($LASTEXITCODE -ne 0) {
        throw "make_js - 'typedoc --skipErrorChecking' failed."
      }
    } finally {
      # 3. Always restore documents/about/project/index.md and remove dev-readme.md
      Set-Content -Path $projectIndexPath -Value $originalProjectMd -NoNewline
      Remove-Item -Path $devReadmePath -Force -ErrorAction SilentlyContinue
    }

    # Finish up the prepping of the documentation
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
      # Build documentation (includes tauri module via --all-features)
      cargo doc --all-features --no-deps
      if ($LASTEXITCODE -ne 0) {
        throw "make_rust - 'cargo doc --all-features --no-deps' failed."
      }

      # Run unit & doc tests with code coverage for the codemelted crate only
      $devDir = "$PSScriptRoot/dev"
      $lcovPath = "$devDir/lcov.info"
      New-Item -Path $devDir -ItemType Directory -Force | Out-Null
      if (Test-Path $lcovPath -PathType Container) {
        Remove-Item -Path $lcovPath -Force -Recurse
      }
      cargo llvm-cov --package codemelted --all-features --lcov `
        --output-path $lcovPath
      if ($LASTEXITCODE -ne 0) {
        throw "make_rust - 'cargo llvm-cov' failed."
      }

      # Build release rlib + cdylib
      cargo build --release
      if ($LASTEXITCODE -ne 0) {
        throw "make_rust - 'cargo build --release' failed."
      }

      # Stage documentation
      Remove-Item -Path "$devDir/codemelted_rs" -Force -Recurse `
        -ErrorAction SilentlyContinue
      Copy-Item -Path "target/doc" -Destination "$devDir/codemelted_rs" `
        -Force -Recurse -ErrorAction Stop

      # Stage grcov HTML coverage report alongside documentation
      $covDest = "$devDir/codemelted_rs/coverage"
      Remove-Item -Path $covDest -Force -Recurse -ErrorAction SilentlyContinue
      New-Item -Path $covDest -ItemType Directory -Force | Out-Null
      grcov $lcovPath `
        --source-dir . `
        --output-type html `
        --output-path $covDest `
        --ignore-not-existing
      if ($LASTEXITCODE -ne 0) {
        throw "make_rust - 'grcov' failed."
      }

      # Flatten grcov's nested html/ folder directly into coverage/
      if (Test-Path "$covDest/html") {
        Get-ChildItem -Path "$covDest/html" -Force | Move-Item -Destination $covDest -Force
        Remove-Item -Path "$covDest/html" -Force
      }

      # Apply dark theme override to grcov HTML files
      $darkCss = @"
<style>
  /* Keep scrolling active while hiding the visual scrollbar */
  html, body, * {
    scrollbar-width: none !important;
    -ms-overflow-style: none !important;
  }
  html::-webkit-scrollbar,
  body::-webkit-scrollbar,
  *::-webkit-scrollbar {
    display: none !important;
    width: 0 !important;
    height: 0 !important;
  }

  html, body, .section, .footer { background-color: #0f172a !important; color: #e2e8f0 !important; }
  .hero.is-light, .box, .card { background-color: #1e293b !important; color: #e2e8f0 !important; }
  .has-background-white, .has-background-white-ter, .has-background-white-bis,
  .has-background-light, .has-background-grey-lighter, .has-background-grey-lightest {
    background-color: #0b1120 !important;
    color: #e2e8f0 !important;
  }
  .title, .subtitle, .label, strong, th { color: #f8fafc !important; }
  a { color: #38bdf8 !important; }
  a:hover { color: #7dd3fc !important; }
  .table { background-color: #1e293b !important; color: #e2e8f0 !important; }
  .table td, .table th { border-color: #334155 !important; }
  .table.is-striped tbody tr:not(.is-selected):nth-child(even) { background-color: #172033 !important; }
  .table.is-hoverable tbody tr:not(.is-selected):hover { background-color: #26334d !important; }

  /* Source code viewer panel & syntax tokens */
  pre, code, .code, .source-code {
    background-color: #0b1120 !important;
    color: #e2e8f0 !important;
  }
  pre span, code span {
    color: inherit;
  }
  /* Brighten muted comment / punctuation tokens */
  .has-text-grey, .has-text-grey-light, .has-text-grey-lighter, .has-text-grey-dark {
    color: #94a3b8 !important;
  }
  .has-text-dark, .has-text-black {
    color: #e2e8f0 !important;
  }

  /* Progress bars in the File column */
  progress.progress { background-color: #334155 !important; }
  progress.progress::-webkit-progress-bar { background-color: #334155 !important; }
  progress.progress.is-warning::-webkit-progress-value { background-color: #d97706 !important; }
  progress.progress.is-success::-webkit-progress-value { background-color: #16a34a !important; }
  progress.progress.is-danger::-webkit-progress-value { background-color: #dc2626 !important; }

  /* High-contrast coverage cells (table cells + drill-down lines) */
  .has-background-warning, .has-background-warning-light {
    background-color: #78350f !important;
    color: #fef3c7 !important;
  }
  .has-background-success, .has-background-success-light, tr.is-covered, span.is-covered {
    background-color: #14532d !important;
    color: #dcfce7 !important;
  }
  .has-background-danger, .has-background-danger-light, tr.is-uncovered, span.is-uncovered {
    background-color: #7f1d1d !important;
    color: #fee2e2 !important;
  }

  /* Tags & badges */
  .tag.is-success { background-color: #15803d !important; color: #f0fdf4 !important; }
  .tag.is-danger { background-color: #b91c1c !important; color: #fef2f2 !important; }
  .tag.is-warning { background-color: #92400e !important; color: #fef3c7 !important; }
</style>
</head>
"@

      Get-ChildItem -Path $covDest -Filter "*.html" -Recurse | ForEach-Object {
        $html = Get-Content -Path $_.FullName -Raw
        $html = $html -replace '</head>', $darkCss
        Set-Content -Path $_.FullName -Value $html -NoNewline
      }

      # Stage native dynamic library (cdylib) for PowerShell / FFI consumers
      $libDir = "$devDir/lib"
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
