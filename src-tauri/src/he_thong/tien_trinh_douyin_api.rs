use std::{
    fs::{self, OpenOptions},
    net::{SocketAddr, TcpStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::Mutex,
    thread,
    time::Duration,
};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

const DIA_CHI_API: &str = "127.0.0.1:8766";

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Giữ tiến trình Python do Va Tool Reup tự khởi động.
#[derive(Default)]
pub struct TienTrinhDouyinApi {
    tien_trinh: Mutex<Option<Child>>,
}

impl TienTrinhDouyinApi {
    /// Khởi động API nếu cổng 8766 chưa có dịch vụ chạy.
    pub fn khoi_dong(&self) -> Result<(), String> {
        if api_dang_chay() {
            println!("Douyin API đã chạy sẵn tại http://127.0.0.1:8766");
            return Ok(());
        }

        let goc_du_an = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");

        let thu_muc_api = goc_du_an.join("nha_cung_cap").join("douyin_api");

        let python = thu_muc_api.join(".venv").join("Scripts").join("python.exe");

        let start_py = thu_muc_api.join("start.py");

        if !python.is_file() {
            return Err(format!(
                "Không tìm thấy Python của Douyin API: {}",
                python.display()
            ));
        }

        if !start_py.is_file() {
            return Err(format!("Không tìm thấy start.py: {}", start_py.display()));
        }

        // Ghi log để kiểm tra khi API lỗi.
        let thu_muc_log = goc_du_an.join("du_lieu_tam");
        fs::create_dir_all(&thu_muc_log)
            .map_err(|loi| format!("Không thể tạo thư mục log: {loi}"))?;

        let duong_dan_log = thu_muc_log.join("douyin_api.log");

        let stdout_log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&duong_dan_log)
            .map_err(|loi| format!("Không thể mở file log API: {loi}"))?;

        let stderr_log = stdout_log
            .try_clone()
            .map_err(|loi| format!("Không thể sao chép file log: {loi}"))?;

        let mut lenh = Command::new(&python);

        lenh.arg(&start_py)
            .current_dir(&thu_muc_api)
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout_log))
            .stderr(Stdio::from(stderr_log));

        // Không hiện cửa sổ CMD đen của Python.
        #[cfg(target_os = "windows")]
        {
            lenh.creation_flags(CREATE_NO_WINDOW);
        }

        let mut tien_trinh = lenh
            .spawn()
            .map_err(|loi| format!("Không thể khởi động Douyin API: {loi}"))?;

        // Chờ tối đa khoảng 10 giây cho API mở cổng 8766.
        for _ in 0..40 {
            if api_dang_chay() {
                let mut khoa = self
                    .tien_trinh
                    .lock()
                    .map_err(|_| "Không thể khóa trạng thái API".to_string())?;

                *khoa = Some(tien_trinh);

                println!("Douyin API đã sẵn sàng tại http://127.0.0.1:8766");
                return Ok(());
            }

            match tien_trinh.try_wait() {
                Ok(Some(trang_thai)) => {
                    return Err(format!(
                        "Douyin API đã tự thoát. Mã trạng thái: {trang_thai}. \
                        Xem du_lieu_tam/douyin_api.log"
                    ));
                }
                Ok(None) => {}
                Err(loi) => {
                    return Err(format!("Không thể kiểm tra tiến trình Douyin API: {loi}"));
                }
            }

            thread::sleep(Duration::from_millis(250));
        }

        let _ = tien_trinh.kill();
        let _ = tien_trinh.wait();

        Err("Douyin API không sẵn sàng sau 10 giây. \
            Xem du_lieu_tam/douyin_api.log"
            .to_string())
    }

    /// Chỉ tắt tiến trình do chính Va Tool Reup khởi động.
    /// Tắt API do Va Tool Reup quản lý và tiến trình đang giữ cổng 8766.
    pub fn tat(&self) {
        let tien_trinh_da_luu = match self.tien_trinh.lock() {
            Ok(mut khoa) => khoa.take(),
            Err(_) => None,
        };

        #[cfg(target_os = "windows")]
        {
            // Quan trọng: tìm đúng PID thực tế đang LISTEN cổng 8766.
            let pid_dang_nghe = tim_pid_dang_nghe_api();

            if let Some(pid) = pid_dang_nghe {
                let pid_chuoi = pid.to_string();

                let ket_qua = Command::new("taskkill")
                    .args(["/PID", &pid_chuoi, "/T", "/F"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .status();

                match ket_qua {
                    Ok(trang_thai) => {
                        println!(
                            "Đã tắt tiến trình giữ cổng 8766, PID {pid}, trạng thái: {trang_thai}"
                        );
                    }
                    Err(loi) => {
                        eprintln!("Không thể taskkill PID {pid}: {loi}");
                    }
                }
            } else {
                println!("Không tìm thấy tiến trình đang giữ cổng 8766");
            }

            // Dọn Child đã lưu nếu nó khác tiến trình giữ cổng.
            if let Some(mut tien_trinh) = tien_trinh_da_luu {
                if Some(tien_trinh.id()) != pid_dang_nghe {
                    let _ = tien_trinh.kill();
                }

                let _ = tien_trinh.wait();
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            if let Some(mut tien_trinh) = tien_trinh_da_luu {
                let _ = tien_trinh.kill();
                let _ = tien_trinh.wait();
            }
        }

        println!("Đã hoàn tất việc tắt Douyin API");
    }
} // Đóng impl TienTrinhDouyinApi

#[cfg(target_os = "windows")]
fn tim_pid_dang_nghe_api() -> Option<u32> {
    let lenh = concat!(
        "(Get-NetTCPConnection ",
        "-LocalPort 8766 ",
        "-State Listen ",
        "-ErrorAction SilentlyContinue | ",
        "Select-Object -First 1 ",
        "-ExpandProperty OwningProcess)"
    );

    let ket_qua = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", lenh])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;

    if !ket_qua.status.success() {
        return None;
    }

    String::from_utf8_lossy(&ket_qua.stdout)
        .trim()
        .parse::<u32>()
        .ok()
}

fn api_dang_chay() -> bool {
    let dia_chi: SocketAddr = match DIA_CHI_API.parse() {
        Ok(gia_tri) => gia_tri,
        Err(_) => return false,
    };

    TcpStream::connect_timeout(&dia_chi, Duration::from_millis(250)).is_ok()
}
