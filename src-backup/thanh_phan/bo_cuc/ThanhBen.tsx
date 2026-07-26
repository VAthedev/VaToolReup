export type MaTrang =
  | "trang_chu"
  | "tai_video"
  | "quan_ly_video"
  | "cai_dat";

interface ThuocTinh {
  trang: MaTrang;
  chonTrang: (trang: MaTrang) => void;
  menuMo: boolean;
}

const muc: Array<{ ma: MaTrang; bieuTuong: string; ten: string; moTa: string }> = [
  {
    ma: "trang_chu",
    bieuTuong: "⌂",
    ten: "Trang chủ",
    moTa: "Tổng quan và lối tắt nhanh",
  },
  {
    ma: "tai_video",
    bieuTuong: "↓",
    ten: "Tải video",
    moTa: "Douyin / Bilibili chất lượng cao",
  },
  {
    ma: "quan_ly_video",
    bieuTuong: "▶",
    ten: "Quản lý video",
    moTa: "Tiến trình và hàng đợi xử lý",
  },
  {
    ma: "cai_dat",
    bieuTuong: "⚙",
    ten: "Cài đặt",
    moTa: "Tùy chọn công cụ và hệ thống",
  },
];

export function ThanhBen({ trang, chonTrang, menuMo }: ThuocTinh) {
  return (
    <aside className={`thanh-ben command-center ${menuMo ? "dang-mo" : ""}`}>

      <div className="nhan-command-center">COMMAND CENTER</div>

      <nav className="danh-sach-menu">
        {muc.map((item, index) => (
          <button
            key={item.ma}
            type="button"
            className={trang === item.ma ? "muc-menu dang-chon" : "muc-menu"}
            style={{ ["--menu-index" as string]: index }}
            onClick={() => chonTrang(item.ma)}
          >
            <span className="bieu-tuong-menu">{item.bieuTuong}</span>

            <span className="noi-dung-menu">
              <strong>{item.ten}</strong>
              <small>{item.moTa}</small>
            </span>
          </button>
        ))}
      </nav>

      <div className="chan-menu">


        <div className="phien-ban">Phiên bản 0.2.0</div>
      </div>
    </aside>
  );
}