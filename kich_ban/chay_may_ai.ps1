$ErrorActionPreference = "Stop"
$Goc = Resolve-Path (Join-Path $PSScriptRoot "..")
$ThuMucAI = Join-Path $Goc "may_ai"
Set-Location $ThuMucAI

if (-not (Get-Command python -ErrorAction SilentlyContinue)) {
    throw "Chua tim thay Python."
}

if (-not (Test-Path ".venv")) {
    python -m venv .venv
}

$Python = Join-Path $ThuMucAI ".venv\Scripts\python.exe"
& $Python -m pip install --upgrade pip
& $Python -m pip install -r requirements.txt
& $Python khoi_dong.py
