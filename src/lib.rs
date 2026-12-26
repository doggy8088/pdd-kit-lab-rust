use vstd::prelude::*;

#[cfg(verus_only)]
mod verus_specs;

verus! {

pub struct Charge {
    pub paid: u64,
    pub refunded: u64,
}

impl Charge {
    /// 退款：核准就累加已退金額，拒絕就維持原狀。
    pub fn refund(&mut self, amount: u64) -> (ok: bool)
        requires
            old(self).refunded <= old(self).paid,
        ensures
            // 核准，若且唯若金額不超過剩餘可退金額。
            ok == (amount <= old(self).paid - old(self).refunded),
            // 核准：已退金額增加這次的金額。
            ok ==> final(self).refunded == old(self).refunded + amount,
            // 拒絕：已退金額不變。
            !ok ==> final(self).refunded == old(self).refunded,
            // 已付金額永遠不變。
            final(self).paid == old(self).paid,
    {
        if self.refunded + amount <= self.paid {
            self.refunded = self.refunded + amount;
            true
        } else {
            false
        }
    }
}

} // verus!
