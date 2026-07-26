use regex::Regex;
use url::Url;

use super::mo_hinh::NenTangVideo;

pub fn trich_xuat_url(noi_dung: &str) -> Result<String, String> {
    let bieu_thuc = Regex::new(r#"https?://[^\s<>"']+"#)
        .map_err(|loi| format!("Khong the khoi tao bo doc URL: {loi}"))?;

    let ket_qua = bieu_thuc
        .find(noi_dung.trim())
        .map(|m| m.as_str())
        .ok_or_else(|| "Khong tim thay URL hop le trong noi dung da nhap".to_string())?;

    let url = ket_qua.trim_end_matches(|ky_tu: char| {
        matches!(
            ky_tu,
            ')' | ']' | '}' | ',' | '.' | ';' | ':' | '!' | '?' | '，' | '。' | '！' | '？'
        )
    });

    Ok(url.to_string())
}

pub fn xac_dinh_nen_tang(url: &str) -> Result<NenTangVideo, String> {
    let da_phan_tich = Url::parse(url).map_err(|_| "URL khong hop le".to_string())?;
    let may_chu = da_phan_tich
        .host_str()
        .unwrap_or_default()
        .to_ascii_lowercase();

    if may_chu == "douyin.com"
        || may_chu.ends_with(".douyin.com")
        || may_chu == "iesdouyin.com"
        || may_chu.ends_with(".iesdouyin.com")
    {
        return Ok(NenTangVideo::Douyin);
    }

    if may_chu == "bilibili.com"
        || may_chu.ends_with(".bilibili.com")
        || may_chu == "b23.tv"
        || may_chu.ends_with(".b23.tv")
        || may_chu == "bili2233.cn"
        || may_chu.ends_with(".bili2233.cn")
    {
        return Ok(NenTangVideo::Bilibili);
    }

    Err("Hien tai chi ho tro link Douyin va Bilibili".to_string())
}
