# Hướng dẫn setup dự án VaToolReup sau khi clone

Sau khi `git clone` repo về máy mới, làm theo đúng thứ tự các bước dưới đây để dự án chạy được.

## 1. Cài công cụ nền tảng

| Công cụ | Link tải | Kiểm tra đã cài |
|---|---|---|
| Git | https://git-scm.com/download/win | `git --version` |
| Node.js | https://nodejs.org | `node --version` |
| Rust (kèm Cargo) | https://www.rust-lang.org/tools/install | `cargo --version` |
| Python 3.x | https://www.python.org/downloads/ | `python --version` |

> Lưu ý: Khi cài Rust trên Windows, trình cài sẽ tự mở **Visual Studio Installer** để cài thêm **C++ Build Tools** — bắt buộc phải cài, nếu không `cargo build` sẽ báo lỗi thiếu linker.

Nếu PowerShell báo lỗi "running scripts is disabled", chạy (một lần, với quyền user):
```powershell
Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
```

## 2. Cài dependencies của dự án

```powershell
cd D:\VaToolReup
npm install
```

Nếu có cảnh báo `esbuild` install script bị chặn:
```powershell
npm approve-scripts esbuild
npm install
```

Cài môi trường Python cho phần AI (nếu dùng tính năng video_ai):
```powershell
cd nha_cung_cap\video_ai
python -m venv .venv
.venv\Scripts\activate
pip install -r requirements.txt
```

## 3. Khôi phục các file KHÔNG nằm trong Git (do quá nặng hoặc chứa bí mật)

### 3.1. FFmpeg / FFprobe
Lấy từ bản backup đã lưu trên Google Drive (thư mục `VaToolReup_FFmpeg_Backup` hoặc `VaToolReup_Backup_TruocKhiReset_2`), copy vào:
```
D:\VaToolReup\cong_cu_nhi_phan\ffmpeg\ffmpeg.exe
D:\VaToolReup\cong_cu_nhi_phan\ffmpeg\ffprobe.exe
```

Nếu không có bản backup, tải FFmpeg bản Windows từ: https://www.gyan.dev/ffmpeg/builds/ (bản "release full"), giải nén và copy 2 file `.exe` vào đúng đường dẫn trên.

### 3.2. Model AI (nếu dùng tính năng chỉnh sửa video tự động)
Lấy từ bản backup Drive (thư mục `models`), copy vào:
```
D:\VaToolReup\nha_cung_cap\video_ai\models\
```
Nếu không có backup, model sẽ tự động tải lại từ Hugging Face Hub khi chạy lần đầu (cần internet, có thể mất thời gian vì model nặng vài GB).

### 3.3. File cookie config (config.yaml thật)
Vì file `config.yaml` thật (chứa cookie đăng nhập) không được đưa lên Git để bảo mật, cần tạo lại từ file mẫu:

```powershell
Copy-Item "nha_cung_cap\douyin_api\crawlers\douyin\web\douyin_config.yaml.example" `
    "nha_cung_cap\douyin_api\crawlers\douyin\web\config.yaml"

Copy-Item "nha_cung_cap\douyin_api\crawlers\bilibili\web\bilibili_config.yaml.example" `
    "nha_cung_cap\douyin_api\crawlers\bilibili\web\config.yaml"
```

Sau đó lấy cookie thật bằng extension **Cookie Sniffer**:
1. Mở Chrome, vào `chrome://extensions`, bật **Developer mode**, chọn **Load unpacked**, trỏ tới thư mục:
   ```
   D:\VaToolReup\nha_cung_cap\douyin_api\chrome-cookie-sniffer
   ```
2. Mở `douyin.com`, đăng nhập tài khoản.
3. Mở `bilibili.com`, đăng nhập tài khoản.
4. Mở popup extension "Cookie Sniffer" — xác nhận cả 2 mục đều hiện trạng thái **活跃 (đang hoạt động)**.
5. Cookie sẽ tự động được gửi về server (`http://127.0.0.1:8766/api/hybrid/update_cookie`) và ghi vào đúng file `config.yaml` — không cần dán tay.

> Server API (bước 4 bên dưới) phải đang chạy thì Cookie Sniffer mới gửi cookie thành công.

## 4. Chạy dự án

Khởi động server API (Douyin/Bilibili crawler):
```powershell
cd D:\VaToolReup\nha_cung_cap\douyin_api
.\.venv\Scripts\python.exe -m uvicorn app.main:app --host 0.0.0.0 --port 8766
```
Giữ cửa sổ này mở liên tục trong lúc dùng tool.

Chạy ứng dụng chính (Tauri):
```powershell
cd D:\VaToolReup
npm run tauri:dev
```

## 5. Kiểm tra nhanh mọi thứ hoạt động

```powershell
Test-NetConnection 127.0.0.1 -Port 8766
Invoke-RestMethod -Uri "http://127.0.0.1:8766/api/bilibili/web/fetch_one_video?bv_id=BV1e7K56UEEv" -Method Get
```
Nếu trả về JSON có dữ liệu video → server hoạt động bình thường.

## Ghi chú backup quan trọng

Luôn giữ một bản backup ở Google Drive gồm:
- `ffmpeg.exe`, `ffprobe.exe`
- Thư mục `models/` (AI models)
- Các file `config.yaml` thật (chứa cookie) — **không đẩy lên Git**, chỉ lưu ở nơi riêng tư như Drive cá nhân
