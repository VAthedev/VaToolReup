use std::{
    collections::VecDeque,
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use tauri::AppHandle;

use crate::{cong_viec::hang_doi::HangDoiCongViec, he_thong::tim_cong_cu::tim_cong_cu};

use super::{
    mo_hinh::{
        CauHinhCookie, KetQuaTaiVideo, KieuCookie, NenTangVideo, TienTrinhTaiVideo, YeuCauTaiVideo,
    },
    nen_tang::{trich_xuat_url, xac_dinh_nen_tang},
    tien_trinh::{bao_loi, phat_tien_trinh},
};

const DAU_TIEN_TRINH: &str = "__SIR_PROGRESS__:";
const DAU_TIEU_DE: &str = "__SIR_TITLE__:";
const DAU_TEP: &str = "__SIR_FILE__:";

#[derive(Default)]
struct TrangThaiNoiBo {
    tieu_de: Option<String>,
    duong_dan_tep: Option<String>,
    lan_tai: u8,
    phan_tram_tho_truoc: f64,
    phan_tram_tong: f64,
    cac_dong_loi: VecDeque<String>,
}

pub fn tai_video(
    app: AppHandle,
    hang_doi: HangDoiCongViec,
    yeu_cau: YeuCauTaiVideo,
) -> Result<KetQuaTaiVideo, String> {
    let url = match trich_xuat_url(&yeu_cau.url) {
        Ok(url) => url,
        Err(loi) => return bao_loi(&app, &hang_doi, &yeu_cau.ma_cong_viec, &loi),
    };
    let nen_tang = match xac_dinh_nen_tang(&url) {
        Ok(nen_tang) => nen_tang,
        Err(loi) => return bao_loi(&app, &hang_doi, &yeu_cau.ma_cong_viec, &loi),
    };
    let bat_dau = SystemTime::now();

    let thu_muc_luu = PathBuf::from(yeu_cau.thu_muc_luu.trim());
    if yeu_cau.thu_muc_luu.trim().is_empty() {
        return bao_loi(
            &app,
            &hang_doi,
            &yeu_cau.ma_cong_viec,
            "Chua chon thu muc luu video",
        );
    }
    if let Err(loi) = fs::create_dir_all(&thu_muc_luu) {
        return bao_loi(
            &app,
            &hang_doi,
            &yeu_cau.ma_cong_viec,
            &format!("Khong the tao/ghi vao thu muc luu: {loi}"),
        );
    }

    let yt_dlp = match tim_cong_cu("yt-dlp", "yt_dlp") {
        Some(duong_dan) => duong_dan,
        None => {
            return bao_loi(
                &app,
                &hang_doi,
                &yeu_cau.ma_cong_viec,
                "Chua tim thay yt-dlp. Hay dat yt-dlp.exe vao cong_cu_nhi_phan/yt_dlp/",
            )
        }
    };
    let ffmpeg = match tim_cong_cu("ffmpeg", "ffmpeg") {
        Some(duong_dan) => duong_dan,
        None => return bao_loi(
            &app,
            &hang_doi,
            &yeu_cau.ma_cong_viec,
            "Chua tim thay FFmpeg. Hay dat ffmpeg.exe va ffprobe.exe vao cong_cu_nhi_phan/ffmpeg/",
        ),
    };

    phat_tien_trinh(
        &app,
        &hang_doi,
        &yeu_cau.ma_cong_viec,
        "phan_tich",
        1.0,
        None,
        None,
        format!("Dang phan tich link {}", nen_tang.ten_hien_thi()),
        None,
    );

    let mau_ten = "%(title).120s [%(id)s].%(ext)s";
    let mau_tien_trinh = concat!(
        "download:",
        "__SIR_PROGRESS__:",
        "%(progress._percent_str)s\t",
        "%(progress._speed_str)s\t",
        "%(progress._eta_str)s"
    );

    let mut lenh = Command::new(yt_dlp);
    lenh.args([
        "--ignore-config",
        "--no-playlist",
        "--no-colors",
        "--newline",
        "--progress",
        "--progress-delta",
        "0.25",
        "--no-simulate",
        "--windows-filenames",
        "--trim-filenames",
        "180",
        "--continue",
        "--concurrent-fragments",
        "8",
        "--retries",
        "20",
        "--fragment-retries",
        "20",
        "--file-access-retries",
        "5",
        "--retry-sleep",
        "fragment:exp=1:10",
        "--socket-timeout",
        "30",
        "-f",
        "bestvideo*+bestaudio/best",
        "--merge-output-format",
        "mp4/mkv",
        "--progress-template",
        mau_tien_trinh,
        "--print",
        "before_dl:__SIR_TITLE__:%(title)s",
        "--print",
        "after_move:__SIR_FILE__:%(filepath)s",
    ]);

    // `-P home:PATH` phai duoc truyen thanh mot doi so duy nhat.
    lenh.arg("-P")
        .arg(format!("home:{}", thu_muc_luu.to_string_lossy()));
    lenh.args(["-o", mau_ten]);

    if let Some(thu_muc_ffmpeg) = ffmpeg.parent() {
        lenh.arg("--ffmpeg-location").arg(thu_muc_ffmpeg);
    }

    // Neu co aria2c, yt-dlp se dung 16 ket noi cho tep HTTP truc tiep.
    // DASH/HLS van dung bo tai noi bo de tranh loi manifest.
    if let Some(aria2c) = tim_cong_cu("aria2c", "aria2") {
        lenh.arg("--downloader").arg(aria2c);
        lenh.args(["--downloader", "dash,m3u8:native"]);
        lenh.args([
            "--downloader-args",
            "aria2c:-x 16 -s 16 -k 1M --file-allocation=none --summary-interval=0",
        ]);
    }

    if let Err(loi) = them_cookie(&mut lenh, yeu_cau.cookie.as_ref()) {
        return bao_loi(&app, &hang_doi, &yeu_cau.ma_cong_viec, &loi);
    }
    lenh.arg(&url);
    lenh.stdout(Stdio::piped()).stderr(Stdio::piped());
    lenh.env("PYTHONIOENCODING", "utf-8");
    lenh.env("PYTHONUTF8", "1");

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        lenh.creation_flags(CREATE_NO_WINDOW);
    }

    let mut tien_trinh = match lenh.spawn() {
        Ok(tien_trinh) => tien_trinh,
        Err(loi) => {
            return bao_loi(
                &app,
                &hang_doi,
                &yeu_cau.ma_cong_viec,
                &format!("Khong the khoi dong yt-dlp: {loi}"),
            )
        }
    };

    let stdout = match tien_trinh.stdout.take() {
        Some(stdout) => stdout,
        None => {
            return bao_loi(
                &app,
                &hang_doi,
                &yeu_cau.ma_cong_viec,
                "Khong the doc du lieu tu yt-dlp",
            )
        }
    };
    let stderr = match tien_trinh.stderr.take() {
        Some(stderr) => stderr,
        None => {
            return bao_loi(
                &app,
                &hang_doi,
                &yeu_cau.ma_cong_viec,
                "Khong the doc thong bao loi tu yt-dlp",
            )
        }
    };

    let trang_thai = Arc::new(Mutex::new(TrangThaiNoiBo::default()));

    let luong_stdout = {
        let app = app.clone();
        let hang_doi = hang_doi.clone();
        let ma_cong_viec = yeu_cau.ma_cong_viec.clone();
        let trang_thai = Arc::clone(&trang_thai);
        thread::spawn(move || {
            doc_luong(
                BufReader::new(stdout),
                true,
                &app,
                &hang_doi,
                &ma_cong_viec,
                &trang_thai,
            )
        })
    };

    let luong_stderr = {
        let app = app.clone();
        let hang_doi = hang_doi.clone();
        let ma_cong_viec = yeu_cau.ma_cong_viec.clone();
        let trang_thai = Arc::clone(&trang_thai);
        thread::spawn(move || {
            doc_luong(
                BufReader::new(stderr),
                false,
                &app,
                &hang_doi,
                &ma_cong_viec,
                &trang_thai,
            )
        })
    };

    let trang_thai_thoat = match tien_trinh.wait() {
        Ok(trang_thai) => trang_thai,
        Err(loi) => {
            return bao_loi(
                &app,
                &hang_doi,
                &yeu_cau.ma_cong_viec,
                &format!("Khong the cho yt-dlp hoan tat: {loi}"),
            )
        }
    };

    let _ = luong_stdout.join();
    let _ = luong_stderr.join();

    if !trang_thai_thoat.success() {
        let noi_dung_loi = {
            let khoa = trang_thai
                .lock()
                .map_err(|_| "Khong the doc loi tai video".to_string())?;
            khoa.cac_dong_loi
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        };
        let loi = chuyen_loi_sang_tieng_viet(&noi_dung_loi, nen_tang);
        return bao_loi(&app, &hang_doi, &yeu_cau.ma_cong_viec, &loi);
    }

    let (tieu_de, duong_dan_tu_yt_dlp) = {
        let khoa = trang_thai
            .lock()
            .map_err(|_| "Khong the doc ket qua tai video".to_string())?;
        (khoa.tieu_de.clone(), khoa.duong_dan_tep.clone())
    };

    let duong_dan_tep = match duong_dan_tu_yt_dlp
        .map(PathBuf::from)
        .filter(|tep| tep.exists())
        .or_else(|| tim_tep_moi_nhat(&thu_muc_luu, bat_dau))
    {
        Some(duong_dan) => duong_dan,
        None => {
            return bao_loi(
                &app,
                &hang_doi,
                &yeu_cau.ma_cong_viec,
                "yt-dlp bao hoan tat nhung khong tim thay tep video da gop",
            )
        }
    };

    let dinh_dang = duong_dan_tep
        .extension()
        .and_then(|phan_mo_rong| phan_mo_rong.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let tieu_de = tieu_de.unwrap_or_else(|| {
        duong_dan_tep
            .file_stem()
            .and_then(|ten| ten.to_str())
            .unwrap_or("Video da tai")
            .to_string()
    });
    let duong_dan_chuoi = duong_dan_tep.to_string_lossy().to_string();

    phat_tien_trinh(
        &app,
        &hang_doi,
        &yeu_cau.ma_cong_viec,
        "hoan_tat",
        100.0,
        None,
        None,
        format!(
            "Da tai va gop video {} o chat luong cao nhat kha dung",
            nen_tang.ten_hien_thi()
        ),
        Some(duong_dan_chuoi.clone()),
    );

    Ok(KetQuaTaiVideo {
        thanh_cong: true,
        nen_tang,
        tieu_de,
        duong_dan_tep: duong_dan_chuoi,
        dinh_dang,
        thong_bao: "Tai video hoan tat bang yt-dlp".to_string(),
        nguon_tai: Some("yt_dlp".to_string()),
        do_phan_giai: None,
        bitrate: None,
    })
}

fn them_cookie(lenh: &mut Command, cookie: Option<&CauHinhCookie>) -> Result<(), String> {
    let cookie = cookie.cloned().unwrap_or_default();
    match cookie.kieu {
        KieuCookie::Khong => Ok(()),
        KieuCookie::TrinhDuyet => {
            let trinh_duyet = cookie
                .trinh_duyet
                .unwrap_or_else(|| "edge".to_string())
                .to_ascii_lowercase();
            let hop_le = ["edge", "chrome", "firefox", "brave", "opera", "vivaldi"];
            if !hop_le.contains(&trinh_duyet.as_str()) {
                return Err("Trinh duyet lay cookie khong duoc ho tro".to_string());
            }
            lenh.arg("--cookies-from-browser").arg(trinh_duyet);
            Ok(())
        }
        KieuCookie::Tep => {
            let duong_dan = cookie
                .duong_dan_tep
                .filter(|gia_tri| !gia_tri.trim().is_empty())
                .ok_or_else(|| "Chua chon tep cookies.txt".to_string())?;
            if !Path::new(&duong_dan).exists() {
                return Err("Tep cookies.txt khong ton tai".to_string());
            }
            lenh.arg("--cookies").arg(duong_dan);
            Ok(())
        }
    }
}

fn doc_luong<R: std::io::Read>(
    bo_doc: BufReader<R>,
    la_stdout: bool,
    app: &AppHandle,
    hang_doi: &HangDoiCongViec,
    ma_cong_viec: &str,
    trang_thai: &Arc<Mutex<TrangThaiNoiBo>>,
) {
    for dong in bo_doc.lines().map_while(Result::ok) {
        xu_ly_dong(
            dong.trim(),
            la_stdout,
            app,
            hang_doi,
            ma_cong_viec,
            trang_thai,
        );
    }
}

fn xu_ly_dong(
    dong: &str,
    la_stdout: bool,
    app: &AppHandle,
    hang_doi: &HangDoiCongViec,
    ma_cong_viec: &str,
    trang_thai: &Arc<Mutex<TrangThaiNoiBo>>,
) {
    if dong.is_empty() {
        return;
    }

    if let Some(tieu_de) = dong.strip_prefix(DAU_TIEU_DE) {
        if let Ok(mut khoa) = trang_thai.lock() {
            khoa.tieu_de = Some(tieu_de.trim().to_string());
        }
        phat_tien_trinh(
            app,
            hang_doi,
            ma_cong_viec,
            "phan_tich",
            3.0,
            None,
            None,
            format!("Da nhan dien video: {}", tieu_de.trim()),
            None,
        );
        return;
    }

    if let Some(duong_dan) = dong.strip_prefix(DAU_TEP) {
        if let Ok(mut khoa) = trang_thai.lock() {
            khoa.duong_dan_tep = Some(duong_dan.trim().to_string());
        }
        return;
    }

    if let Some(noi_dung) = dong.strip_prefix(DAU_TIEN_TRINH) {
        let mut phan = noi_dung.splitn(3, '\t');
        let phan_tram_tho = phan
            .next()
            .unwrap_or_default()
            .trim()
            .trim_end_matches('%')
            .parse::<f64>()
            .unwrap_or(0.0)
            .clamp(0.0, 100.0);
        let toc_do = lam_sach_gia_tri(phan.next());
        let thoi_gian_con_lai = lam_sach_gia_tri(phan.next());

        let (phan_tram_tong, thong_bao) = if let Ok(mut khoa) = trang_thai.lock() {
            if khoa.phan_tram_tho_truoc > 80.0 && phan_tram_tho + 20.0 < khoa.phan_tram_tho_truoc {
                khoa.lan_tai = khoa.lan_tai.saturating_add(1).min(1);
            }
            khoa.phan_tram_tho_truoc = phan_tram_tho;

            let da_quy_doi = if khoa.lan_tai == 0 {
                phan_tram_tho * 0.82
            } else {
                82.0 + phan_tram_tho * 0.13
            }
            .clamp(3.0, 95.0);
            khoa.phan_tram_tong = khoa.phan_tram_tong.max(da_quy_doi);

            let thong_bao = if khoa.lan_tai == 0 {
                "Dang tai luong video chat luong cao nhat"
            } else {
                "Dang tai luong am thanh chat luong cao nhat"
            };
            (khoa.phan_tram_tong, thong_bao)
        } else {
            (phan_tram_tho, "Dang tai video")
        };

        phat_tien_trinh(
            app,
            hang_doi,
            ma_cong_viec,
            "dang_tai",
            phan_tram_tong,
            toc_do,
            thoi_gian_con_lai,
            thong_bao.to_string(),
            None,
        );
        return;
    }

    let dong_thuong = dong.to_ascii_lowercase();
    if dong.contains("[Merger]")
        || dong_thuong.contains("merging formats")
        || dong_thuong.contains("fixupm3u8")
    {
        phat_tien_trinh(
            app,
            hang_doi,
            ma_cong_viec,
            "gop_am_thanh",
            97.0,
            None,
            None,
            "Dang gop hinh anh va am thanh bang FFmpeg".to_string(),
            None,
        );
    }

    if !la_stdout {
        if let Ok(mut khoa) = trang_thai.lock() {
            khoa.cac_dong_loi.push_back(dong.to_string());
            while khoa.cac_dong_loi.len() > 40 {
                khoa.cac_dong_loi.pop_front();
            }
        }
    }
}

fn lam_sach_gia_tri(gia_tri: Option<&str>) -> Option<String> {
    let gia_tri = gia_tri.unwrap_or_default().trim();
    if gia_tri.is_empty() || gia_tri.eq_ignore_ascii_case("NA") {
        None
    } else {
        Some(gia_tri.to_string())
    }
}

fn chuyen_loi_sang_tieng_viet(noi_dung: &str, nen_tang: NenTangVideo) -> String {
    let noi_dung_thuong = noi_dung.to_ascii_lowercase();

    if noi_dung_thuong.contains("cookies")
        || noi_dung_thuong.contains("login")
        || noi_dung_thuong.contains("sign in")
        || noi_dung_thuong.contains("passport")
    {
        return format!(
            "{} yeu cau dang nhap hoac cookie da het han. Hay chon lay cookie tu Edge/Chrome hoac tep cookies.txt roi thu lai.\n\n{}",
            nen_tang.ten_hien_thi(),
            rut_gon_loi(noi_dung)
        );
    }

    if noi_dung_thuong.contains("ffmpeg") {
        return format!(
            "Khong the gop hinh anh va am thanh. Hay kiem tra ffmpeg.exe va ffprobe.exe.\n\n{}",
            rut_gon_loi(noi_dung)
        );
    }

    if noi_dung_thuong.contains("unsupported url") {
        return format!(
            "yt-dlp chua doc duoc link {} nay. Hay cap nhat yt-dlp.exe va thu lai.\n\n{}",
            nen_tang.ten_hien_thi(),
            rut_gon_loi(noi_dung)
        );
    }

    format!(
        "Tai video {} that bai.\n\n{}",
        nen_tang.ten_hien_thi(),
        rut_gon_loi(noi_dung)
    )
}

fn rut_gon_loi(noi_dung: &str) -> String {
    let cac_dong: Vec<&str> = noi_dung
        .lines()
        .filter(|dong| !dong.trim().is_empty())
        .rev()
        .take(12)
        .collect();
    if cac_dong.is_empty() {
        "yt-dlp khong tra ve thong tin loi chi tiet".to_string()
    } else {
        cac_dong.into_iter().rev().collect::<Vec<_>>().join("\n")
    }
}

fn tim_tep_moi_nhat(thu_muc: &Path, bat_dau: SystemTime) -> Option<PathBuf> {
    let nguong = bat_dau
        .checked_sub(Duration::from_secs(5))
        .unwrap_or(UNIX_EPOCH);

    fs::read_dir(thu_muc)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|muc| {
            let duong_dan = muc.path();
            if !duong_dan.is_file() {
                return None;
            }
            let phan_mo_rong = duong_dan
                .extension()
                .and_then(|gia_tri| gia_tri.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            if !["mp4", "mkv", "webm", "mov", "flv"].contains(&phan_mo_rong.as_str()) {
                return None;
            }
            let sua_luc = muc.metadata().ok()?.modified().ok()?;
            if sua_luc < nguong {
                return None;
            }
            Some((sua_luc, duong_dan))
        })
        .max_by_key(|(sua_luc, _)| *sua_luc)
        .map(|(_, duong_dan)| duong_dan)
}
