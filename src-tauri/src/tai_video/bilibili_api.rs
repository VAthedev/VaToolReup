use std::{
    env,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use reqwest::blocking::{Client, Response};
use reqwest::header::{CONTENT_LENGTH, CONTENT_TYPE, REFERER};
use serde::{de::DeserializeOwned, Deserialize};
use tauri::AppHandle;

use crate::cong_viec::hang_doi::HangDoiCongViec;

use super::{
    mo_hinh::{KetQuaTaiVideo, NenTangVideo, YeuCauTaiVideo},
    nen_tang::trich_xuat_url,
    tien_trinh::phat_tien_trinh,
};

const API_MAC_DINH: &str = "http://127.0.0.1:8766";

const USER_AGENT_TRINH_DUYET: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
     AppleWebKit/537.36 (KHTML, like Gecko) \
     Chrome/150.0 Safari/537.36";

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Deserialize)]
struct PhanHoiApiNgoai<T> {
    code: i32,
    data: Option<T>,
    message: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PhanHoiBilibili<T> {
    code: i32,
    message: Option<String>,
    data: Option<T>,
}

#[derive(Debug, Deserialize)]
struct ThongTinVideo {
    #[serde(default)]
    title: String,

    #[serde(default)]
    bvid: String,

    #[serde(default)]
    pages: Vec<TrangVideo>,
}

#[derive(Debug, Deserialize)]
struct TrangVideo {
    cid: u64,

    #[serde(default)]
    page: u32,

    #[serde(default)]
    part: String,
}

#[derive(Debug, Deserialize)]
struct DuLieuPhat {
    dash: Option<DashBilibili>,
}

#[derive(Debug, Deserialize)]
struct DashBilibili {
    #[serde(default)]
    video: Vec<LuongVideo>,

    #[serde(default)]
    audio: Vec<LuongAudio>,
}

#[derive(Debug, Clone, Deserialize)]
struct LuongVideo {
    #[serde(default)]
    id: u32,

    #[serde(default)]
    width: u32,

    #[serde(default)]
    height: u32,

    #[serde(default)]
    bandwidth: u64,

    #[serde(default)]
    codecs: String,

    #[serde(default)]
    base_url: String,

    #[serde(default)]
    backup_url: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct LuongAudio {
    #[serde(default)]
    id: u32,

    #[serde(default)]
    bandwidth: u64,

    #[serde(default)]
    codecs: String,

    #[serde(default)]
    base_url: String,

    #[serde(default)]
    backup_url: Vec<String>,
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

    fs::create_dir_all(&thu_muc_luu).map_err(|loi| format!("Khong the tao thu muc luu: {loi}"))?;

    phat_tien_trinh(
        &app,
        &hang_doi,
        &yeu_cau.ma_cong_viec,
        "ket_noi_api",
        2.0,
        None,
        None,
        "Dang ket noi Bilibili API".to_string(),
        None,
    );

    let may_khach = Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(60))
        .user_agent(USER_AGENT_TRINH_DUYET)
        .build()
        .map_err(|loi| format!("Khong the khoi tao ket noi Bilibili API: {loi}"))?;

    let bvid = lay_bvid(&may_khach, &url)?;

    let api_goc = env::var("VA_TOOL_REUP_API")
        .unwrap_or_else(|_| API_MAC_DINH.to_string())
        .trim_end_matches('/')
        .to_string();

    let dia_chi_thong_tin = format!("{api_goc}/api/bilibili/web/fetch_one_video");

    let phan_hoi_thong_tin = may_khach
        .get(&dia_chi_thong_tin)
        .query(&[("bv_id", bvid.as_str())])
        .send()
        .map_err(|loi| format!("Khong ket noi duoc API thong tin Bilibili: {loi}"))?;

    let phan_hoi_thong_tin: PhanHoiApiNgoai<PhanHoiBilibili<ThongTinVideo>> =
        doc_json(phan_hoi_thong_tin, "API thong tin Bilibili")?;

    let thong_tin = lay_du_lieu_bilibili(phan_hoi_thong_tin, "thong tin video")?;

    let trang_dau = thong_tin
        .pages
        .first()
        .ok_or_else(|| "Bilibili API khong tra ve CID cua video".to_string())?;

    let cid = trang_dau.cid.to_string();

    phat_tien_trinh(
        &app,
        &hang_doi,
        &yeu_cau.ma_cong_viec,
        "phan_tich",
        5.0,
        None,
        None,
        "Dang tim luong video Bilibili 1080p".to_string(),
        None,
    );

