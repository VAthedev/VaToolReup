from __future__ import annotations

from pydantic import BaseModel, Field


class YeuCauTaoGiong(BaseModel):
    van_ban: str = Field(min_length=1, max_length=20_000)
    giong: str = "en-US-GuyNeural"
    toc_do: str = "+5%"
    cao_do: str = "+0Hz"
    am_luong: str = "+0%"
    duong_dan_xuat: str


class YeuCauNhanDien(BaseModel):
    duong_dan_am_thanh: str
    model: str = "small"
    ngon_ngu: str | None = None
    thiet_bi: str = "cpu"
    kieu_tinh_toan: str = "int8"
