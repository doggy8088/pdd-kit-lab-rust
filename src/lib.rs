use vstd::prelude::*;

#[cfg(verus_only)]
mod verus_specs;

verus! {

/// 購物車裡的每個品項都有庫存嗎？
pub fn all_in_stock(stock: &Vec<u64>) -> (ok: bool)
    ensures
        ok == forall|i: int| 0 <= i < stock.len() ==> stock[i] > 0,
{
    let mut n = 0;
    while n < stock.len()
        invariant
            n <= stock.len(),
            forall|i: int| 0 <= i < n ==> stock[i] > 0,
        decreases stock.len() - n,
    {
        if stock[n] == 0 {
            return false;
        }
        n += 1;
    }
    true
}

} // verus!