    let dia_chi_luong_phat = format!("{api_goc}/api/bilibili/web/fetch_video_playurl");

    let phan_hoi_luong_phat = may_khach
        .get(&dia_chi_luong_phat)
        .query(&[("bv_id", bvid.as_str()), ("cid", cid.as_str())])
        .send()
        .map_err(|loi| format!("Khong lay duoc luong phat Bilibili: {loi}"))?;

    let phan_hoi_luong_phat: PhanHoiApiNgoai<PhanHoiBilibili<DuLieuPhat>> =
        doc_json(phan_hoi_luong_phat, "API luong phat Bilibili")?;

    let du_lieu_phat = lay_du_lieu_bilibili(phan_hoi_luong_phat, "luong phat video")?;

    let dash = du_lieu_phat
        .dash
        .ok_or_else(|| "Bilibili API khong tra ve du lieu DASH".to_string())?;

    let luong_video = chon_luong_video(&dash.video)
        .ok_or_else(|| "Khong tim thay luong video Bilibili co the tai".to_string())?;

    let luong_audio = chon_luong_audio(&dash.audio)
        .ok_or_else(|| "Khong tim thay luong audio Bilibili co the tai".to_string())?;

    let tieu_de_goc = if thong_tin.title.trim().is_empty() {
        if trang_dau.part.trim().is_empty() {
            "Video Bilibili".to_string()
        } else {
            trang_dau.part.clone()
        }
    } else {
        thong_tin.title.clone()
    };

    let tieu_de_sach = lam_sach_ten_tep(&tieu_de_goc);

    let bvid_tep = if thong_tin.bvid.trim().is_empty() {
        bvid.as_str()
    } else {
        thong_tin.bvid.trim()
    };

    let ten_tep = format!(
        "{} [{}] {}x{}.mp4",
        tieu_de_sach, bvid_tep, luong_video.width, luong_video.height,
    );

    let duong_dan_dich = tao_duong_dan_khong_trung(&thu_muc_luu, &ten_tep);

    let moc = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();

    let tep_video_tam = thu_muc_luu.join(format!(".va_tool_{bvid_tep}_{moc}_video.m4s"));

    let tep_audio_tam = thu_muc_luu.join(format!(".va_tool_{bvid_tep}_{moc}_audio.m4s"));

    let tep_ghep_tam = thu_muc_luu.join(format!(".va_tool_{bvid_tep}_{moc}_ghep.mp4"));

    let may_tai = Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(60 * 60))
        .user_agent(USER_AGENT_TRINH_DUYET)
        .build()
        .map_err(|loi| format!("Khong the khoi tao bo tai Bilibili: {loi}"))?;

    let referer = format!("https://www.bilibili.com/video/{bvid}/");

    let mut danh_sach_url_video = vec![luong_video.base_url.clone()];

    danh_sach_url_video.extend(luong_video.backup_url.clone());

    let mut danh_sach_url_audio = vec![luong_audio.base_url.clone()];

    danh_sach_url_audio.extend(luong_audio.backup_url.clone());

    let ket_qua = (|| -> Result<KetQuaTaiVideo, String> {
        phat_tien_trinh(
            &app,
            &hang_doi,
            &yeu_cau.ma_cong_viec,
            "tai_video",
            8.0,
            None,
            None,
            format!(
                "Dang tai video Bilibili {}x{} {}",
                luong_video.width, luong_video.height, luong_video.codecs,
            ),
            None,
        );

        tai_luong_vao_tep(
            &may_tai,
            &danh_sach_url_video,
            &referer,
            &tep_video_tam,
            &app,
            &hang_doi,
            &yeu_cau.ma_cong_viec,
            8.0,
            65.0,
            "video",
        )?;

        phat_tien_trinh(
            &app,
            &hang_doi,
            &yeu_cau.ma_cong_viec,
            "tai_audio",
            66.0,
            None,
            None,
            format!("Dang tai audio Bilibili {} bps", luong_audio.bandwidth,),
            None,
        );

        tai_luong_vao_tep(
            &may_tai,
            &danh_sach_url_audio,
            &referer,
            &tep_audio_tam,
            &app,
            &hang_doi,
            &yeu_cau.ma_cong_viec,
            66.0,
            84.0,
            "audio",
        )?;

        phat_tien_trinh(
            &app,
            &hang_doi,
            &yeu_cau.ma_cong_viec,
            "ghep",
            88.0,
            None,
            None,
            "Dang ghep video va audio bang FFmpeg, khong ma hoa lai".to_string(),
            None,
        );

        ghep_video_audio(&tep_video_tam, &tep_audio_tam, &tep_ghep_tam)?;

        if duong_dan_dich.exists() {
            fs::remove_file(&duong_dan_dich)
                .map_err(|loi| format!("Khong the xoa tep cu: {loi}"))?;
        }

        fs::rename(&tep_ghep_tam, &duong_dan_dich)
            .map_err(|loi| format!("Khong the doi ten video sau khi ghep: {loi}"))?;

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
                "Da tai Bilibili {}x{} bang API truc tiep",
                luong_video.width, luong_video.height,
            ),
            Some(duong_dan_chuoi.clone()),
        );

