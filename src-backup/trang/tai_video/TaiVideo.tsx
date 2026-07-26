import { FormEvent, useEffect, useMemo, useRef, useState } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { openPath } from "@tauri-apps/plugin-opener";
import {
  SU_KIEN_TIEN_TRINH_TAI_VIDEO,
  taiVideo,
  taoCongViec,
} from "../../dich_vu/dich_vu_tauri";
import type {
  KetQuaTaiVideo,
  TienTrinhTaiVideo,
} from "../../kieu_du_lieu/tai_video";

const TIEN_TRINH_BAN_DAU: TienTrinhTaiVideo = {
  maCongViec: "",
  giaiDoan: "phan_tich",
  phanTram: 0,
  thongBao: "Sẵn sàng",
};

type NenTangHoTro = "douyin" | "bilibili";

type TrangThaiTai = "cho" | "dang_tai" | "thanh_cong" | "that_bai";

interface MucTaiHangLoat {
  url: string;
  nenTang: NenTangHoTro;
  trangThai: TrangThaiTai;
  ketQua?: KetQuaTaiVideo;
  loi?: string;
}

export function TaiVideo() {
  const [url, setUrl] = useState("");
  const [thuMucLuu, setThuMucLuu] = useState("");
  const [dangTai, setDangTai] = useState(false);
  const [thongBaoLoi, setThongBaoLoi] = useState("");
  const [tienTrinh, setTienTrinh] =
    useState<TienTrinhTaiVideo>(TIEN_TRINH_BAN_DAU);
  const [ketQua, setKetQua] = useState<KetQuaTaiVideo | null>(null);
  const [danhSachTai, setDanhSachTai] = useState<MucTaiHangLoat[]>([]);

  const [soDaXuLy, setSoDaXuLy] = useState(0);

  const [daHoanTatHangLoat, setDaHoanTatHangLoat] = useState(false);
  const maCongViecHienTai = useRef("");

  const nenTang = useMemo(() => nhanDienNenTang(url), [url]);
  const danhSachUrl = useMemo(() => tachDanhSachUrl(url), [url]);

  const soThanhCong = useMemo(
    () => danhSachTai.filter((muc) => muc.trangThai === "thanh_cong").length,
    [danhSachTai],
  );

  useEffect(() => {
    let boLangNghe: UnlistenFn | undefined;

    void listen<TienTrinhTaiVideo>(SU_KIEN_TIEN_TRINH_TAI_VIDEO, (suKien) => {
      if (suKien.payload.maCongViec === maCongViecHienTai.current) {
        setTienTrinh(suKien.payload);
      }
    }).then((hamBoLangNghe) => {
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

  async function moThuMucChuaVideo() {
    if (!thuMucLuu.trim()) {
      setThongBaoLoi("Chưa có thư mục lưu video để mở.");
      return;
    }

    try {
      await openPath(thuMucLuu);
    } catch (loi) {
      const noiDung = loi instanceof Error ? loi.message : String(loi);

      setThongBaoLoi(`Không thể mở thư mục chứa video: ${noiDung}`);
    }
  }

  async function batDau(event: FormEvent) {
    event.preventDefault();

    setThongBaoLoi("");
    setKetQua(null);
    setSoDaXuLy(0);
    setDaHoanTatHangLoat(false);

    const tatCaUrl = tachDanhSachUrl(url);
    const cacUrlCanTai = tatCaUrl.slice(0, 10);

    if (cacUrlCanTai.length === 0) {
      setThongBaoLoi("Không tìm thấy link Douyin hoặc Bilibili hợp lệ.");
      return;
    }

    if (!thuMucLuu.trim()) {
      setThongBaoLoi('Hãy bấm "Chọn thư mục" để chọn nơi lưu video.');
      return;
    }

    const danhSachBanDau: MucTaiHangLoat[] = cacUrlCanTai.map((duongDan) => ({
      url: duongDan,
      nenTang: nhanDienNenTang(duongDan) as NenTangHoTro,
      trangThai: "cho",
    }));

    setDanhSachTai(danhSachBanDau);
    setDangTai(true);

    let demThanhCong = 0;
    let demThatBai = 0;

    function capNhatMucTai(viTri: number, duLieuMoi: Partial<MucTaiHangLoat>) {
      setDanhSachTai((danhSachCu) =>
        danhSachCu.map((muc, index) =>
          index === viTri ? { ...muc, ...duLieuMoi } : muc,
        ),
      );
    }

    try {
      // Tải tuần tự: video trước hoàn thành
      // thì video tiếp theo mới bắt đầu.
      for (let viTri = 0; viTri < cacUrlCanTai.length; viTri += 1) {
        const urlHienTai = cacUrlCanTai[viTri];

        const nenTangHienTai = nhanDienNenTang(urlHienTai) as NenTangHoTro;

        capNhatMucTai(viTri, {
          trangThai: "dang_tai",
        });

        setTienTrinh({
          ...TIEN_TRINH_BAN_DAU,
          thongBao:
            `Đang chuẩn bị video ${viTri + 1}` + `/${cacUrlCanTai.length}...`,
        });

        try {
          const congViec = await taoCongViec(
            `Tải video ${viTri + 1}/${cacUrlCanTai.length} - ${
              nenTangHienTai === "douyin" ? "Douyin" : "Bilibili"
            }`,
            "tai_video",
          );

          maCongViecHienTai.current = congViec.id;

          const ketQuaTai = await taiVideo({
            url: urlHienTai,
            thuMucLuu,
            maCongViec: congViec.id,
            cookie: {
              kieu: "khong",
              trinhDuyet: null,
              duongDanTep: null,
},
          });

          demThanhCong += 1;

          capNhatMucTai(viTri, {
            trangThai: "thanh_cong",
            ketQua: ketQuaTai,
          });

          // Giữ phần kết quả cũ để hiển thị
          // video vừa tải thành công gần nhất.
          setKetQua(ketQuaTai);
        } catch (loi) {
          demThatBai += 1;

          const noiDung = loi instanceof Error ? loi.message : String(loi);

          capNhatMucTai(viTri, {
            trangThai: "that_bai",
            loi: noiDung,
          });

          // Không dừng toàn bộ danh sách.
          // Chuyển sang video tiếp theo.
        }

        setSoDaXuLy(viTri + 1);
      }

      setTienTrinh({
        ...TIEN_TRINH_BAN_DAU,
        giaiDoan: "hoan_tat",
        phanTram: 100,
        thongBao:
          `Hoàn tất ${demThanhCong}/${cacUrlCanTai.length} video` +
          (demThatBai > 0 ? `, thất bại ${demThatBai} video.` : "."),
      });

      setDaHoanTatHangLoat(true);
    } finally {
      maCongViecHienTai.current = "";
      setDangTai(false);
    }
  }

  return (
    <section>
      <header className="tieu-de-trang">
        <div>
          <p className="nhan-nho">TẢI VIDEO TỰ ĐỘNG CHẤT LƯỢNG CAO TỐI ĐA</p>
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
              placeholder={
                "Dán tối đa 10 link, mỗi link một dòng:\nhttps://v.douyin.com/...\nhttps://www.bilibili.com/..."
              }
              rows={8}
              disabled={dangTai}
            />
          </label>
          <div
            className={`nhan-nen-tang ${
              danhSachUrl.length > 0 ? nenTang || "douyin" : "chua-xac-dinh"
            }`}
          >
            {danhSachUrl.length === 0 && "Chưa nhận diện được link hợp lệ"}

            {danhSachUrl.length > 0 &&
              danhSachUrl.length <= 10 &&
              `Đã nhận diện ${danhSachUrl.length} link hợp lệ`}

            {danhSachUrl.length > 10 &&
              `Đã nhận diện ${danhSachUrl.length} link; chỉ tải 10 link đầu tiên`}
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

        {(dangTai || tienTrinh.phanTram > 0) && (
          <div className="khung-tien-trinh-tai">
            <div className="hang-thong-tin-tien-trinh">
              <strong>{tienTrinh.thongBao}</strong>
              <span>{Math.round(tienTrinh.phanTram)}%</span>
            </div>
            <div className="thanh-tien-trinh thanh-tien-trinh-lon">
              <span
                style={{ width: `${Math.min(100, tienTrinh.phanTram)}%` }}
              />
            </div>
            <div className="chi-tiet-toc-do">
              <span>Tốc độ: {tienTrinh.tocDo || "Đang tính..."}</span>
              <span>Còn lại: {tienTrinh.thoiGianConLai || "Đang tính..."}</span>
            </div>
          </div>
        )}

        {danhSachTai.length > 0 && (
          <div className="khung-tien-trinh-tai">
            <div className="hang-thong-tin-tien-trinh">
              <strong>
                {dangTai
                  ? `Đang xử lý video ${Math.min(
                      soDaXuLy + 1,
                      danhSachTai.length,
                    )}/${danhSachTai.length}`
                  : `Đã xử lý ${soDaXuLy}/${danhSachTai.length} video`}
              </strong>

              <span>{Math.round((soDaXuLy / danhSachTai.length) * 100)}%</span>
            </div>

            <div className="thanh-tien-trinh thanh-tien-trinh-lon">
              <span
                style={{
                  width: `${(soDaXuLy / danhSachTai.length) * 100}%`,
                }}
              />
            </div>

            <div
              style={{
                display: "grid",
                gap: "8px",
                marginTop: "14px",
              }}
            >
              {danhSachTai.map((muc, viTri) => (
                <div
                  key={`${muc.url}-${viTri}`}
                  style={{
                    display: "flex",
                    justifyContent: "space-between",
                    gap: "16px",
                    padding: "9px 12px",
                    borderRadius: "8px",
                    background: "rgba(0, 0, 0, 0.18)",
                  }}
                >
                  <span>Video {viTri + 1}</span>

                  <span>
                    {muc.trangThai === "cho" && "Đang chờ"}

                    {muc.trangThai === "dang_tai" && "Đang tải..."}

                    {muc.trangThai === "thanh_cong" && "Hoàn tất"}

                    {muc.trangThai === "that_bai" && "Thất bại"}
                  </span>
                </div>
              ))}
            </div>
          </div>
        )}
        <div className="hang-nut">
          <button
            className="nut-chinh nut-bat-dau-tai"
            type="submit"
            disabled={dangTai}
          >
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
                {ketQua.nenTang === "douyin" ? "Douyin" : "Bilibili"} ·{" "}
                {ketQua.dinhDang.toUpperCase()}
                {ketQua.doPhanGiai ? ` · ${ketQua.doPhanGiai}` : ""}
                {ketQua.nguonTai === "douyin_api"
                  ? " · Douyin API trực tiếp"
                  : ketQua.nguonTai === "bilibili_api"
                    ? " · Bilibili API trực tiếp"
                    : " · yt-dlp"}
              </p>
              <p className="mo-ta-ket-qua">{ketQua.thongBao}</p>
              <code>{ketQua.duongDanTep}</code>
            </div>
          </div>
        )}

        {daHoanTatHangLoat && soThanhCong > 0 && (
          <div className="hang-nut">
            <button
              className="nut-chinh nut-bat-dau-tai"
              type="button"
              onClick={() => void moThuMucChuaVideo()}
            >
              Mở thư mục chứa file
            </button>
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

function tachDanhSachUrl(noiDung: string): string[] {
  const cacUrl = noiDung.match(/https?:\/\/[^\s"'<>]+/gi) ?? [];

  const cacUrlHopLe = cacUrl
    .map((duongDan) => duongDan.replace(/[),.;\]}>，。；、]+$/g, ""))
    .filter((duongDan) => nhanDienNenTang(duongDan) !== null);

  // Loại link bị dán trùng.
  return [...new Set(cacUrlHopLe)];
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
