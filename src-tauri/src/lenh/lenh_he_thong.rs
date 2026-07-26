use serde::Serialize;

use crate::he_thong::tim_cong_cu::tim_cong_cu;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrangThaiCongCu {
    pub ffmpeg: bool,
    pub ffprobe: bool,
    pub yt_dlp: bool,
    pub aria2c: bool,
    pub duong_dan_ffmpeg: Option<String>,
    pub duong_dan_ffprobe: Option<String>,
    pub duong_dan_yt_dlp: Option<String>,
    pub duong_dan_aria2c: Option<String>,
}

#[tauri::command]
pub fn kiem_tra_cong_cu() -> TrangThaiCongCu {
    let ffmpeg = tim_cong_cu("ffmpeg", "ffmpeg");
    let ffprobe = tim_cong_cu("ffprobe", "ffmpeg");
    let yt_dlp = tim_cong_cu("yt-dlp", "yt_dlp");
    let aria2c = tim_cong_cu("aria2c", "aria2");

    TrangThaiCongCu {
        ffmpeg: ffmpeg.is_some(),
        ffprobe: ffprobe.is_some(),
        yt_dlp: yt_dlp.is_some(),
        aria2c: aria2c.is_some(),
        duong_dan_ffmpeg: ffmpeg.map(|p| p.to_string_lossy().to_string()),
        duong_dan_ffprobe: ffprobe.map(|p| p.to_string_lossy().to_string()),
        duong_dan_yt_dlp: yt_dlp.map(|p| p.to_string_lossy().to_string()),
        duong_dan_aria2c: aria2c.map(|p| p.to_string_lossy().to_string()),
    }
}