        Ok(KetQuaTaiVideo {
            thanh_cong: true,
            nen_tang: NenTangVideo::Bilibili,
            tieu_de: tieu_de_goc,
            duong_dan_tep: duong_dan_chuoi,
            dinh_dang: "mp4".to_string(),
            thong_bao: format!(
                "Tai bang Bilibili API: {}x{}, video {} bps, audio {} bps",
                luong_video.width, luong_video.height, luong_video.bandwidth, luong_audio.bandwidth,
            ),
            nguon_tai: Some("bilibili_api".to_string()),
            do_phan_giai: Some(format!("{}x{}", luong_video.width, luong_video.height,)),
            bitrate: Some(luong_video.bandwidth.saturating_add(luong_audio.bandwidth)),
        })
    })();

    let _ = fs::remove_file(&tep_video_tam);
    let _ = fs::remove_file(&tep_audio_tam);

    if ket_qua.is_err() {
        let _ = fs::remove_file(&tep_ghep_tam);
    }

    ket_qua
}

fn doc_json<T>(phan_hoi: Response, ten_api: &str) -> Result<T, String>
where
    T: DeserializeOwned,
{
    let trang_thai = phan_hoi.status();

    let noi_dung = phan_hoi
        .text()
        .map_err(|loi| format!("Khong doc duoc {ten_api}: {loi}"))?;

    if !trang_thai.is_success() {
        return Err(format!(
            "{ten_api} tra ve HTTP {}: {}",
            trang_thai.as_u16(),
            rut_gon_van_ban(&noi_dung, 500),
        ));
    }

    serde_json::from_str(&noi_dung).map_err(|loi| {
        format!(
            "{ten_api} tra ve JSON khong hop le: {loi}. Noi dung: {}",
            rut_gon_van_ban(&noi_dung, 400),
        )
    })
}

fn lay_du_lieu_bilibili<T>(
    phan_hoi: PhanHoiApiNgoai<PhanHoiBilibili<T>>,
    ten_du_lieu: &str,
) -> Result<T, String> {
    if phan_hoi.code != 200 {
        return Err(format!(
            "API ngoai khong lay duoc {ten_du_lieu}: {}",
            phan_hoi
                .message
                .unwrap_or_else(|| { format!("ma loi {}", phan_hoi.code) }),
        ));
    }

    let phan_hoi_bilibili = phan_hoi
        .data
        .ok_or_else(|| format!("API khong tra ve {ten_du_lieu}"))?;

    if phan_hoi_bilibili.code != 0 {
        return Err(format!(
            "Bilibili khong lay duoc {ten_du_lieu}: {}",
            phan_hoi_bilibili
                .message
                .unwrap_or_else(|| { format!("ma loi {}", phan_hoi_bilibili.code) }),
        ));
    }

    phan_hoi_bilibili
        .data
        .ok_or_else(|| format!("Bilibili khong tra ve data {ten_du_lieu}"))
}

fn lay_bvid(may_khach: &Client, url: &str) -> Result<String, String> {
    if let Some(bvid) = trich_bvid(url) {
        return Ok(bvid);
    }

    let phan_hoi = may_khach
        .get(url)
        .send()
        .map_err(|loi| format!("Khong mo duoc link Bilibili rut gon: {loi}"))?;

    let url_cuoi = phan_hoi.url().to_string();

    trich_bvid(&url_cuoi)
        .ok_or_else(|| format!("Khong tim thay BV ID trong link Bilibili: {url_cuoi}"))
}

fn trich_bvid(noi_dung: &str) -> Option<String> {
    for (vi_tri, _) in noi_dung.match_indices("BV") {
        let bvid: String = noi_dung[vi_tri..]
            .chars()
            .take_while(|ky_tu| ky_tu.is_ascii_alphanumeric())
            .take(20)
            .collect();

        if bvid.len() >= 10 {
            return Some(bvid);
        }
    }

    None
}

