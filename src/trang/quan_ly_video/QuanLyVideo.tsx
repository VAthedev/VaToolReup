import { useEffect, useState } from "react";
import { danhSachCongViec } from "../../dich_vu/dich_vu_tauri";
import type { CongViec } from "../../kieu_du_lieu/cong_viec";

export function QuanLyVideo() {
  const [danhSach, setDanhSach] = useState<CongViec[]>([]);
  const [loi, setLoi] = useState("");

  async function napDuLieu() {
    try {
      setDanhSach(await danhSachCongViec());
      setLoi("");
    } catch (error) {
      setLoi(error instanceof Error ? error.message : String(error));
    }
  }

  useEffect(() => {
    void napDuLieu();
    const boDem = window.setInterval(() => void napDuLieu(), 2000);
    return () => window.clearInterval(boDem);
  }, []);

  return (
    <section>
      <header className="tieu-de-trang">
        <div>
          <p className="nhan-nho">HÀNG ĐỢI CÔNG VIỆC</p>
          <h1>Quản lý tiến trình</h1>
          <p>Dữ liệu hiện lưu trong RAM của tiến trình Rust.</p>
        </div>
        <button className="nut-phu" onClick={() => void napDuLieu()}>
          Làm mới
        </button>
      </header>

      {loi && <div className="hop-thong-bao loi">{loi}</div>}

      <div className="bang-cong-viec">
        {danhSach.length === 0 ? (
          <div className="trang-rong">Chưa có công việc nào.</div>
        ) : (
          danhSach.map((congViec) => (
            <article className="dong-cong-viec" key={congViec.id}>
              <div>
                <strong>{congViec.ten}</strong>
                <p>{congViec.thongBao || "Chưa có thông báo"}</p>
              </div>
              <div className="cot-tien-trinh">
                <span className={`nhan-trang-thai ${congViec.trangThai}`}>
                  {doiTenTrangThai(congViec.trangThai)}
                </span>
                <div className="thanh-tien-trinh">
                  <span style={{ width: `${congViec.tienTrinh}%` }} />
                </div>
                <small>{congViec.tienTrinh}%</small>
              </div>
            </article>
          ))
        )}
      </div>
    </section>
  );
}

function doiTenTrangThai(trangThai: CongViec["trangThai"]): string {
  const ten = {
    cho: "Đang chờ",
    dang_xu_ly: "Đang xử lý",
    hoan_tat: "Hoàn tất",
    loi: "Có lỗi",
    da_huy: "Đã hủy",
  };
  return ten[trangThai];
}
