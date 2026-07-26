use std::{
    env,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use reqwest::blocking::{Client, Response};
use reqwest::header::{CONTENT_LENGTH, CONTENT_TYPE, REFERER, USER_AGENT};
use serde::Deserialize;
use tauri::AppHandle;

use crate::cong_viec::hang_doi::HangDoiCongViec;

use super::{
    mo_hinh::{KetQuaTaiVideo, NenTangVideo, YeuCauTaiVideo},
    nen_tang::trich_xuat_url,
    tien_trinh::phat_tien_trinh,
};

const API_MAC_DINH: &str = "http://127.0.0.1:8766";
const USER_AGENT_TRINH_DUYET: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/150.0 Safari/537.36";

#[derive(Debug, Deserialize)]
struct PhanHoiApi {
    code: i32,
    data: Option<DuLieuVideo>,
    message: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DuLieuVideo {
    #[serde(default)]
    aweme_id: String,
    item_title: Option<String>,
    desc: Option<String>,
    video: VideoApi,
}

#[derive(Debug, Deserialize)]
struct VideoApi {
    #[serde(default)]
    bit_rate: Vec<BienTheVideo>,
}

#[derive(Debug, Clone, Deserialize)]
struct BienTheVideo {
    #[serde(default)]
    bit_rate: u64,
    #[serde(default)]
    format: String,
    #[serde(default)]
    gear_name: String,
    #[serde(default)]
    is_h265: i32,
    play_addr: DiaChiPhat,
}

#[derive(Debug, Clone, Deserialize)]
struct DiaChiPhat {
    #[serde(default)]
    data_size: u64,
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
    #[serde(default)]
    url_list: Vec<String>,
}

pub fn tai_video(
    app: AppHandle,
    hang_doi: HangDoiCongViec,
    yeu_cau: YeuCauTaiVideo,
) -> Result<KetQuaTaiVideo, String> {
    let url = trich_xuat_url(&yeu_cau.url)?;
    let thu_muc_luu = PathBuf::from(yeu_cau.thu_muc_luu.trim());

    if yeu_cau.thu_muc_luu.trim().is_empty() {
        return Err("Chua chon thu muc luu video".to_string());
    }
    fs::create_dir_all(&thu_muc_luu)
        .map_err(|loi| format!("Khong the tao/ghi vao thu muc luu: {loi}"))?;

    phat_tien_trinh(
        &app,
        &hang_doi,
        &yeu_cau.ma_cong_viec,
        "ket_noi_api",
        2.0,
        None,
        None,
        "Dang ket noi Douyin API de tim nguon MP4 cao nhat".to_string(),
        None,
    );

    let may_khach = Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(45))
        .user_agent(USER_AGENT_TRINH_DUYET)
        .build()
        .map_err(|loi| format!("Khong the khoi tao ket noi Douyin API: {loi}"))?;

    let api_goc = env::var("Va Tool Reup_DOUYIN_API")
        .unwrap_or_else(|_| API_MAC_DINH.to_string())
        .trim_end_matches('/')
        .to_string();
    let dia_chi_api = format!("{api_goc}/api/hybrid/video_data");

    let phan_hoi = may_khach
        .get(&dia_chi_api)
        .query(&[("url", url.as_str()), ("minimal", "false")])
        .send()
        .map_err(|loi| {
            format!(
                "Khong ket noi duoc Douyin API tai {api_goc}. Hay mo backend truoc khi tai. Chi tiet: {loi}"
            )
        })?;

    let ma_trang_thai = phan_hoi.status();
    let noi_dung = phan_hoi
        .text()
        .map_err(|loi| format!("Khong doc duoc phan hoi Douyin API: {loi}"))?;

    if !ma_trang_thai.is_success() {
        return Err(format!(
            "Douyin API tra ve HTTP {}: {}",
            ma_trang_thai.as_u16(),
            rut_gon_van_ban(&noi_dung, 500)
        ));
    }

    let phan_hoi_api: PhanHoiApi = serde_json::from_str(&noi_dung)
        .map_err(|loi| format!("Douyin API tra ve JSON khong hop le: {loi}"))?;

    if phan_hoi_api.code != 200 {
        return Err(format!(
            "Douyin API khong lay duoc du lieu video: {}",
            phan_hoi_api
                .message
                .unwrap_or_else(|| format!("ma loi {}", phan_hoi_api.code))
        ));
    }

    let du_lieu = phan_hoi_api
        .data
        .ok_or_else(|| "Douyin API khong tra ve data video".to_string())?;

    let bien_the = chon_bien_the_tot_nhat(&du_lieu.video.bit_rate)
        .ok_or_else(|| "Douyin API khong tra ve MP4 co the tai".to_string())?;
    let url_tai = bien_the
        .play_addr
        .url_list
        .first()
        .cloned()
        .ok_or_else(|| "Bien the MP4 cao nhat khong co URL CDN".to_string())?;

    let tieu_de_goc = du_lieu
        .item_title
        .as_deref()
        .filter(|gia_tri| !gia_tri.trim().is_empty())
        .or_else(|| du_lieu.desc.as_deref())
        .unwrap_or("Video Douyin");
    let tieu_de_sach = lam_sach_ten_tep(tieu_de_goc);
    let ma_video = if du_lieu.aweme_id.trim().is_empty() {
        "douyin"
    } else {
        du_lieu.aweme_id.trim()
    };
    let ten_tep = format!(
        "{} [{}] {}x{}.mp4",
        tieu_de_sach, ma_video, bien_the.play_addr.width, bien_the.play_addr.height
    );
    let duong_dan_dich = tao_duong_dan_khong_trung(&thu_muc_luu, &ten_tep);
    let duong_dan_tam = duong_dan_dich.with_extension("mp4.part");

    phat_tien_trinh(
        &app,
        &hang_doi,
        &yeu_cau.ma_cong_viec,
        "tai_truc_tiep",
        5.0,
        None,
        None,
        format!(
            "Da tim thay {} {}x{} - dang tai MP4 truc tiep",
            if bien_the.gear_name.is_empty() {
                "nguon"
            } else {
                bien_the.gear_name.as_str()
            },
            bien_the.play_addr.width,
            bien_the.play_addr.height
        ),
        None,
    );

    let may_tai = Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(60 * 30))
        .user_agent(USER_AGENT_TRINH_DUYET)
        .build()
        .map_err(|loi| format!("Khong the khoi tao bo tai CDN: {loi}"))?;

    let phan_hoi_tai = may_tai
        .get(&url_tai)
        .header(REFERER, "https://www.douyin.com/")
        .send()
        .map_err(|loi| format!("Khong tai duoc MP4 tu CDN Douyin: {loi}"))?;

    tai_phan_hoi_vao_tep(
        phan_hoi_tai,
        &duong_dan_tam,
        &duong_dan_dich,
        bien_the.play_addr.data_size,
        &app,
        &hang_doi,
        &yeu_cau.ma_cong_viec,
    )?;

    let duong_dan_chuoi = duong_dan_dich.to_string_lossy().to_string();
    phat_tien_trinh(
        &app,
        &hang_doi,
        &yeu_cau.ma_cong_viec,
        "hoan_tat",
        100.0,
        None,
        None,
        format!(
            "Da tai MP4 Douyin {}x{} truc tiep, khong ma hoa lai",
            bien_the.play_addr.width, bien_the.play_addr.height
        ),
        Some(duong_dan_chuoi.clone()),
    );

    Ok(KetQuaTaiVideo {
        thanh_cong: true,
        nen_tang: NenTangVideo::Douyin,
        tieu_de: tieu_de_goc.to_string(),
        duong_dan_tep: duong_dan_chuoi,
        dinh_dang: "mp4".to_string(),
        thong_bao: format!(
            "Tai truc tiep tu Douyin API: {}x{}, video bitrate {} bps",
            bien_the.play_addr.width, bien_the.play_addr.height, bien_the.bit_rate
        ),
        nguon_tai: Some("douyin_api".to_string()),
        do_phan_giai: Some(format!(
            "{}x{}",
            bien_the.play_addr.width, bien_the.play_addr.height
        )),
        bitrate: Some(bien_the.bit_rate),
    })
}

