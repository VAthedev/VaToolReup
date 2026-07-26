use std::{path::Path, process::Command};

use serde_json::Value;

use crate::he_thong::tim_cong_cu::tim_cong_cu;

pub fn lay_thong_tin_video(duong_dan: &str) -> Result<Value, String> {
    if !Path::new(duong_dan).exists() {
        return Err("Tep video khong ton tai".to_string());
    }

    let ffprobe =
        tim_cong_cu("ffprobe", "ffmpeg").ok_or_else(|| "Chua tim thay ffprobe".to_string())?;

    let ket_qua = Command::new(ffprobe)
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=filename,duration,size,bit_rate:stream=index,codec_name,codec_type,width,height,r_frame_rate,sample_rate,channels",
            "-of",
            "json",
            duong_dan,
        ])
        .output()
        .map_err(|loi| format!("Khong the chay ffprobe: {loi}"))?;

    if !ket_qua.status.success() {
        return Err(String::from_utf8_lossy(&ket_qua.stderr).to_string());
    }

    serde_json::from_slice(&ket_qua.stdout)
        .map_err(|loi| format!("Khong the doc JSON tu ffprobe: {loi}"))
}
