use chrono::{NaiveDate, Utc};
use csv::ReaderBuilder;
use std::collections::HashMap;
use tikpulse_domain::dto::ImportRecord::ImportRecord;

pub struct CsvParseResult {
    pub records: Vec<ImportRecord>,
    pub errors: Vec<String>,
}

/// Parses CSV exports (standard template, Kalodata, or FastMoss style headers)
/// into PII-free normalized `ImportRecord`s.
pub struct CsvImportConnector;

impl CsvImportConnector {
    pub fn parse_bytes(bytes: &[u8]) -> CsvParseResult {
        let mut reader = ReaderBuilder::new()
            .flexible(true)
            .trim(csv::Trim::All)
            .from_reader(bytes);

        let headers = match reader.headers() {
            Ok(h) => h
                .iter()
                .enumerate()
                .map(|(i, s)| (normalize_header(s), i))
                .collect::<HashMap<_, _>>(),
            Err(e) => {
                return CsvParseResult {
                    records: Vec::new(),
                    errors: vec![format!("Invalid CSV header: {}", e)],
                };
            }
        };

        let mut records = Vec::new();
        let mut errors = Vec::new();
        let today = Utc::now().date_naive();

        for (row_idx, row_res) in reader.records().enumerate() {
            let line_no = row_idx + 2;
            let row = match row_res {
                Ok(r) => r,
                Err(e) => {
                    errors.push(format!("Row {}: {}", line_no, e));
                    continue;
                }
            };

            let get = |aliases: &[&str]| -> Option<String> {
                for alias in aliases {
                    if let Some(&idx) = headers.get(*alias) {
                        if let Some(val) = row.get(idx) {
                            let trimmed = val.trim();
                            if !trimmed.is_empty() {
                                return Some(trimmed.to_string());
                            }
                        }
                    }
                }
                None
            };

            let external_id = match get(&["external_id", "product_id", "id", "sku_id", "item_id"]) {
                Some(v) => v,
                None => {
                    errors.push(format!("Row {}: missing product_id/external_id", line_no));
                    continue;
                }
            };

            let title = match get(&["title", "product_name", "name", "ten_san_pham"]) {
                Some(v) => v,
                None => {
                    errors.push(format!("Row {}: missing title/product_name", line_no));
                    continue;
                }
            };

            let price_vnd = match get(&["price_vnd", "price", "gia", "gia_ban"])
                .and_then(|v| parse_i64(&v))
            {
                Some(p) if p > 0 => p,
                _ => {
                    errors.push(format!("Row {}: invalid or missing price_vnd", line_no));
                    continue;
                }
            };

            let snapshot_date = get(&["snapshot_date", "date", "ngay"])
                .and_then(|v| NaiveDate::parse_from_str(&v, "%Y-%m-%d").ok())
                .unwrap_or(today);

            let commission_pct = get(&["commission_pct", "commission_rate", "commission", "hoa_hong"])
                .and_then(|v| parse_pct(&v));

            let total_sold = get(&["total_sold", "sold", "sales", "units_sold", "da_ban"])
                .and_then(|v| parse_i64(&v));

            let gmv_vnd_est = get(&["gmv_vnd_est", "gmv_vnd", "gmv", "revenue"])
                .and_then(|v| parse_i64(&v));

            let active_creators = get(&["active_creators", "creators", "creator_count", "so_creator"])
                .and_then(|v| parse_i64(&v).map(|n| n as i32));

            let video_count = get(&["video_count", "videos"]).and_then(|v| parse_i64(&v).map(|n| n as i32));
            let live_count = get(&["live_count", "lives"]).and_then(|v| parse_i64(&v).map(|n| n as i32));
            let ad_share_pct = get(&["ad_share_pct", "ad_ratio", "ads_pct"]).and_then(|v| parse_pct(&v));
            let stock = get(&["stock", "inventory", "ton_kho"]).and_then(|v| parse_i64(&v).map(|n| n as i32));
            let shop_rating = get(&["shop_rating", "rating"]).and_then(|v| v.replace(',', ".").parse::<f64>().ok());

            records.push(ImportRecord {
                platform: get(&["platform"]).unwrap_or_else(|| "tiktok_shop".to_string()).to_lowercase(),
                region: get(&["region", "market"]).unwrap_or_else(|| "VN".to_string()).to_uppercase(),
                external_id,
                title,
                category_path: get(&["category_path", "category", "nganh_hang"]),
                image_url: get(&["image_url", "image", "thumbnail"]),
                product_url: get(&["product_url", "url", "link"]),
                shop_external_id: get(&["shop_external_id", "shop_id"]),
                shop_name: get(&["shop_name", "shop", "ten_shop"]),
                shop_rating,
                snapshot_date,
                price_vnd,
                commission_pct,
                total_sold,
                gmv_vnd_est,
                active_creators,
                video_count,
                live_count,
                ad_share_pct,
                stock,
            });
        }

        CsvParseResult { records, errors }
    }
}

fn normalize_header(s: &str) -> String {
    s.trim()
        .trim_start_matches('\u{feff}')
        .to_lowercase()
        .replace([' ', '-'], "_")
}

fn parse_i64(raw: &str) -> Option<i64> {
    let cleaned: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if cleaned.is_empty() {
        None
    } else {
        cleaned.parse::<i64>().ok()
    }
}

fn parse_pct(raw: &str) -> Option<f64> {
    let has_percent = raw.contains('%');
    let cleaned = raw.replace('%', "").replace(',', ".").trim().to_string();
    let val = cleaned.parse::<f64>().ok()?;
    if has_percent || val > 1.0 {
        Some((val / 100.0).clamp(0.0, 1.0))
    } else {
        Some(val.clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vn_csv_headers_and_percentages() {
        let data = "\
external_id,title,category,shop_id,shop_name,shop_rating,snapshot_date,price_vnd,commission_pct,total_sold,active_creators,stock
TT-001,Máy ép chậm mini,Gia dụng,SH-01,Shop Gia Dụng Xịn,4.8,2026-12-23,349000,18%,1200,14,450
TT-002,Serum B5 phục hồi,Mỹ phẩm,SH-02,Beauty VN,4.9,2026-12-23,199.000,0.22,850,9,300";
        let res = CsvImportConnector::parse_bytes(data.as_bytes());
        assert!(res.errors.is_empty(), "errors: {:?}", res.errors);
        assert_eq!(res.records.len(), 2);
        assert_eq!(res.records[0].price_vnd, 349_000);
        assert!((res.records[0].commission_pct.unwrap() - 0.18).abs() < 1e-6);
        assert_eq!(res.records[1].price_vnd, 199_000);
        assert!((res.records[1].commission_pct.unwrap() - 0.22).abs() < 1e-6);
    }
}
