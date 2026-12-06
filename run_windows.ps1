param(
    [Parameter(Position = 0)]
    [string]$ApkPath = "",
    [switch]$Rebuild
)

$ErrorActionPreference = "Stop"

$exe = "$PSScriptRoot\target\release\winedroid.exe"

if ($Rebuild -or -not (Test-Path $exe)) {
    $sdk = "C:\Users\WORKPLUS\.xwin\sdk"
    $vc = "$sdk\VC\Tools\MSVC\14.44.17.14"
    $wkInc = "$sdk\Windows Kits\10\Include\10.0.26100"
    $wkLib = "$sdk\Windows Kits\10\Lib\10.0.26100"
    $env:INCLUDE = "$vc\include;$wkInc\ucrt;$wkInc\um;$wkInc\shared"
    $env:LIB = "$vc\lib\x64;$wkLib\ucrt\x64;$wkLib\um\x64"
    $env:CC = "clang-cl"
    $env:CXX = "clang-cl"
    $env:AR = "llvm-lib"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = "lld-link"

    Push-Location $PSScriptRoot
    try {
        cargo +stable-x86_64-pc-windows-msvc build --release --no-default-features --features gpu,audio --bin winedroid
    } finally {
        Pop-Location
    }
}

if ([string]::IsNullOrWhiteSpace($ApkPath)) {
    & $exe
} else {
    if (-not (Test-Path $ApkPath)) {
        $downloadsCandidate = Join-Path "$env:USERPROFILE\Downloads" $ApkPath
        if (Test-Path $downloadsCandidate) {
            $ApkPath = $downloadsCandidate
        }
    }
    & $exe $ApkPath
}
