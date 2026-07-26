use tauri::{AppHandle, Emitter};

use crate::cong_viec::{hang_doi::HangDoiCongViec, mo_hinh::TrangThaiCongViec};

use super::mo_hinh::TienTrinhTaiVideo;

pub const SU_KIEN_TIEN_TRINH: &str = "tai-video://tien-trinh";

#[allow(clippy::too_many_arguments)]
pub fn phat_tien_trinh(
    app: &AppHandle,
    hang_doi: &HangDoiCongViec,
    ma_cong_viec: &str,
    giai_doan: &str,
    phan_tram: f64,
    toc_do: Option<String>,
    thoi_gian_con_lai: Option<String>,
    thong_bao: String,
    duong_dan_tep: Option<String>,
) {
    let trang_thai = if phan_tram >= 100.0 {
        TrangThaiCongViec::HoanTat
    } else {
        TrangThaiCongViec::DangXuLy
    };

    let _ = hang_doi.cap_nhat(
        ma_cong_viec,
        trang_thai,
        phan_tram.round().clamp(0.0, 100.0) as u8,
        thong_bao.clone(),
    );

    let _ = app.emit(
        SU_KIEN_TIEN_TRINH,
        TienTrinhTaiVideo {
            ma_cong_viec: ma_cong_viec.to_string(),
            giai_doan: giai_doan.to_string(),
            phan_tram,
            toc_do,
            thoi_gian_con_lai,
            thong_bao,
            duong_dan_tep,
        },
    );
}

pub fn bao_loi<T>(
    app: &AppHandle,
    hang_doi: &HangDoiCongViec,
    ma_cong_viec: &str,
    loi: &str,
) -> Result<T, String> {
    let _ = hang_doi.cap_nhat(ma_cong_viec, TrangThaiCongViec::Loi, 0, loi);
    let _ = app.emit(
        SU_KIEN_TIEN_TRINH,
        TienTrinhTaiVideo {
            ma_cong_viec: ma_cong_viec.to_string(),
            giai_doan: "loi".to_string(),
            phan_tram: 0.0,
            toc_do: None,
            thoi_gian_con_lai: None,
            thong_bao: loi.to_string(),
            duong_dan_tep: None,
        },
    );
    Err(loi.to_string())
}
