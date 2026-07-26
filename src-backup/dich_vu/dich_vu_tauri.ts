import { invoke } from "@tauri-apps/api/core";
import type { CongViec, TrangThaiCongViec } from "../kieu_du_lieu/cong_viec";
import type { TrangThaiCongCu } from "../kieu_du_lieu/he_thong";
import type { KetQuaTaiVideo, YeuCauTaiVideo } from "../kieu_du_lieu/tai_video";

export const SU_KIEN_TIEN_TRINH_TAI_VIDEO = "tai-video://tien-trinh";

function dangChayTrongTauri(): boolean {
  return "__TAURI_INTERNALS__" in window;
}

export async function kiemTraCongCu(): Promise<TrangThaiCongCu> {
  if (!dangChayTrongTauri()) {
    return {
      ffmpeg: false,
      ffprobe: false,
      ytDlp: false,
      aria2c: false,
    };
  }
  return invoke<TrangThaiCongCu>("kiem_tra_cong_cu");
}

export async function taoCongViec(ten: string, loai: string): Promise<CongViec> {
  return invoke<CongViec>("tao_cong_viec", { ten, loai });
}

export async function danhSachCongViec(): Promise<CongViec[]> {
  if (!dangChayTrongTauri()) return [];
  return invoke<CongViec[]>("danh_sach_cong_viec");
}

export async function capNhatCongViec(
  id: string,
  trangThai: TrangThaiCongViec,
  tienTrinh: number,
  thongBao: string,
): Promise<CongViec> {
  return invoke<CongViec>("cap_nhat_cong_viec", {
    id,
    trangThai,
    tienTrinh,
    thongBao,
  });
}

export async function taiVideo(
  yeuCau: YeuCauTaiVideo,
): Promise<KetQuaTaiVideo> {
  return invoke<KetQuaTaiVideo>("tai_video", { yeuCau });
}
