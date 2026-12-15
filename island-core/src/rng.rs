//! 确定性伪随机数发生器（SplitMix64 + XorShift 派生）。
//!
//! 无人岛剧本含大量随机事件（发牌落位、训练失败、追加稽古、建设附赠 Hint）。
//! 为保证同种子可复现（CRN 配对消方差的前提），本模块提供无依赖的确定性 RNG：

/// 基于 SplitMix64 的确定性 RNG。仅依赖 `u64` 状态，可 `Clone`、可派生子流。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// 以给定种子构造 RNG。
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// 推进一次并返回 `u64` 随机数（SplitMix64）。
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 返回 `[0, upper)` 区间的整数；`upper == 0` 时返回 0。
    pub fn below(&mut self, upper: u64) -> u64 {
        if upper == 0 {
            return 0;
        }
        self.next_u64() % upper
    }

    /// 以 `basis_points`（万分比，0..=10000）概率返回 true。
    pub fn chance_bps(&mut self, basis_points: u32) -> bool {
        if basis_points == 0 {
            return false;
        }
        if basis_points >= 10000 {
            return true;
        }
        self.below(10000) < u64::from(basis_points)
    }

    /// 派生一条独立的确定性子流（用于 CRN 配对：不同动作共享同一主种子派生的槽位）。
    pub fn derive(&self, salt: u64) -> Self {
        Self::new(self.state ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }
}

/// 由主种子派生第 `slot` 个共享随机槽（CRN 配对用）。
pub fn seed_at(master: u64, slot: u64) -> u64 {
    let mut r = Rng::new(master);
    for _ in 0..slot {
        r.next_u64();
    }
    r.next_u64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_sequence() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seeds_diverge() {
        let mut a = Rng::new(1);
        let mut b = Rng::new(2);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn below_respects_upper() {
        let mut r = Rng::new(7);
        for _ in 0..1000 {
            assert!(r.below(6) < 6);
        }
        assert_eq!(r.below(0), 0);
    }

    #[test]
    fn chance_bps_bounds() {
        let mut r = Rng::new(9);
        assert!(!r.chance_bps(0));
        assert!(r.chance_bps(10000));
    }

    #[test]
    fn derive_is_stable() {
        let r = Rng::new(123);
        assert_eq!(r.derive(5), r.derive(5));
        assert_ne!(r.derive(5), r.derive(6));
    }

    #[test]
    fn seed_at_is_stable() {
        assert_eq!(seed_at(100, 3), seed_at(100, 3));
        assert_ne!(seed_at(100, 3), seed_at(100, 4));
    }
}
