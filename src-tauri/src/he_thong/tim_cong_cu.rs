use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

pub fn tim_cong_cu(ten: &str, thu_muc_con: &str) -> Option<PathBuf> {
    let ten_tep = if cfg!(windows) {
        format!("{ten}.exe")
    } else {
        ten.to_string()
    };

    if let Ok(thu_muc_goc) = env::var("Va Tool Reup_CONG_CU") {
        let ung_vien = Path::new(&thu_muc_goc).join(thu_muc_con).join(&ten_tep);
        if ung_vien.exists() {
            return Some(ung_vien);
        }
    }

    let thu_muc_du_an = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("cong_cu_nhi_phan")
        .join(thu_muc_con)
        .join(&ten_tep);
    if thu_muc_du_an.exists() {
        return Some(thu_muc_du_an);
    }

    if let Ok(thu_muc_hien_tai) = env::current_dir() {
        let ung_vien = thu_muc_hien_tai
            .join("cong_cu_nhi_phan")
            .join(thu_muc_con)
            .join(&ten_tep);
        if ung_vien.exists() {
            return Some(ung_vien);
        }
    }

    let ten_lenh = if ten == "yt-dlp" { "yt-dlp" } else { ten };
    match Command::new(ten_lenh).arg("--version").output() {
        Ok(ket_qua) if ket_qua.status.success() => Some(PathBuf::from(ten_lenh)),
        _ => None,
    }
}
