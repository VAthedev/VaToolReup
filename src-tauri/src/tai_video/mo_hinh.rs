use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NenTangVideo {
    Douyin,
    Bilibili,
}

impl NenTangVideo {
    pub fn ten_hien_thi(self) -> &'static str {
        match self {
            Self::Douyin => "Douyin",
            Self::Bilibili => "Bilibili",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum KieuCookie {
    #[default]
    Khong,
    TrinhDuyet,
    Tep,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CauHinhCookie {
    pub kieu: KieuCookie,
    pub trinh_duyet: Option<String>,
    pub duong_dan_tep: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YeuCauTaiVideo {
    pub url: String,
    pub thu_muc_luu: String,
    pub ma_cong_viec: String,
    pub cookie: Option<CauHinhCookie>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KetQuaTaiVideo {
    pub thanh_cong: bool,
    pub nen_tang: NenTangVideo,
    pub tieu_de: String,
    pub duong_dan_tep: String,
    pub dinh_dang: String,
    pub thong_bao: String,
    pub nguon_tai: Option<String>,
    pub do_phan_giai: Option<String>,
    pub bitrate: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TienTrinhTaiVideo {
    pub ma_cong_viec: String,
    pub giai_doan: String,
    pub phan_tram: f64,
    pub toc_do: Option<String>,
    pub thoi_gian_con_lai: Option<String>,
    pub thong_bao: String,
    pub duong_dan_tep: Option<String>,
}
