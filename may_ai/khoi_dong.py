from __future__ import annotations

import uvicorn


if __name__ == "__main__":
    uvicorn.run(
        "may_chu_noi_bo:ung_dung",
        host="127.0.0.1",
        port=8765,
        reload=False,
        log_level="info",
    )
