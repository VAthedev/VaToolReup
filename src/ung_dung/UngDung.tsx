import { useEffect, useState } from "react";
import { ThanhBen, type MaTrang } from "../thanh_phan/bo_cuc/ThanhBen";
import { TrangChu } from "../trang/trang_chu/TrangChu";
import { TaiVideo } from "../trang/tai_video/TaiVideo";
import { QuanLyVideo } from "../trang/quan_ly_video/QuanLyVideo";
import { CaiDat } from "../trang/cai_dat/CaiDat";
import { NenVideo } from "../thanh_phan/bo_cuc/NenVideo";

export function UngDung() {
  const [trang, setTrang] = useState<MaTrang>("trang_chu");
  const [menuMo, setMenuMo] = useState(false);

  useEffect(() => {
    function xuLyPhim(event: KeyboardEvent) {
      if (event.key === "Escape") {
        setMenuMo(false);
      }
    }

    window.addEventListener("keydown", xuLyPhim);
    return () => window.removeEventListener("keydown", xuLyPhim);
  }, []);

return (
  <div className={`khung-ung-dung ${menuMo ? "menu-dang-mo" : ""}`}>
    <NenVideo />

    <div className="cum-dieu-khien-goc">
      <div className="thuong-hieu-co-dinh">
        <div className="logo-co-dinh">▶</div>

        <div className="thuong-hieu-co-dinh-noi-dung">
          <strong>Va Tool Reup</strong>
          <span>Công cụ xử lý video tự động</span>
        </div>
      </div>

      <button
        type="button"
        className={`nut-mo-menu ${menuMo ? "dang-mo" : ""}`}
        aria-label={menuMo ? "Đóng menu" : "Mở menu"}
        aria-expanded={menuMo}
        onClick={() => setMenuMo((truocDo) => !truocDo)}
      >
        <span />
        <span />
        <span />
      </button>
    </div>

    <div
      className="lop-phu-menu"
      onClick={() => setMenuMo(false)}
      aria-hidden={!menuMo}
    />

      <ThanhBen
        trang={trang}
        chonTrang={(trangMoi) => {
          setTrang(trangMoi);
          setMenuMo(false);
        }}
        menuMo={menuMo}
      />

      <main className="noi-dung-chinh">
        <div className={trang === "trang_chu" ? "trang-noi-dung hien" : "trang-noi-dung"}>
          <TrangChu chuyenTrang={setTrang} />
        </div>

        <div className={trang === "tai_video" ? "trang-noi-dung hien" : "trang-noi-dung"}>
          <TaiVideo />
        </div>

        <div className={trang === "quan_ly_video" ? "trang-noi-dung hien" : "trang-noi-dung"}>
          <QuanLyVideo />
        </div>

        <div className={trang === "cai_dat" ? "trang-noi-dung hien" : "trang-noi-dung"}>
          <CaiDat />
        </div>
      </main>
    </div>
  );
}