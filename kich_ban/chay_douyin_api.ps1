$ErrorActionPreference = "Stop"
$Goc = Resolve-Path (Join-Path $PSScriptRoot "..")
$ThuMucApi = Join-Path $Goc "nha_cung_cap\douyin_api"
$Python = Join-Path $ThuMucApi ".venv\Scripts\python.exe"
$Start = Join-Path $ThuMucApi "start.py"

if (-not (Test-Path $Start)) {
    throw "Khong tim thay backend: $Start"
}
if (-not (Test-Path $Python)) {
    throw "Khong tim thay moi truong Python: $Python"
}

Set-Location $ThuMucApi
Write-Host "Dang khoi dong Douyin API tai http://127.0.0.1:8766" -ForegroundColor Cyan
& $Python $Start