fn chon_luong_video(danh_sach: &[LuongVideo]) -> Option<LuongVideo> {
    let mut hop_le: Vec<LuongVideo> = danh_sach
        .iter()
        .filter(|luong| !luong.base_url.trim().is_empty() && luong.width > 0 && luong.height > 0)
        .cloned()
        .collect();

    hop_le.sort_by(|a, b| {
        b.height
            .cmp(&a.height)
            .then_with(|| b.width.cmp(&a.width))
            .then_with(|| la_h264(&b.codecs).cmp(&la_h264(&a.codecs)))
            .then_with(|| b.bandwidth.cmp(&a.bandwidth))
    });

    hop_le.into_iter().next()
}

fn chon_luong_audio(danh_sach: &[LuongAudio]) -> Option<LuongAudio> {
    let mut hop_le: Vec<LuongAudio> = danh_sach
        .iter()
        .filter(|luong| !luong.base_url.trim().is_empty())
        .cloned()
        .collect();

    hop_le.sort_by(|a, b| b.bandwidth.cmp(&a.bandwidth));

    hop_le.into_iter().next()
}

fn la_h264(codecs: &str) -> bool {
    codecs.to_ascii_lowercase().starts_with("avc1")
}

#[allow(clippy::too_many_arguments)]
fn tai_luong_vao_tep(
    may_tai: &Client,
    danh_sach_url: &[String],
    referer: &str,
    duong_dan: &Path,
    app: &AppHandle,
    hang_doi: &HangDoiCongViec,
    ma_cong_viec: &str,
    phan_tram_bat_dau: f64,
    phan_tram_ket_thuc: f64,
    ten_luong: &str,
) -> Result<u64, String> {
    let mut loi_cuoi = String::new();

    for url in danh_sach_url {
        if url.trim().is_empty() {
            continue;
        }

        let phan_hoi = may_tai
            .get(url)
            .header(REFERER, referer)
            .header("Origin", "https://www.bilibili.com")
            .send();

        let phan_hoi = match phan_hoi {
            Ok(gia_tri) => gia_tri,
            Err(loi) => {
                loi_cuoi = loi.to_string();
                continue;
            }
        };

        if !phan_hoi.status().is_success() {
            loi_cuoi = format!("HTTP {}", phan_hoi.status().as_u16(),);
            continue;
        }

        match ghi_phan_hoi_vao_tep(
            phan_hoi,
            duong_dan,
            app,
            hang_doi,
            ma_cong_viec,
            phan_tram_bat_dau,
            phan_tram_ket_thuc,
            ten_luong,
        ) {
            Ok(dung_luong) => return Ok(dung_luong),
            Err(loi) => {
                loi_cuoi = loi;
                let _ = fs::remove_file(duong_dan);
            }
        }
    }

    Err(format!(
        "Khong tai duoc luong {ten_luong} Bilibili: {loi_cuoi}"
    ))
}

