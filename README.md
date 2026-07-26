# Va Tool Reup v0.2.0

Bản này hoàn thiện module tải video **Douyin và Bilibili** bằng `yt-dlp`, tự chọn hình ảnh/âm thanh tốt nhất và gộp bằng FFmpeg.

## Chức năng đã có trong v0.2.0

- Nhận diện link `douyin.com`, `v.douyin.com`, `bilibili.com`, `b23.tv` và `bili2233.cn`.
- Có thể dán cả đoạn chia sẻ Douyin; lõi Rust tự tách URL đầu tiên.
- Chọn thư mục lưu bằng hộp thoại Windows thay vì phải gõ đường dẫn.
- Chọn `bestvideo* + bestaudio`, tự rơi về format ghép sẵn nếu nền tảng không cung cấp hai luồng riêng.
- Ưu tiên MP4; tự dùng MKV nếu codec chất lượng cao nhất không tương thích MP4.
- FFmpeg gộp hình và tiếng, không chủ động encode lại nên không làm giảm chất lượng.
- Hiển thị phần trăm, tốc độ, ETA và giai đoạn gộp theo thời gian thực.
- 8 fragment song song cho DASH/HLS.
- Tự thử lại 20 lần khi mạng hoặc fragment lỗi.
- Tùy chọn đọc cookie từ Edge, Chrome, Firefox, Brave, Opera, Vivaldi hoặc `cookies.txt`.
- Nếu có `aria2c.exe`, tool tự dùng 16 kết nối cho tệp HTTP trực tiếp để tăng tốc.
- Hàng đợi Rust được cập nhật theo tiến trình thật.

## Công cụ bắt buộc

Đặt các file sau vào đúng vị trí:

```text
cong_cu_nhi_phan/
├── ffmpeg/
│   ├── ffmpeg.exe
│   └── ffprobe.exe
└── yt_dlp/
    └── yt-dlp.exe
```

Tăng tốc tùy chọn:

```text
cong_cu_nhi_phan/aria2/aria2c.exe
```

Không có aria2c thì chức năng vẫn chạy bằng trình tải nội bộ của yt-dlp.

## Chạy bản cập nhật

```powershell
cd C:\Users\vasec\Downloads\Va Tool Reup_v0.2.0
npm install
npm run tauri:dev
```

Lần build Rust đầu tiên sau khi thêm plugin chọn thư mục sẽ tải và biên dịch thêm dependency `tauri-plugin-dialog`.

## Cách thử

1. Mở **Tải video**.
2. Dán link hoặc đoạn chia sẻ Douyin/Bilibili.
3. Bấm **Chọn thư mục**.
4. Video công khai: giữ **Không dùng cookie**.
5. Bilibili 1080p/4K hoặc nội dung yêu cầu đăng nhập: chọn **Lấy từ trình duyệt** rồi chọn trình duyệt đang đăng nhập.
6. Bấm **Bắt đầu tải chất lượng cao nhất**.

## Lưu ý chất lượng

“Cao nhất” nghĩa là format tốt nhất mà nền tảng cung cấp cho IP, tài khoản và quyền thành viên hiện tại. Cookie giúp yt-dlp nhìn thấy chất lượng mà tài khoản đó được phép xem, nhưng tool không vượt qua gói thành viên hoặc quyền truy cập.

## Trạng thái kiểm thử

- Frontend TypeScript đã chạy `npm run build` thành công.
- Môi trường tạo mã không có Rust/Cargo nên chưa thể chạy `cargo check` tại đây; khi chạy trên máy Windows, Cargo sẽ kiểm tra phần Rust trong lần `npm run tauri:dev` đầu tiên.

## Douyin API 1080p — v0.3.0

Bản v0.3.0 ưu tiên backend local tại `http://127.0.0.1:8766` để lấy danh sách `video.bit_rate[]` và tải MP4 H.264 có độ phân giải/bitrate cao nhất. Nếu backend không chạy hoặc trả lỗi, ứng dụng tự quay về yt-dlp.

Chạy theo thứ tự:

```powershell
.\kich_ban\chay_douyin_api.ps1
```

Mở terminal khác:

```powershell
npm run tauri:dev
```
