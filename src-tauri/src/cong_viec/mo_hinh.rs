use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrangThaiCongViec {
    Cho,
    DangXuLy,
    HoanTat,
    Loi,
    DaHuy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CongViec {
    pub id: String,
    pub ten: String,
    pub loai: String,
    pub trang_thai: TrangThaiCongViec,
    pub tien_trinh: u8,
    pub thong_bao: String,
    pub tao_luc: DateTime<Utc>,
}
