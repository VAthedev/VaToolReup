use std::sync::{Arc, Mutex};

use super::mo_hinh::{CongViec, TrangThaiCongViec};

#[derive(Clone, Default)]
pub struct HangDoiCongViec {
    pub danh_sach: Arc<Mutex<Vec<CongViec>>>,
}

impl HangDoiCongViec {
    pub fn cap_nhat(
        &self,
        id: &str,
        trang_thai: TrangThaiCongViec,
        tien_trinh: u8,
        thong_bao: impl Into<String>,
    ) -> Result<CongViec, String> {
        let mut danh_sach = self
            .danh_sach
            .lock()
            .map_err(|_| "Khong the cap nhat hang doi cong viec".to_string())?;

        let cong_viec = danh_sach
            .iter_mut()
            .find(|item| item.id == id)
            .ok_or_else(|| "Khong tim thay cong viec".to_string())?;

        cong_viec.trang_thai = trang_thai;
        cong_viec.tien_trinh = tien_trinh.min(100);
        cong_viec.thong_bao = thong_bao.into();
        Ok(cong_viec.clone())
    }
}