fn chon_bien_the_tot_nhat(danh_sach: &[BienTheVideo]) -> Option<BienTheVideo> {
    let mut h264: Vec<BienTheVideo> = danh_sach
        .iter()
        .filter(|item| {
            item.format.eq_ignore_ascii_case("mp4")
                && item.is_h265 == 0
                && !item.play_addr.url_list.is_empty()
                && item.play_addr.width > 0
                && item.play_addr.height > 0
        })
        .cloned()
        .collect();

    sap_xep_bien_the(&mut h264);
    if let Some(tot_nhat) = h264.into_iter().next() {
        return Some(tot_nhat);
    }

    let mut mp4: Vec<BienTheVideo> = danh_sach
        .iter()
        .filter(|item| {
            item.format.eq_ignore_ascii_case("mp4")
                && !item.play_addr.url_list.is_empty()
                && item.play_addr.width > 0
                && item.play_addr.height > 0
        })
        .cloned()
        .collect();
    sap_xep_bien_the(&mut mp4);
    mp4.into_iter().next()
}

fn sap_xep_bien_the(danh_sach: &mut [BienTheVideo]) {
    danh_sach.sort_by(|a, b| {
        let pixel_a = u64::from(a.play_addr.width) * u64::from(a.play_addr.height);
        let pixel_b = u64::from(b.play_addr.width) * u64::from(b.play_addr.height);
        pixel_b
            .cmp(&pixel_a)
            .then_with(|| b.bit_rate.cmp(&a.bit_rate))
            .then_with(|| b.play_addr.data_size.cmp(&a.play_addr.data_size))
    });
}

