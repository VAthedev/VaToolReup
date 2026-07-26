from __future__ import annotations

from pathlib import Path

import edge_tts


async def tao_giong(
    van_ban: str,
    giong: str,
    toc_do: str,
    cao_do: str,
    am_luong: str,
    duong_dan_xuat: str,
) -> str:
    tep_xuat = Path(duong_dan_xuat).expanduser().resolve()
    tep_xuat.parent.mkdir(parents=True, exist_ok=True)

    giao_tiep = edge_tts.Communicate(
        text=van_ban,
        voice=giong,
        rate=toc_do,
        pitch=cao_do,
        volume=am_luong,
    )
    await giao_tiep.save(str(tep_xuat))
    return str(tep_xuat)
