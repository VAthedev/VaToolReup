$CongCu = @("node", "npm", "cargo", "rustc", "python")
foreach ($Ten in $CongCu) {
    $Lenh = Get-Command $Ten -ErrorAction SilentlyContinue
    if ($Lenh) {
        Write-Host "[OK] $Ten -> $($Lenh.Source)" -ForegroundColor Green
    } else {
        Write-Host "[THIEU] $Ten" -ForegroundColor Red
    }
}

$Goc = Resolve-Path (Join-Path $PSScriptRoot "..")
$TepCanCo = @(
    "cong_cu_nhi_phan\ffmpeg\ffmpeg.exe",
    "cong_cu_nhi_phan\ffmpeg\ffprobe.exe",
    "cong_cu_nhi_phan\yt_dlp\yt-dlp.exe"
)

foreach ($Tep in $TepCanCo) {
    $DuongDan = Join-Path $Goc $Tep
    if (Test-Path $DuongDan) {
        Write-Host "[OK] $Tep" -ForegroundColor Green
    } else {
        Write-Host "[THIEU] $Tep" -ForegroundColor Yellow
    }
}
