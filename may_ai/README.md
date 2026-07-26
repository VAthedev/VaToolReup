# Máy AI nội bộ

## Bản nhẹ: Edge-TTS

```powershell
python -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r requirements.txt
.\.venv\Scripts\python.exe khoi_dong.py
```

## Bản đầy đủ: thêm faster-whisper

```powershell
.\.venv\Scripts\python.exe -m pip install -r requirements_ai_day_du.txt
```

Model Whisper được tải ở lần dùng đầu tiên. Không nạp model khi máy chủ khởi động để ứng dụng mở nhanh hơn.
