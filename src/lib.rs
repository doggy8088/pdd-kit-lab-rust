use vstd::prelude::*;

#[cfg(verus_only)]
mod verus_specs;

verus! {

/// 運費規則：滿 500 元免運，否則運費 50 元。
pub fn shipping_fee(total: u64) -> (fee: u64)
    ensures
        // 滿 500 元免運。
        total >= 500 ==> fee == 0,
        // 未滿 500 元，運費 50 元。
        total < 500 ==> fee == 50,
{
    if total >= 500 { 0 } else { 50 }
}

} // verus!
