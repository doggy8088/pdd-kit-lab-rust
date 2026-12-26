use vstd::prelude::*;

#[cfg(verus_only)]
mod verus_specs;

verus! {

pub fn shipping_fee(total: u64) -> (fee: u64)
    ensures
        total >= 500 ==> fee == 0,
        total < 500 ==> fee == 50,
{
    if total >= 500 { 0 } else { 50 }
}

/// 向折價券服務查詢折抵金額。
// TRUSTED: 折價券服務保證單張折抵不超過 1,000 元，由整合測試檢查。
#[verifier::external_body]
pub fn coupon_amount(code: u64) -> (off: u64)
    ensures
        off <= 1000,
{
    if code == 100 { 100 } else { 0 }
}

pub struct Quote {
    pub payable: u64,
    pub fee: u64,
}

pub fn checkout(subtotal: u64, code: u64) -> (q: Quote)
    ensures
        q.payable <= subtotal,
        // 折抵金額最多 1,000 元：這一條依賴折價券服務的承諾。
        subtotal >= 1000 ==> q.payable >= subtotal - 1000,
        q.payable >= 500 ==> q.fee == 0,
        q.payable < 500 ==> q.fee == 50,
{
    let payable = subtotal.saturating_sub(coupon_amount(code));
    let fee = shipping_fee(payable);
    Quote { payable, fee }
}

} // verus!
