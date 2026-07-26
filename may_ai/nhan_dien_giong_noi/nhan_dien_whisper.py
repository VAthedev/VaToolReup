from __future__ import annotations

from functools import lru_cache
from pathlib import Path
from typing import Any


@lru_cache(maxsize=3)
def _nap_model(ten_model: str, thiet_bi: str, kieu_tinh_toan: str) -> Any:
    try:
        from faster_whisper import WhisperModel
    except ImportError as exc:
        raise RuntimeError(
            "Chua cai faster-whisper. Hay cai requirements_ai_day_du.txt"
        ) from exc

    return WhisperModel(
        ten_model,
        device=thiet_bi,
        compute_type=kieu_tinh_toan,
    )


def nhan_dien(
    duong_dan_am_thanh: str,
    ten_model: str,
    ngon_ngu: str | None,
    thiet_bi: str,
    kieu_tinh_toan: str,
) -> dict[str, Any]:
    tep = Path(duong_dan_am_thanh).expanduser().resolve()
    if not tep.exists():
        raise FileNotFoundError(f"Khong tim thay tep: {tep}")

    model = _nap_model(ten_model, thiet_bi, kieu_tinh_toan)
    cac_doan, thong_tin = model.transcribe(
        str(tep),
        language=ngon_ngu,
        vad_filter=True,
        beam_size=5,
    )

    ket_qua = []
    for doan in cac_doan:
        ket_qua.append(
            {
                "bat_dau": round(doan.start, 3),
                "ket_thuc": round(doan.end, 3),
                "noi_dung": doan.text.strip(),
            }
        )

    return {
        "ngon_ngu": thong_tin.language,
        "xac_suat_ngon_ngu": thong_tin.language_probability,
        "cac_doan": ket_qua,
    }
