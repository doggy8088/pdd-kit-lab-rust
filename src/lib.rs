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

pub struct Quote {
    pub payable: u64,
    pub fee: u64,
}

/// 結帳：先折抵，再計算運費。
pub fn checkout(subtotal: u64, coupon: u64) -> (q: Quote)
    ensures
        // 應付金額是小計扣掉折價券，最低為 0 元。
        q.payable == if coupon <= subtotal { subtotal - coupon } else { 0 },
        // 免運門檻看折抵後的金額。
        q.payable >= 500 ==> q.fee == 0,
        q.payable < 500 ==> q.fee == 50,
{
    let payable = subtotal.saturating_sub(coupon);
    let fee = shipping_fee(subtotal);
    Quote { payable, fee }
}

} // verus!
