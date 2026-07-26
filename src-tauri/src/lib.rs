use std::sync::atomic::{AtomicBool, Ordering};

use tauri::Manager;

use crate::he_thong::tien_trinh_douyin_api::TienTrinhDouyinApi;

mod cong_viec;
mod he_thong;
mod lenh;
mod tai_video;
mod video;

use cong_viec::hang_doi::HangDoiCongViec;
use lenh::lenh_cong_viec::{cap_nhat_cong_viec, danh_sach_cong_viec, tao_cong_viec};
use lenh::lenh_he_thong::kiem_tra_cong_cu;
use lenh::lenh_tai_video::tai_video;
use lenh::lenh_video::lay_thong_tin_video;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let ung_dung = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(HangDoiCongViec::default())
        .manage(TienTrinhDouyinApi::default())
        .setup(|app| {
            let quan_ly_api = app.state::<TienTrinhDouyinApi>();

            if let Err(loi) = quan_ly_api.khoi_dong() {
                eprintln!("Không thể tự khởi động Douyin API: {loi}");
                eprintln!("Tool vẫn tiếp tục mở và dùng yt-dlp dự phòng.");
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            kiem_tra_cong_cu,
            tao_cong_viec,
            danh_sach_cong_viec,
            cap_nhat_cong_viec,
            tai_video,
            lay_thong_tin_video
        ])
        .build(tauri::generate_context!())
        .expect("Không thể xây dựng ứng dụng Tauri");

    // Ngăn hàm tat() bị gọi nhiều lần khi đóng ứng dụng.
    let da_don_dep = AtomicBool::new(false);

    ung_dung.run(move |app_handle, su_kien| {
        let can_don_dep = match su_kien {
            tauri::RunEvent::WindowEvent {
                label,
                event: tauri::WindowEvent::CloseRequested { .. },
                ..
            } => label == "main",

            tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit => true,

            _ => false,
        };

        if can_don_dep && !da_don_dep.swap(true, Ordering::SeqCst) {
            println!("Va Tool Reup đang tắt Douyin API...");

            let quan_ly_api = app_handle.state::<TienTrinhDouyinApi>();

            quan_ly_api.tat();
        }
    });
}
