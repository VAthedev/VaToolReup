# Va Tool Reup v0.3.0 — tích hợp Douyin API 1080p

## Đã thêm

- Douyin gọi `http://127.0.0.1:8766/api/hybrid/video_data` trước.
- Đọc `data.video.bit_rate[]`.
- Chọn MP4 H.264 có độ phân giải cao nhất; nếu cùng độ phân giải thì chọn bitrate cao nhất.
- Tải trực tiếp `play_addr.url_list[0]`, giữ nguyên byte nguồn, không encode lại.
- Hiển thị phần trăm, tốc độ và thời gian còn lại khi tải trực tiếp.
- Kiểm tra loại nội dung, dung lượng tối thiểu và kích thước file trước khi đổi tên `.part` thành `.mp4`.
- Nếu Douyin API không chạy, cookie hết hạn, API trả 400 hoặc CDN lỗi thì tự chuyển sang yt-dlp.
- Bilibili tiếp tục dùng yt-dlp + FFmpeg như v0.2.0.

## Điều kiện

Backend phải nằm tại:

```text
nha_cung_cap\douyin_api
```

và cấu hình:

```yaml
Host_IP: 127.0.0.1
Host_Port: 8766
Download_Switch: true
```

Chạy backend trước:

```powershell
.\kich_ban\chay_douyin_api.ps1
```

Sau đó mở CMD khác:

```cmd
npm run tauri:dev
```

## Kiểm tra kết quả

Khi thành công, giao diện phải hiển thị:

```text
Douyin API trực tiếp · 1080x1920
```

Tên file dạng:

```text
<Tieu de> [aweme_id] 1080x1920.mp4
```

## Giai đoạn tiếp theo

- Tự khởi động và dừng backend cùng ứng dụng.
- Lưu cấu hình API vào giao diện.
- Tự làm mới cookie theo phương án hợp lệ.
- Dùng ffprobe xác minh codec/độ phân giải sau tải.
