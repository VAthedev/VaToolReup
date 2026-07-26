use chrono::Utc;
use tauri::State;
use uuid::Uuid;

use crate::cong_viec::{
    hang_doi::HangDoiCongViec,
    mo_hinh::{CongViec, TrangThaiCongViec},
};

#[tauri::command]
pub fn tao_cong_viec(
    ten: String,
    loai: String,
    hang_doi: State<'_, HangDoiCongViec>,
) -> Result<CongViec, String> {
    let cong_viec = CongViec {
        id: Uuid::new_v4().to_string(),
        ten,
        loai,
        trang_thai: TrangThaiCongViec::Cho,
        tien_trinh: 0,
        thong_bao: "Dang cho xu ly".to_string(),
        tao_luc: Utc::now(),
    };

    let mut danh_sach = hang_doi
        .danh_sach
        .lock()
        .map_err(|_| "Khong the khoa hang doi cong viec".to_string())?;
    danh_sach.insert(0, cong_viec.clone());
    Ok(cong_viec)
}

#[tauri::command]
pub fn danh_sach_cong_viec(hang_doi: State<'_, HangDoiCongViec>) -> Result<Vec<CongViec>, String> {
    let danh_sach = hang_doi
        .danh_sach
        .lock()
        .map_err(|_| "Khong the doc hang doi cong viec".to_string())?;
    Ok(danh_sach.clone())
}

#[tauri::command]
pub fn cap_nhat_cong_viec(
    id: String,
    trang_thai: TrangThaiCongViec,
    tien_trinh: u8,
    thong_bao: String,
    hang_doi: State<'_, HangDoiCongViec>,
) -> Result<CongViec, String> {
    hang_doi.cap_nhat(&id, trang_thai, tien_trinh, thong_bao)
}
