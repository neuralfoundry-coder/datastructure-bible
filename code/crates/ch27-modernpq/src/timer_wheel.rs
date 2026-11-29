//! 계층형 타이머 휠(hierarchical timing wheel,
//! Varghese–Lauck 1987). 시계의 초침·분침·시침처럼 칸 64개짜리
//! 바퀴를 여러 층 둔다. 먼 타이머는 위층에 두었다가 시간이
//! 다가오면 아래층으로 "내려보낸다"(cascade).

const BITS: u32 = 6;
const SLOTS: usize = 1 << BITS; // 64
const LEVELS: usize = 4; // 64^4 = 2^24 틱까지 바퀴 안에 둔다.

/// 타이머 번호. 취소에 쓴다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TimerId(usize);

/// 계층형 타이머 휠.
///
/// - insert, cancel: O(1)
/// - advance: 틱당 O(1) + 만료·내려보낸 타이머 수
pub struct TimerWheel<V> {
    now: u64,
    wheels: Vec<Vec<Vec<usize>>>,
    /// 2^24 틱보다 먼 타이머.
    overflow: Vec<usize>,
    /// 타이머 저장소. 취소되거나 만료되면 None.
    slab: Vec<Option<(u64, V)>>,
    len: usize,
}

impl<V> Default for TimerWheel<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V> TimerWheel<V> {
    /// 시각 0에서 시작하는 빈 휠.
    pub fn new() -> Self {
        TimerWheel {
            now: 0,
            wheels: (0..LEVELS)
                .map(|_| (0..SLOTS).map(|_| Vec::new()).collect())
                .collect(),
            overflow: Vec::new(),
            slab: Vec::new(),
            len: 0,
        }
    }

    /// 현재 시각(틱).
    pub fn now(&self) -> u64 {
        self.now
    }

    /// 대기 중인 타이머 수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 만료 시각 t를 now와 비교해 놓을 층과 칸을 정한다.
    /// 두 시각이 처음 달라지는 6비트 자리가 곧 층이다.
    fn place(&mut self, id: usize) {
        let t = self.slab[id].as_ref().unwrap().0;
        let diff = t ^ self.now;
        let level = if diff == 0 {
            0
        } else {
            ((63 - diff.leading_zeros()) / BITS) as usize
        };
        if level >= LEVELS {
            self.overflow.push(id);
        } else {
            let slot =
                ((t >> (BITS as usize * level)) as usize) & (SLOTS - 1);
            self.wheels[level][slot].push(id);
        }
    }

    /// `at` 틱에 만료할 타이머를 건다. 과거 시각이면 다음 틱에
    /// 만료한다.
    pub fn insert(&mut self, at: u64, v: V) -> TimerId {
        let at = at.max(self.now + 1);
        let id = self.slab.len();
        self.slab.push(Some((at, v)));
        self.place(id);
        self.len += 1;
        TimerId(id)
    }

    /// 타이머를 취소한다. 칸 목록에서는 게으르게(만날 때) 지운다.
    pub fn cancel(&mut self, id: TimerId) -> Option<V> {
        let (_, v) = self.slab.get_mut(id.0)?.take()?;
        self.len -= 1;
        Some(v)
    }

    /// 한 틱 전진하고 이번 틱에 만료한 타이머를 `out`에 넣는다.
    fn tick(&mut self, out: &mut Vec<(u64, TimerId, V)>) {
        self.now += 1;
        // 아래 자리가 모두 0이 된 층들을 위층부터 내려보낸다.
        let mut top = 0;
        while top + 1 < LEVELS
            && self.now & ((1u64 << (BITS as usize * (top + 1))) - 1) == 0
        {
            top += 1;
        }
        if top + 1 == LEVELS
            && self.now & ((1u64 << (BITS as usize * LEVELS)) - 1) == 0
        {
            for id in std::mem::take(&mut self.overflow) {
                if self.slab[id].is_some() {
                    self.place(id);
                }
            }
        }
        for level in (1..=top).rev() {
            let shift = BITS as usize * level;
            let slot = ((self.now >> shift) as usize) & (SLOTS - 1);
            for id in std::mem::take(&mut self.wheels[level][slot]) {
                if self.slab[id].is_some() {
                    self.place(id);
                }
            }
        }
        let slot = (self.now as usize) & (SLOTS - 1);
        let mut due = std::mem::take(&mut self.wheels[0][slot]);
        due.sort_unstable();
        for id in due {
            if let Some((t, v)) = self.slab[id].take() {
                debug_assert_eq!(t, self.now);
                self.len -= 1;
                out.push((t, TimerId(id), v));
            }
        }
    }

    /// 시각 `to`까지 전진하며 만료한 타이머를 (시각, 번호) 순으로
    /// 돌려준다.
    pub fn advance(&mut self, to: u64) -> Vec<(u64, TimerId, V)> {
        let mut out = Vec::new();
        while self.now < to {
            self.tick(&mut out);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn random_against_btreemap() {
        let mut rng = Rng(31);
        let mut w = TimerWheel::new();
        let mut m: BTreeMap<(u64, TimerId), u64> = BTreeMap::new();
        let mut ids: Vec<(u64, TimerId)> = Vec::new();
        for step in 0..20_000u64 {
            match rng.next() % 10 {
                0..=5 => {
                    // 짧은 타이머 위주, 가끔 층을 넘는 긴 타이머.
                    let d = match rng.next() % 20 {
                        0 => rng.next() % (1 << 26),
                        1..=3 => rng.next() % (1 << 14),
                        _ => rng.next() % 200,
                    };
                    let at = (w.now() + d).max(w.now() + 1);
                    let id = w.insert(at, step);
                    m.insert((at, id), step);
                    ids.push((at, id));
                }
                6 if !ids.is_empty() => {
                    let i = (rng.next() as usize) % ids.len();
                    let key = ids.swap_remove(i);
                    assert_eq!(w.cancel(key.1), m.remove(&key));
                }
                _ => {
                    let to = w.now() + rng.next() % 300;
                    let got = w.advance(to);
                    let mut want = Vec::new();
                    while let Some((&(t, id), _)) = m.first_key_value() {
                        if t > to {
                            break;
                        }
                        let v = m.remove(&(t, id)).unwrap();
                        want.push((t, id, v));
                    }
                    assert_eq!(got, want);
                }
            }
            assert_eq!(w.len(), m.len());
        }
        // 남은 타이머를 모두 만료시킨다(오버플로 포함).
        let last = m.keys().last().map_or(0, |k| k.0);
        let got = w.advance(last);
        let want: Vec<_> =
            m.into_iter().map(|((t, id), v)| (t, id, v)).collect();
        assert_eq!(got, want);
        assert!(w.is_empty());
    }

    #[test]
    fn overflow_timer_fires_on_time() {
        let mut w = TimerWheel::new();
        let far = (1u64 << 24) * 3 + 12_345;
        let id = w.insert(far, "far");
        assert!(w.advance(far - 1).is_empty());
        assert_eq!(w.advance(far), vec![(far, id, "far")]);
        assert_eq!(w.cancel(id), None);
    }
}
