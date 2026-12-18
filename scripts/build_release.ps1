param(
    [string]$OutDir = "dist"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$CliDir = Join-Path $RepoRoot "cli"
$GuiDir = Join-Path $RepoRoot "gui"

# Optional portable llvm-mingw fallback if VS C++ build tools are absent locally
$LlvmClang = "C:\Tools\llvm-mingw\llvm-mingw-20261202-ucrt-x86_64\bin\x86_64-w64-mingw32-clang.exe"
$TargetTriple = ""
if (Test-Path $LlvmClang) {
    $env:PATH = "G:\Users\Admin\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin;C:\Tools\llvm-mingw\llvm-mingw-20261202-ucrt-x86_64\bin;G:\Users\Admin\.cargo\bin;" + $env:PATH
    $env:CARGO_BUILD_TARGET = "x86_64-pc-windows-gnullvm"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = $LlvmClang
    $TargetTriple = "x86_64-pc-windows-gnullvm"
}

Push-Location $CliDir
try {
    cargo build --release --bin winforge --bin WinForge_GUI
    if ($LASTEXITCODE -ne 0) { throw "Cargo release build failed" }
} finally {
    Pop-Location
}

$ReleaseBinDir = if ($TargetTriple) {
    Join-Path $CliDir "target\$TargetTriple\release"
} else {
    Join-Path $CliDir "target\release"
}

$SuiteRoot = Join-Path $RepoRoot (Join-Path $OutDir "WinForge_Control_Center")
$StageCli = Join-Path $SuiteRoot "cli"
$StageGui = Join-Path $SuiteRoot "gui"

New-Item -ItemType Directory -Force -Path $StageCli, $StageGui | Out-Null
Copy-Item -Force (Join-Path $ReleaseBinDir "winforge.exe") (Join-Path $StageCli "winforge.exe")
Copy-Item -Force (Join-Path $ReleaseBinDir "WinForge_GUI.exe") (Join-Path $StageGui "WinForge_GUI.exe")

foreach ($item in @("app.py", "winforge_service.py", "launch_gui.py", "Launch_WinForge_GUI.bat", "requirements.txt")) {
    Copy-Item -Force (Join-Path $GuiDir $item) (Join-Path $StageGui $item)
}
Copy-Item -Recurse -Force (Join-Path $GuiDir "templates") (Join-Path $StageGui "templates")
Copy-Item -Recurse -Force (Join-Path $GuiDir "static") (Join-Path $StageGui "static")
Copy-Item -Force (Join-Path $RepoRoot "README.md") (Join-Path $SuiteRoot "README.md")
Copy-Item -Force (Join-Path $RepoRoot "LICENSE") (Join-Path $SuiteRoot "LICENSE")

Write-Output "Staged portable WinForge Control Center in $SuiteRoot"
