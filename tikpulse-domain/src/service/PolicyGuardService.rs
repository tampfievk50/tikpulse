use crate::dto::ContentScript::{PolicyCheckResult, PolicyWarning};

struct PolicyRule {
    keyword: &'static str,
    severity: &'static str,
    reason: &'static str,
    suggestion: &'static str,
}

const VN_POLICY_RULES: &[PolicyRule] = &[
    PolicyRule {
        keyword: "chữa khỏi",
        severity: "high",
        reason: "Khẳng định công dụng điều trị bệnh — dễ bị khóa giỏ hàng/video trên TikTok Shop VN.",
        suggestion: "Thay bằng 'hỗ trợ cải thiện' hoặc chia sẻ trải nghiệm sử dụng cá nhân.",
    },
    PolicyRule {
        keyword: "trị dứt điểm",
        severity: "high",
        reason: "Tuyên bố y tế tuyệt đối bị cấm với mỹ phẩm/TPCN.",
        suggestion: "Dùng 'hỗ trợ làm dịu / hỗ trợ giảm tình trạng'.",
    },
    PolicyRule {
        keyword: "100%",
        severity: "medium",
        reason: "Cam kết tuyệt đối dễ bị đánh dấu quảng cáo phóng đại.",
        suggestion: "Tránh con số tuyệt đối; nói cụ thể về chất liệu hoặc trải nghiệm thực tế.",
    },
    PolicyRule {
        keyword: "cam kết hiệu quả",
        severity: "medium",
        reason: "Cam kết kết quả chắc chắn gây rủi ro vi phạm chính sách nội dung.",
        suggestion: "Dùng 'hiệu quả tùy cơ địa/cách sử dụng, mình dùng thấy...'.",
    },
    PolicyRule {
        keyword: "số 1 việt nam",
        severity: "high",
        reason: "So sánh nhất không có giấy chứng nhận vi phạm Luật Quảng cáo & TikTok Shop VN.",
        suggestion: "Thay bằng 'rất được ưa chuộng' hoặc 'top bán chạy trong shop'.",
    },
    PolicyRule {
        keyword: "tốt nhất thị trường",
        severity: "medium",
        reason: "Tuyên bố so sánh nhất không kiểm chứng được.",
        suggestion: "Tập trung mô tả điểm mạnh cụ thể của sản phẩm.",
    },
    PolicyRule {
        keyword: "inbox zalo",
        severity: "high",
        reason: "Điều hướng giao dịch ra ngoài TikTok Shop bị hạn chế/khóa kênh.",
        suggestion: "Điều hướng người xem bấm vào giỏ hàng góc trái màn hình.",
    },
    PolicyRule {
        keyword: "nhắn tin facebook",
        severity: "high",
        reason: "Điều hướng giao dịch ngoài nền tảng.",
        suggestion: "Giữ lời kêu gọi hành động (CTA) ngay tại giỏ hàng TikTok Shop.",
    },
    PolicyRule {
        keyword: "giảm cân thần tốc",
        severity: "high",
        reason: "Quảng cáo giảm cân cực đoan nằm trong danh sách cấm nghiêm ngặt.",
        suggestion: "Nhấn mạnh lối sống lành mạnh, chế độ ăn uống kết hợp.",
    },
    PolicyRule {
        keyword: "trắng bật tông ngay",
        severity: "medium",
        reason: "Tuyên bố làm trắng tức thì dễ bị kiểm duyệt mỹ phẩm.",
        suggestion: "Nói về độ ẩm, cảm giác dễ chịu và kiên trì sử dụng.",
    },
];

pub struct PolicyGuardService;

impl PolicyGuardService {
    pub fn check(text: &str) -> PolicyCheckResult {
        let lower = text.to_lowercase();
        let warnings: Vec<PolicyWarning> = VN_POLICY_RULES
            .iter()
            .filter(|rule| lower.contains(rule.keyword))
            .map(|rule| PolicyWarning {
                keyword: rule.keyword.to_string(),
                severity: rule.severity.to_string(),
                reason: rule.reason.to_string(),
                suggestion: rule.suggestion.to_string(),
            })
            .collect();

        PolicyCheckResult {
            safe: warnings.iter().all(|w| w.severity != "high"),
            warnings,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_high_risk_vn_policy_terms() {
        let res = PolicyGuardService::check("Serum trị dứt điểm mụn 100%, inbox zalo nhé!");
        assert!(!res.safe);
        assert!(res.warnings.len() >= 3);
    }

    #[test]
    fn passes_clean_affiliate_script() {
        let res = PolicyGuardService::check(
            "Mình dùng máy ép mini này mỗi sáng rất tiện, bấm giỏ hàng góc trái xem ưu đãi nhé.",
        );
        assert!(res.safe);
        assert!(res.warnings.is_empty());
    }
}