#[allow(clippy::too_many_arguments)]
fn tai_phan_hoi_vao_tep(
    mut phan_hoi: Response,
    duong_dan_tam: &Path,
    duong_dan_dich: &Path,
    dung_luong_tu_api: u64,
    app: &AppHandle,
    hang_doi: &HangDoiCongViec,
    ma_cong_viec: &str,
) -> Result<(), String> {
    if !phan_hoi.status().is_success() {
        let ma = phan_hoi.status().as_u16();
        let noi_dung = phan_hoi.text().unwrap_or_default();
        return Err(format!(
            "CDN Douyin tra ve HTTP {ma}: {}",
            rut_gon_van_ban(&noi_dung, 300)
        ));
    }

    let kieu_noi_dung = phan_hoi
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|gia_tri| gia_tri.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if kieu_noi_dung.contains("application/json") || kieu_noi_dung.contains("text/") {
        let noi_dung = phan_hoi.text().unwrap_or_default();
        return Err(format!(
            "CDN khong tra ve video: {}",
            rut_gon_van_ban(&noi_dung, 400)
        ));
    }

    let tong_dung_luong = phan_hoi
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|gia_tri| gia_tri.to_str().ok())
        .and_then(|gia_tri| gia_tri.parse::<u64>().ok())
        .filter(|gia_tri| *gia_tri > 0)
        .or_else(|| (dung_luong_tu_api > 0).then_some(dung_luong_tu_api));

    let mut tep =
        File::create(duong_dan_tam).map_err(|loi| format!("Khong tao duoc tep tam: {loi}"))?;
    let mut bo_dem = vec![0_u8; 256 * 1024];
    let mut da_tai = 0_u64;
    let bat_dau = Instant::now();
    let mut lan_cap_nhat = Instant::now();

    loop {
        let so_byte = phan_hoi
            .read(&mut bo_dem)
            .map_err(|loi| format!("Loi khi doc du lieu CDN: {loi}"))?;
        if so_byte == 0 {
            break;
        }
        tep.write_all(&bo_dem[..so_byte])
            .map_err(|loi| format!("Loi khi ghi video xuong dia: {loi}"))?;
        da_tai = da_tai.saturating_add(so_byte as u64);

        if lan_cap_nhat.elapsed() >= Duration::from_millis(250) {
            let giay = bat_dau.elapsed().as_secs_f64().max(0.001);
            let toc_do_byte = da_tai as f64 / giay;
            let phan_tram = tong_dung_luong
                .map(|tong| (da_tai as f64 / tong as f64 * 90.0 + 5.0).clamp(5.0, 95.0))
                .unwrap_or(30.0);
            let thoi_gian_con_lai = tong_dung_luong.and_then(|tong| {
                if toc_do_byte <= 0.0 || da_tai >= tong {
                    None
                } else {
                    Some(dinh_dang_thoi_gian(
                        ((tong - da_tai) as f64 / toc_do_byte).ceil() as u64,
                    ))
                }
            });

            phat_tien_trinh(
                app,
                hang_doi,
                ma_cong_viec,
                "tai_truc_tiep",
                phan_tram,
                Some(dinh_dang_toc_do(toc_do_byte)),
                thoi_gian_con_lai,
                format!(
                    "Dang tai MP4 1080p truc tiep: {} / {}",
                    dinh_dang_dung_luong(da_tai),
                    tong_dung_luong
                        .map(dinh_dang_dung_luong)
                        .unwrap_or_else(|| "khong ro".to_string())
                ),
                None,
            );
            lan_cap_nhat = Instant::now();
        }
    }

    tep.flush()
        .map_err(|loi| format!("Khong the hoan tat ghi tep: {loi}"))?;
    drop(tep);

    let dung_luong_thuc = fs::metadata(duong_dan_tam)
        .map_err(|loi| format!("Khong doc duoc tep vua tai: {loi}"))?
        .len();
    if dung_luong_thuc < 1024 * 1024 {
        let _ = fs::remove_file(duong_dan_tam);
        return Err(format!(
            "Tep CDN qua nho ({}), co the la phan hoi loi chu khong phai video",
            dinh_dang_dung_luong(dung_luong_thuc)
        ));
    }

    if let Some(tong) = tong_dung_luong {
        let sai_so = tong.abs_diff(dung_luong_thuc);
        if sai_so > 1024 * 1024 {
            let _ = fs::remove_file(duong_dan_tam);
            return Err(format!(
                "Video tai chua du: du kien {}, thuc te {}",
                dinh_dang_dung_luong(tong),
                dinh_dang_dung_luong(dung_luong_thuc)
            ));
        }
    }

    if duong_dan_dich.exists() {
        fs::remove_file(duong_dan_dich).map_err(|loi| format!("Khong the ghi de tep cu: {loi}"))?;
    }
    fs::rename(duong_dan_tam, duong_dan_dich)
        .map_err(|loi| format!("Khong the doi ten tep sau khi tai: {loi}"))?;
    Ok(())
}

