export function CaiDat() {
  return (
    <section>
      <header className="tieu-de-trang">
        <div>
          <p className="nhan-nho">CÀI ĐẶT</p>
          <h1>Công cụ và máy AI</h1>
          <p>Các vị trí cần chuẩn bị trước khi phát triển chức năng tiếp theo.</p>
        </div>
      </header>

      <div className="luoi-cai-dat">
        <article className="the-cai-dat">
          <h2>Công cụ nhị phân</h2>
          <code>cong_cu_nhi_phan/ffmpeg/ffmpeg.exe</code>
          <code>cong_cu_nhi_phan/ffmpeg/ffprobe.exe</code>
          <code>cong_cu_nhi_phan/yt_dlp/yt-dlp.exe</code>
          <code>cong_cu_nhi_phan/aria2/aria2c.exe (tùy chọn tăng tốc)</code>
        </article>

        <article className="the-cai-dat">
          <h2>Máy AI</h2>
          <code>.\kich_ban\chay_may_ai.ps1</code>
          <p>Địa chỉ mặc định: http://127.0.0.1:8765</p>
        </article>

        <article className="the-cai-dat">
          <h2>Giọng mặc định</h2>
          <code>en-US-GuyNeural</code>
          <code>vi-VN-NamMinhNeural</code>
          <code>vi-VN-HoaiMyNeural</code>
        </article>
      </div>
    </section>
  );
}