#[allow(clippy::too_many_arguments)]
fn ghi_phan_hoi_vao_tep(
    mut phan_hoi: Response,
    duong_dan: &Path,
    app: &AppHandle,
    hang_doi: &HangDoiCongViec,
    ma_cong_viec: &str,
    phan_tram_bat_dau: f64,
    phan_tram_ket_thuc: f64,
    ten_luong: &str,
) -> Result<u64, String> {
    let kieu_noi_dung = phan_hoi
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|gia_tri| gia_tri.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if kieu_noi_dung.contains("application/json") || kieu_noi_dung.contains("text/") {
        let noi_dung = phan_hoi.text().unwrap_or_default();

        return Err(format!(
            "CDN tra ve van ban thay vi {ten_luong}: {}",
            rut_gon_van_ban(&noi_dung, 300),
        ));
    }

    let tong_dung_luong = phan_hoi
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|gia_tri| gia_tri.to_str().ok())
        .and_then(|gia_tri| gia_tri.parse::<u64>().ok())
        .filter(|gia_tri| *gia_tri > 0);

    let mut tep =
        File::create(duong_dan).map_err(|loi| format!("Khong tao duoc tep {ten_luong}: {loi}"))?;

    let mut bo_dem = vec![0_u8; 256 * 1024];
    let mut da_tai = 0_u64;
    let bat_dau = Instant::now();
    let mut lan_cap_nhat = Instant::now();

    loop {
        let so_byte = phan_hoi
            .read(&mut bo_dem)
            .map_err(|loi| format!("Loi doc luong {ten_luong}: {loi}"))?;

        if so_byte == 0 {
            break;
        }

        tep.write_all(&bo_dem[..so_byte])
            .map_err(|loi| format!("Loi ghi luong {ten_luong}: {loi}"))?;

        da_tai = da_tai.saturating_add(so_byte as u64);

        if lan_cap_nhat.elapsed() >= Duration::from_millis(300) {
            let ty_le = tong_dung_luong
                .map(|tong| da_tai as f64 / tong as f64)
                .unwrap_or(0.5)
                .clamp(0.0, 1.0);

            let phan_tram = phan_tram_bat_dau + (phan_tram_ket_thuc - phan_tram_bat_dau) * ty_le;

            let giay = bat_dau.elapsed().as_secs_f64().max(0.001);

            let toc_do = da_tai as f64 / giay;

            phat_tien_trinh(
                app,
                hang_doi,
                ma_cong_viec,
                "tai_bilibili",
                phan_tram,
                Some(dinh_dang_toc_do(toc_do)),
                None,
                format!(
                    "Dang tai {ten_luong}: {} / {}",
                    dinh_dang_dung_luong(da_tai),
                    tong_dung_luong
                        .map(dinh_dang_dung_luong)
                        .unwrap_or_else(|| { "khong ro".to_string() }),
                ),
                None,
            );

            lan_cap_nhat = Instant::now();
        }
    }

    tep.flush()
        .map_err(|loi| format!("Khong ghi xong {ten_luong}: {loi}"))?;

    let dung_luong = fs::metadata(duong_dan)
        .map_err(|loi| format!("Khong doc duoc tep {ten_luong}: {loi}"))?
        .len();

    if dung_luong < 1024 {
        return Err(format!("Luong {ten_luong} qua nho: {dung_luong} byte"));
    }

    Ok(dung_luong)
}

fn ghep_video_audio(tep_video: &Path, tep_audio: &Path, tep_dich: &Path) -> Result<(), String> {
    let ffmpeg = tim_ffmpeg();

    let mut lenh = Command::new(&ffmpeg);

    lenh.arg("-y")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-i")
        .arg(tep_video)
        .arg("-i")
        .arg(tep_audio)
        .arg("-map")
        .arg("0:v:0")
        .arg("-map")
        .arg("1:a:0")
        .arg("-c:v")
        .arg("copy")
        .arg("-c:a")
        .arg("copy")
        .arg("-movflags")
        .arg("+faststart")
        .arg(tep_dich);

    #[cfg(target_os = "windows")]
    {
        lenh.creation_flags(CREATE_NO_WINDOW);
    }

    let ket_qua = lenh
        .output()
        .map_err(|loi| format!("Khong chay duoc FFmpeg tai {}: {loi}", ffmpeg.display(),))?;

    if !ket_qua.status.success() {
        return Err(format!(
            "FFmpeg ghep Bilibili that bai: {}",
            rut_gon_van_ban(&String::from_utf8_lossy(&ket_qua.stderr,), 700,),
        ));
    }

    if !tep_dich.is_file() {
        return Err("FFmpeg khong tao ra tep ket qua".to_string());
    }

    Ok(())
}

fn tim_ffmpeg() -> PathBuf {
    if let Ok(duong_dan) = env::var("VA_TOOL_REUP_FFMPEG") {
        let duong_dan = PathBuf::from(duong_dan);

        if duong_dan.is_file() {
            return duong_dan;
        }
    }

    let goc_du_an = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");

    #[cfg(target_os = "windows")]
    let ten_ffmpeg = "ffmpeg.exe";

    #[cfg(not(target_os = "windows"))]
    let ten_ffmpeg = "ffmpeg";

    let ffmpeg_noi_bo = goc_du_an
        .join("cong_cu_nhi_phan")
        .join("ffmpeg")
        .join(ten_ffmpeg);

    if ffmpeg_noi_bo.is_file() {
        return ffmpeg_noi_bo;
    }

    PathBuf::from(ten_ffmpeg)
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
        "Video Bilibili"
    } else {
        ket_qua
    };

    ket_qua.chars().take(100).collect()
}

fn dinh_dang_toc_do(byte_moi_giay: f64) -> String {
    format!("{}/s", dinh_dang_dung_luong(byte_moi_giay.max(0.0) as u64,))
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

fn rut_gon_van_ban(noi_dung: &str, gioi_han: usize) -> String {
    let noi_dung = noi_dung.trim();

    if noi_dung.chars().count() <= gioi_han {
        noi_dung.to_string()
    } else {
        format!("{}...", noi_dung.chars().take(gioi_han).collect::<String>(),)
    }
}
