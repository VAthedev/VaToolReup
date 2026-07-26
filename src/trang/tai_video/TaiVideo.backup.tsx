import { FormEvent, useEffect, useMemo, useRef, useState } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import {
  SU_KIEN_TIEN_TRINH_TAI_VIDEO,
  taiVideo,
  taoCongViec,
} from "../../dich_vu/dich_vu_tauri";
import type {
  KetQuaTaiVideo,
  KieuCookie,
  TienTrinhTaiVideo,
} from "../../kieu_du_lieu/tai_video";

const TIEN_TRINH_BAN_DAU: TienTrinhTaiVideo = {
  maCongViec: "",
  giaiDoan: "phan_tich",
  phanTram: 0,
  thongBao: "Sẵn sàng",
};

export function TaiVideo() {
  const [url, setUrl] = useState("");
  const [thuMucLuu, setThuMucLuu] = useState("");
  const [kieuCookie, setKieuCookie] = useState<KieuCookie>("khong");
  const [trinhDuyet, setTrinhDuyet] = useState("edge");
  const [tepCookie, setTepCookie] = useState("");
  const [dangTai, setDangTai] = useState(false);
  const [thongBaoLoi, setThongBaoLoi] = useState("");
  const [tienTrinh, setTienTrinh] = useState<TienTrinhTaiVideo>(TIEN_TRINH_BAN_DAU);
  const [ketQua, setKetQua] = useState<KetQuaTaiVideo | null>(null);
  const maCongViecHienTai = useRef("");

  const nenTang = useMemo(() => nhanDienNenTang(url), [url]);

  useEffect(() => {
    let boLangNghe: UnlistenFn | undefined;

    void listen<TienTrinhTaiVideo>(
      SU_KIEN_TIEN_TRINH_TAI_VIDEO,
      (suKien) => {
        if (suKien.payload.maCongViec === maCongViecHienTai.current) {
          setTienTrinh(suKien.payload);
        }
      },
    ).then((hamBoLangNghe) => {
      boLangNghe = hamBoLangNghe;
    });

    return () => boLangNghe?.();
  }, []);

  async function chonThuMuc() {
    const daChon = await open({
      title: "Chọn thư mục lưu video",
      directory: true,
      multiple: false,
      defaultPath: thuMucLuu || undefined,
    });
    if (typeof daChon === "string") {
      setThuMucLuu(daChon);
    }
  }

  async function chonTepCookie() {
    const daChon = await open({
      title: "Chọn tệp cookies.txt",
      directory: false,
      multiple: false,
      filters: [{ name: "Cookie Netscape", extensions: ["txt"] }],
    });
    if (typeof daChon === "string") {
      setTepCookie(daChon);
    }
  }

  async function batDau(event: FormEvent) {
    event.preventDefault();
    setThongBaoLoi("");
    setKetQua(null);

    if (!nenTang) {
      setThongBaoLoi("Hãy nhập đúng link Douyin hoặc Bilibili.");
      return;
    }
    if (!thuMucLuu.trim()) {
      setThongBaoLoi("Hãy bấm “Chọn thư mục” để chọn nơi lưu video.");
      return;
    }
    if (kieuCookie === "tep" && !tepCookie.trim()) {
      setThongBaoLoi("Hãy chọn tệp cookies.txt.");
      return;
    }

    setDangTai(true);
    setTienTrinh({
      ...TIEN_TRINH_BAN_DAU,
      thongBao: "Đang tạo công việc tải video...",
    });

    try {
      const congViec = await taoCongViec(
        `Tải video ${nenTang === "douyin" ? "Douyin" : "Bilibili"}`,
        "tai_video",
      );
      maCongViecHienTai.current = congViec.id;

      const ketQuaTai = await taiVideo({
        url,
        thuMucLuu,
        maCongViec: congViec.id,
        cookie: {
          kieu: kieuCookie,
          trinhDuyet: kieuCookie === "trinh_duyet" ? trinhDuyet : null,
          duongDanTep: kieuCookie === "tep" ? tepCookie : null,
        },
      });

      setKetQua(ketQuaTai);
      setTienTrinh((cu) => ({
        ...cu,
        giaiDoan: "hoan_tat",
        phanTram: 100,
        thongBao: ketQuaTai.thongBao,
        duongDanTep: ketQuaTai.duongDanTep,
      }));
    } catch (loi) {
      const noiDung = loi instanceof Error ? loi.message : String(loi);
      setThongBaoLoi(noiDung);
    } finally {
      setDangTai(false);
    }
  }

  return (
    <section>
      <header className="tieu-de-trang">
        <div>
          <p className="nhan-nho">TẢI VIDEO CHẤT LƯỢNG CAO TỐI ĐA</p>
          <h1>Douyin và Bilibili</h1>
          <p>
            Ưu tiên lấy MP4 trực tiếp từ API giúp tải video chất lượng cao nhất.
          </p>
        </div>
        <div className="huy-hieu-chat-luong">CAO NHẤT KHẢ DỤNG</div>
      </header>

      <form className="khung-bieu-mau khung-tai-video" onSubmit={batDau}>
        <div className="khoi-truong">
          <label>
            Link video hoặc nguyên đoạn chia sẻ
            <textarea
              value={url}
              onChange={(event) => setUrl(event.target.value)}
              placeholder="Dán link v.douyin.com..."
              rows={4}
              disabled={dangTai}
            />
          </label>
          <div className={`nhan-nen-tang ${nenTang || "chua-xac-dinh"}`}>
            {nenTang === "douyin" && "Đã nhận diện: Douyin"}
            {nenTang === "bilibili" && "Đã nhận diện: Bilibili"}
            {!nenTang && "Chưa nhận diện được nền tảng"}
          </div>
        </div>

        <div className="khoi-truong">
          <label>Thư mục lưu video</label>
          <div className="hang-duong-dan">
            <input
              value={thuMucLuu}
              readOnly
              placeholder="Chưa chọn thư mục lưu"
            />
            <button
              className="nut-phu nut-khong-xuong-dong"
              type="button"
              onClick={() => void chonThuMuc()}
              disabled={dangTai}
            >
              Chọn thư mục
            </button>
          </div>
        </div>

        <div className="khoi-truong">
          <div className="tieu-de-nhom">
            <div>
              <strong>Đăng nhập để lấy chất lượng cao hơn</strong>
              <p>
                Bilibili 1080p/4K và một số video Douyin có thể yêu cầu cookie.
              </p>
            </div>
          </div>

          <div className="luoi-lua-chon-cookie">
            <LuaChonCookie
              giaTri="khong"
              dangChon={kieuCookie}
              tieuDe="Không dùng cookie"
              moTa="Dùng cho video công khai"
              chon={setKieuCookie}
              khoa={dangTai}
            />
            <LuaChonCookie
              giaTri="trinh_duyet"
              dangChon={kieuCookie}
              tieuDe="Lấy từ trình duyệt"
              moTa="Nhanh, không cần xuất file"
              chon={setKieuCookie}
              khoa={dangTai}
            />
            <LuaChonCookie
              giaTri="tep"
              dangChon={kieuCookie}
              tieuDe="Dùng cookies.txt"
              moTa="Ổn định khi bán/chuyển máy"
              chon={setKieuCookie}
              khoa={dangTai}
            />
          </div>

          {kieuCookie === "trinh_duyet" && (
            <label className="truong-phu">
              Trình duyệt đang đăng nhập
              <select
                value={trinhDuyet}
                onChange={(event) => setTrinhDuyet(event.target.value)}
                disabled={dangTai}
              >
                <option value="edge">Microsoft Edge</option>
                <option value="chrome">Google Chrome</option>
                <option value="firefox">Mozilla Firefox</option>
                <option value="brave">Brave</option>
                <option value="opera">Opera</option>
                <option value="vivaldi">Vivaldi</option>
              </select>
              <small>Nên đóng trình duyệt nếu Windows không cho đọc cookie.</small>
            </label>
          )}

          {kieuCookie === "tep" && (
            <div className="truong-phu">
              <label>Tệp cookie định dạng Netscape</label>
              <div className="hang-duong-dan">
                <input
                  value={tepCookie}
                  readOnly
                  placeholder="Chưa chọn cookies.txt"
                />
                <button
                  className="nut-phu nut-khong-xuong-dong"
                  type="button"
                  onClick={() => void chonTepCookie()}
                  disabled={dangTai}
                >
                  Chọn tệp
                </button>
              </div>
            </div>
          )}
        </div>

        

        {(dangTai || tienTrinh.phanTram > 0) && (
          <div className="khung-tien-trinh-tai">
            <div className="hang-thong-tin-tien-trinh">
              <strong>{tienTrinh.thongBao}</strong>
              <span>{Math.round(tienTrinh.phanTram)}%</span>
            </div>
            <div className="thanh-tien-trinh thanh-tien-trinh-lon">
              <span style={{ width: `${Math.min(100, tienTrinh.phanTram)}%` }} />
            </div>
            <div className="chi-tiet-toc-do">
              <span>Tốc độ: {tienTrinh.tocDo || "Đang tính..."}</span>
              <span>Còn lại: {tienTrinh.thoiGianConLai || "Đang tính..."}</span>
            </div>
          </div>
        )}

        <div className="hang-nut">
          <button className="nut-chinh nut-bat-dau-tai" type="submit" disabled={dangTai}>
            {dangTai ? "Đang tải và gộp..." : "Bắt đầu tải chất lượng cao nhất"}
          </button>
        </div>

        {thongBaoLoi && <pre className="hop-thong-bao loi">{thongBaoLoi}</pre>}

        {ketQua && (
          <div className="ket-qua-tai-thanh-cong">
            <div className="dau-tich">✓</div>
            <div>
              <strong>{ketQua.tieuDe}</strong>
              <p>
                {ketQua.nenTang === "douyin" ? "Douyin" : "Bilibili"} · {ketQua.dinhDang.toUpperCase()}
                {ketQua.doPhanGiai ? ` · ${ketQua.doPhanGiai}` : ""}
                {ketQua.nguonTai === "douyin_api" ? " · Douyin API trực tiếp" : " · yt-dlp"}
              </p>
              <p className="mo-ta-ket-qua">{ketQua.thongBao}</p>
              <code>{ketQua.duongDanTep}</code>
            </div>
          </div>
        )}
      </form>

      <aside className="ghi-chu">
        Tool chỉ tải nội dung bạn sở hữu hoặc được phép sử dụng. “Cao nhất” là
        chất lượng mà nền tảng cung cấp cho phiên đăng nhập/IP hiện tại; tool
        không vượt qua gói thành viên hay quyền truy cập của tài khoản.
      </aside>
    </section>
  );
}

interface ThuocTinhLuaChonCookie {
  giaTri: KieuCookie;
  dangChon: KieuCookie;
  tieuDe: string;
  moTa: string;
  chon: (giaTri: KieuCookie) => void;
  khoa: boolean;
}

function LuaChonCookie({
  giaTri,
  dangChon,
  tieuDe,
  moTa,
  chon,
  khoa,
}: ThuocTinhLuaChonCookie) {
  return (
    <button
      type="button"
      className={dangChon === giaTri ? "the-cookie dang-chon" : "the-cookie"}
      onClick={() => chon(giaTri)}
      disabled={khoa}
    >
      <span className="nut-radio" />
      <span>
        <strong>{tieuDe}</strong>
        <small>{moTa}</small>
      </span>
    </button>
  );
}

function nhanDienNenTang(noiDung: string): "douyin" | "bilibili" | null {
  const chuThuong = noiDung.toLowerCase();
  if (chuThuong.includes("douyin.com") || chuThuong.includes("iesdouyin.com")) {
    return "douyin";
  }
  if (
    chuThuong.includes("bilibili.com") ||
    chuThuong.includes("b23.tv") ||
    chuThuong.includes("bili2233.cn")
  ) {
    return "bilibili";
  }
  return null;
}