fn tao_duong_dan_khong_trung(thu_muc: &Path, ten_tep: &str) -> PathBuf {
    let duong_dan = thu_muc.join(ten_tep);
    if !duong_dan.exists() {
        return duong_dan;
    }

    let than = Path::new(ten_tep)
        .file_stem()
        .and_then(|gia_tri| gia_tri.to_str())
        .unwrap_or("video");
    let mo_rong = Path::new(ten_tep)
        .extension()
        .and_then(|gia_tri| gia_tri.to_str())
        .unwrap_or("mp4");
    let moc = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    thu_muc.join(format!("{than} [{moc}].{mo_rong}"))
}

fn lam_sach_ten_tep(ten: &str) -> String {
    let mut ket_qua = String::with_capacity(ten.len());
    for ky_tu in ten.chars() {
        if matches!(ky_tu, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            || ky_tu.is_control()
        {
            ket_qua.push('_');
        } else {
            ket_qua.push(ky_tu);
        }
    }
    let ket_qua = ket_qua
        .trim()
        .trim_end_matches(|ky_tu| ky_tu == '.' || ky_tu == ' ');
    let ket_qua = if ket_qua.is_empty() {
        "Video Douyin"
    } else {
        ket_qua
    };
    ket_qua.chars().take(100).collect()
}

fn dinh_dang_toc_do(byte_moi_giay: f64) -> String {
    format!("{}/s", dinh_dang_dung_luong(byte_moi_giay.max(0.0) as u64))
}

fn dinh_dang_dung_luong(byte: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let gia_tri = byte as f64;
    if gia_tri >= GB {
        format!("{:.2} GB", gia_tri / GB)
    } else if gia_tri >= MB {
        format!("{:.2} MB", gia_tri / MB)
    } else if gia_tri >= KB {
        format!("{:.1} KB", gia_tri / KB)
    } else {
        format!("{byte} B")
    }
}

fn dinh_dang_thoi_gian(giay: u64) -> String {
    let phut = giay / 60;
    let giay_con_lai = giay % 60;
    if phut > 0 {
        format!("{phut:02}:{giay_con_lai:02}")
    } else {
        format!("00:{giay_con_lai:02}")
    }
}

fn rut_gon_van_ban(noi_dung: &str, gioi_han: usize) -> String {
    let noi_dung = noi_dung.trim();
    if noi_dung.chars().count() <= gioi_han {
        noi_dung.to_string()
    } else {
        format!("{}...", noi_dung.chars().take(gioi_han).collect::<String>())
    }
}
