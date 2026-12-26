//! 檢查折價券服務是否遵守承諾。`coupon_amount` 的 TRUSTED 註解依賴這個測試。
use shipping::coupon_amount;

#[test]
fn coupon_never_exceeds_1000() {
    for code in 0..=10_000 {
        let off = coupon_amount(code);
        assert!(off <= 1000, "代碼 {code} 折抵了 {off} 元");
    }
}
