use tauri::{AppHandle, State};

use crate::{
    cong_viec::hang_doi::HangDoiCongViec,
    tai_video::{
        bilibili_api, douyin_api,
        mo_hinh::{KetQuaTaiVideo, NenTangVideo, YeuCauTaiVideo},
        nen_tang::{trich_xuat_url, xac_dinh_nen_tang},
        tien_trinh::phat_tien_trinh,
        yt_dlp,
    },
};

#[tauri::command]
pub async fn tai_video(
    app: AppHandle,
    hang_doi: State<'_, HangDoiCongViec>,
    yeu_cau: YeuCauTaiVideo,
) -> Result<KetQuaTaiVideo, String> {
    let hang_doi = hang_doi.inner().clone();

    tauri::async_runtime::spawn_blocking(move || {
        let url = trich_xuat_url(&yeu_cau.url)?;
        let nen_tang = xac_dinh_nen_tang(&url)?;

        match nen_tang {
            NenTangVideo::Douyin => {
                match douyin_api::tai_video(app.clone(), hang_doi.clone(), yeu_cau.clone()) {
                    Ok(ket_qua) => Ok(ket_qua),

                    Err(loi_api) => {
                        eprintln!("LOI DOUYIN API: {loi_api}");

                        phat_tien_trinh(
                            &app,
                            &hang_doi,
                            &yeu_cau.ma_cong_viec,
                            "fallback",
                            4.0,
                            None,
                            None,
                            format!(
                                "Douyin API khong dung duoc, dang chuyen sang yt-dlp: {}",
                                rut_gon_loi(&loi_api)
                            ),
                            None,
                        );

                        yt_dlp::tai_video(app, hang_doi, yeu_cau)
                    }
                }
            }

            NenTangVideo::Bilibili => match bilibili_api::tai_video(app, hang_doi, yeu_cau) {
                Ok(ket_qua) => Ok(ket_qua),

                Err(loi) => {
                    eprintln!("LOI BILIBILI API: {loi}");
                    Err(loi)
                }
            },
        }
    })
    .await
    .map_err(|loi| format!("Tac vu tai video bi dung dot ngot: {loi}"))?
}

fn rut_gon_loi(noi_dung: &str) -> String {
    const GIOI_HAN: usize = 220;

    let noi_dung = noi_dung.trim();

    if noi_dung.chars().count() <= GIOI_HAN {
        noi_dung.to_string()
    } else {
        format!("{}...", noi_dung.chars().take(GIOI_HAN).collect::<String>())
    }
}
