from __future__ import annotations

import asyncio
from datetime import datetime, timezone

from fastapi import FastAPI, HTTPException

from giong_doc.tao_giong_edge import tao_giong
from mo_hinh_du_lieu.yeu_cau import YeuCauNhanDien, YeuCauTaoGiong
from nhan_dien_giong_noi.nhan_dien_whisper import nhan_dien

ung_dung = FastAPI(
    title="May AI Va Tool Reup",
    version="0.1.0",
    docs_url="/tai-lieu",
)


@ung_dung.get("/suc-khoe")
async def suc_khoe() -> dict[str, str]:
    return {
        "trang_thai": "san_sang",
        "thoi_gian": datetime.now(timezone.utc).isoformat(),
    }


@ung_dung.post("/tao-giong")
async def xu_ly_tao_giong(yeu_cau: YeuCauTaoGiong) -> dict[str, str]:
    try:
        duong_dan = await tao_giong(
            van_ban=yeu_cau.van_ban,
            giong=yeu_cau.giong,
            toc_do=yeu_cau.toc_do,
            cao_do=yeu_cau.cao_do,
            am_luong=yeu_cau.am_luong,
            duong_dan_xuat=yeu_cau.duong_dan_xuat,
        )
        return {"trang_thai": "hoan_tat", "duong_dan": duong_dan}
    except Exception as exc:
        raise HTTPException(status_code=500, detail=str(exc)) from exc


@ung_dung.post("/nhan-dien")
async def xu_ly_nhan_dien(yeu_cau: YeuCauNhanDien) -> dict:
    try:
        return await asyncio.to_thread(
            nhan_dien,
            yeu_cau.duong_dan_am_thanh,
            yeu_cau.model,
            yeu_cau.ngon_ngu,
            yeu_cau.thiet_bi,
            yeu_cau.kieu_tinh_toan,
        )
    except Exception as exc:
        raise HTTPException(status_code=500, detail=str(exc)) from exc
