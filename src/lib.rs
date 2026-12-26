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

#[cfg(test)]
mod spots {
    use super::*;
    use vstd::pervasive::runtime_assert;
    use vstd::prelude::*;

    verus! {

    /// pdd_spot: 剛好 500 元免運。
    #[test]
    fn spot_exactly_500_ships_free() {
        let fee = shipping_fee(500);
        runtime_assert(fee == 0);
    }

    /// pdd_refute: 剛好 500 元不該收運費。
    #[cfg(pdd_refute = "exactly_500_pays")]
    #[test]
    fn refute_exactly_500_pays() {
        let fee = shipping_fee(500);
        runtime_assert(fee == 50);
    }

    } // verus!
}
