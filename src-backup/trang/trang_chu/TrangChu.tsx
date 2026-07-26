import { useState } from "react";
import { kiemTraCongCu } from "../../dich_vu/dich_vu_tauri";
import type { TrangThaiCongCu } from "../../kieu_du_lieu/he_thong";
import type { MaTrang } from "../../thanh_phan/bo_cuc/ThanhBen";

interface ThuocTinh {
  chuyenTrang: (trang: MaTrang) => void;
}

export function TrangChu({ chuyenTrang }: ThuocTinh) {
  const [congCu, setCongCu] = useState<TrangThaiCongCu | null>(null);
  const [dangKiemTra, setDangKiemTra] = useState(false);

  async function xuLyKiemTra() {
    setDangKiemTra(true);
    try {
      setCongCu(await kiemTraCongCu());
    } finally {
      setDangKiemTra(false);
    }
  }

  return (
    <section>
      <header className="tieu-de-trang">
        <div>
          <p className="nhan-nho">BẢNG ĐIỀU KHIỂN</p>
          <h1>Xử lý video nhanh và có hệ thống</h1>
          <p>Khung đầu tiên cho tải video, phụ đề, dịch và giọng đọc AI.</p>
        </div>
        <button className="nut-phu" onClick={xuLyKiemTra} disabled={dangKiemTra}>
          {dangKiemTra ? "Đang kiểm tra..." : "Kiểm tra công cụ"}
        </button>
      </header>

      <div className="luoi-the">
        <article className="the-chuc-nang noi-bat">
          <span className="bieu-tuong-lon">↓</span>
          <h2>Tải video</h2>
          <p>Tải bằng yt-dlp, ghép video và âm thanh bằng FFmpeg.</p>
          <button className="nut-chinh" onClick={() => chuyenTrang("tai_video")}>
            Mở trình tải
          </button>
        </article>

        <article className="the-chuc-nang">
          <span className="bieu-tuong-lon">≡</span>
          <h2>Hàng đợi</h2>
          <p>Theo dõi các công việc đang chờ, hoàn tất hoặc gặp lỗi.</p>
          <button className="nut-phu" onClick={() => chuyenTrang("quan_ly_video")}>
            Xem hàng đợi
          </button>
        </article>

        <article className="the-chuc-nang">
          <span className="bieu-tuong-lon">AI</span>
          <h2>Máy AI nội bộ</h2>
          <p>Edge-TTS tiếng Việt/Anh và faster-whisper tải model khi cần.</p>
          <button className="nut-phu" onClick={() => chuyenTrang("cai_dat")}>
            Xem hướng dẫn
          </button>
        </article>
      </div>

      {congCu && (
        <article className="bang-trang-thai">
          <h2>Trạng thái môi trường</h2>
          <div className="dong-trang-thai">
            <TrangThai ten="FFmpeg" sanSang={congCu.ffmpeg} />
            <TrangThai ten="FFprobe" sanSang={congCu.ffprobe} />
            <TrangThai ten="yt-dlp" sanSang={congCu.ytDlp} />
            <TrangThai ten="aria2c (tùy chọn)" sanSang={congCu.aria2c} />
          </div>
        </article>
      )}
    </section>
  );
}

function TrangThai({ ten, sanSang }: { ten: string; sanSang: boolean }) {
  return (
    <div className="muc-trang-thai">
      <span className={sanSang ? "cham xanh" : "cham do"} />
      <strong>{ten}</strong>
      <span>{sanSang ? "Sẵn sàng" : "Chưa tìm thấy"}</span>
    </div>
  );
}
