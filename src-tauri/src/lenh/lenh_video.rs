use serde_json::Value;

use crate::video::ffmpeg;

#[tauri::command]
pub async fn lay_thong_tin_video(duong_dan: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || ffmpeg::lay_thong_tin_video(&duong_dan))
        .await
        .map_err(|loi| format!("Tac vu ffprobe bi dung dot ngot: {loi}"))?
}
