export type TrangThaiCongViec =
  | "cho"
  | "dang_xu_ly"
  | "hoan_tat"
  | "loi"
  | "da_huy";

export interface CongViec {
  id: string;
  ten: string;
  loai: string;
  trangThai: TrangThaiCongViec;
  tienTrinh: number;
  thongBao: string;
  taoLuc: string;
}
