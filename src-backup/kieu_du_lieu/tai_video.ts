export type NenTangVideo = "douyin" | "bilibili";
export type KieuCookie = "khong" | "trinh_duyet" | "tep";

export interface CauHinhCookie {
  kieu: KieuCookie;
  trinhDuyet?: string | null;
  duongDanTep?: string | null;
}

export interface YeuCauTaiVideo {
  url: string;
  thuMucLuu: string;
  maCongViec: string;
  cookie: CauHinhCookie;
}

export interface KetQuaTaiVideo {
  thanhCong: boolean;
  nenTang: NenTangVideo;
  tieuDe: string;
  duongDanTep: string;
  dinhDang: string;
  thongBao: string;
  nguonTai?: "douyin_api" | "yt_dlp" | string | null;
  doPhanGiai?: string | null;
  bitrate?: number | null;
}

export interface TienTrinhTaiVideo {
  maCongViec: string;
  giaiDoan:
    | "phan_tich"
    | "ket_noi_api"
    | "tai_truc_tiep"
    | "fallback"
    | "dang_tai"
    | "gop_am_thanh"
    | "hoan_tat"
    | "loi";
  phanTram: number;
  tocDo?: string | null;
  thoiGianConLai?: string | null;
  thongBao: string;
  duongDanTep?: string | null;
}
