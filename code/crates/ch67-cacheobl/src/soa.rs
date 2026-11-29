//! 구조체의 배열(AoS)과 배열의 구조체(SoA).

/// 입자 하나(AoS의 원소). 64바이트.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Particle {
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub mass: f64,
    pub id: u64,
}

/// 같은 자료를 필드별 배열로 나눈 SoA.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Particles {
    pub pos: [Vec<f64>; 3],
    pub vel: [Vec<f64>; 3],
    pub mass: Vec<f64>,
    pub id: Vec<u64>,
}

impl Particles {
    pub fn len(&self) -> usize {
        self.id.len()
    }
    pub fn is_empty(&self) -> bool {
        self.id.is_empty()
    }
    /// O(1) 분할 상환.
    pub fn push(&mut self, p: Particle) {
        for k in 0..3 {
            self.pos[k].push(p.pos[k]);
            self.vel[k].push(p.vel[k]);
        }
        self.mass.push(p.mass);
        self.id.push(p.id);
    }
    /// i번째 입자를 다시 조립한다. O(1).
    pub fn get(&self, i: usize) -> Option<Particle> {
        (i < self.len()).then(|| Particle {
            pos: [self.pos[0][i], self.pos[1][i], self.pos[2][i]],
            vel: [self.vel[0][i], self.vel[1][i], self.vel[2][i]],
            mass: self.mass[i],
            id: self.id[i],
        })
    }
    /// 순서를 지키지 않는 O(1) 삭제(마지막 원소로 메운다).
    pub fn swap_remove(&mut self, i: usize) -> Particle {
        let p = self.get(i).expect("범위 안");
        for k in 0..3 {
            self.pos[k].swap_remove(i);
            self.vel[k].swap_remove(i);
        }
        self.mass.swap_remove(i);
        self.id.swap_remove(i);
        p
    }
}

impl FromIterator<Particle> for Particles {
    fn from_iter<I: IntoIterator<Item = Particle>>(it: I) -> Self {
        let mut s = Particles::default();
        for p in it {
            s.push(p);
        }
        s
    }
}

/// 총질량(AoS). 원소마다 64바이트 줄 하나를 통째로 읽는다.
pub fn total_mass_aos(ps: &[Particle]) -> f64 {
    ps.iter().map(|p| p.mass).sum()
}

/// 총질량(SoA). 연속한 f64 배열만 읽는다.
pub fn total_mass_soa(ps: &Particles) -> f64 {
    ps.mass.iter().sum()
}

/// 위치 갱신 pos += vel * dt (AoS).
pub fn step_aos(ps: &mut [Particle], dt: f64) {
    for p in ps {
        for k in 0..3 {
            p.pos[k] += p.vel[k] * dt;
        }
    }
}

/// 위치 갱신 (SoA). 각 축이 독립 배열이라 벡터화하기 쉽다.
pub fn step_soa(ps: &mut Particles, dt: f64) {
    for k in 0..3 {
        let (pos, vel) = (&mut ps.pos[k], &ps.vel[k]);
        for (x, v) in pos.iter_mut().zip(vel) {
            *x += v * dt;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cachesim::CacheSim;
    use crate::Rng;

    fn gen(r: &mut Rng, n: usize) -> Vec<Particle> {
        (0..n)
            .map(|i| {
                let mut f = || (r.below(1000) as f64) / 8.0;
                Particle {
                    pos: [f(), f(), f()],
                    vel: [f(), f(), f()],
                    mass: f(),
                    id: i as u64,
                }
            })
            .collect()
    }

    #[test]
    fn layout_size() {
        assert_eq!(std::mem::size_of::<Particle>(), 64);
    }

    #[test]
    fn aos_and_soa_agree() {
        let mut r = Rng::new(9);
        let mut aos = gen(&mut r, 1000);
        let mut soa: Particles = aos.iter().copied().collect();
        assert_eq!(total_mass_aos(&aos), total_mass_soa(&soa));
        step_aos(&mut aos, 0.5);
        step_soa(&mut soa, 0.5);
        for (i, p) in aos.iter().enumerate() {
            assert_eq!(soa.get(i), Some(*p));
        }
        assert_eq!(soa.get(1000), None);
    }

    #[test]
    fn random_ops_against_vec() {
        let mut r = Rng::new(11);
        let mut aos: Vec<Particle> = Vec::new();
        let mut soa = Particles::default();
        for step in 0..5000 {
            if aos.is_empty() || r.below(3) > 0 {
                let p = gen(&mut r, 1)[0];
                let p = Particle { id: step, ..p };
                aos.push(p);
                soa.push(p);
            } else {
                let i = r.below(aos.len() as u64) as usize;
                assert_eq!(aos.swap_remove(i), soa.swap_remove(i));
            }
            assert_eq!(aos.len(), soa.len());
        }
        let back: Vec<Particle> =
            (0..soa.len()).map(|i| soa.get(i).unwrap()).collect();
        assert_eq!(back, aos);
    }

    /// 질량만 읽을 때 SoA의 미스는 AoS의 1/8 정도다.
    #[test]
    fn soa_mass_scan_misses() {
        let n = 10_000;
        let (mut a, mut s) =
            (CacheSim::new(4096, 64), CacheSim::new(4096, 64));
        for i in 0..n {
            a.access(i * 64 + 48); // mass 필드 오프셋 48
            s.access(i * 8);
        }
        assert_eq!(a.misses, n as u64);
        assert_eq!(s.misses, (n / 8) as u64);
    }
}
