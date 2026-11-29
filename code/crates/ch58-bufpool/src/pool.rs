//! 버퍼 풀: 디스크 페이지를 메모리 프레임에 캐시한다.
use crate::page::{SlottedPage, PAGE_SIZE};
use crate::replacer::Replacer;
use std::collections::HashMap;

pub type PageId = u32;

/// 블록 장치 추상화. 페이지 단위로만 읽고 쓴다.
pub trait Disk {
    fn read(&mut self, pid: PageId, buf: &mut [u8; PAGE_SIZE]);
    fn write(&mut self, pid: PageId, buf: &[u8; PAGE_SIZE]);
}

/// 메모리 위의 가짜 디스크. 읽기·쓰기 횟수를 센다.
#[derive(Default)]
pub struct MemDisk {
    pub pages: HashMap<PageId, Box<[u8; PAGE_SIZE]>>,
    pub reads: u64,
    pub writes: u64,
}

impl Disk for MemDisk {
    fn read(&mut self, pid: PageId, buf: &mut [u8; PAGE_SIZE]) {
        self.reads += 1;
        match self.pages.get(&pid) {
            Some(p) => buf.copy_from_slice(&p[..]),
            None => *buf = *SlottedPage::new().data,
        }
    }
    fn write(&mut self, pid: PageId, buf: &[u8; PAGE_SIZE]) {
        self.writes += 1;
        self.pages.insert(pid, Box::new(*buf));
    }
}

struct Frame {
    pid: Option<PageId>,
    page: SlottedPage,
    pins: u32,
    dirty: bool,
}

/// 고정 크기 버퍼 풀. 교체 정책 `R`은 제네릭이다.
pub struct BufferPool<D: Disk, R: Replacer> {
    frames: Vec<Frame>,
    table: HashMap<PageId, usize>,
    free: Vec<usize>,
    repl: R,
    pub disk: D,
    pub hits: u64,
    pub misses: u64,
}

impl<D: Disk, R: Replacer> BufferPool<D, R> {
    pub fn new(n: usize, disk: D, repl: R) -> Self {
        BufferPool {
            frames: (0..n)
                .map(|_| Frame {
                    pid: None,
                    page: SlottedPage::new(),
                    pins: 0,
                    dirty: false,
                })
                .collect(),
            table: HashMap::new(),
            free: (0..n).rev().collect(),
            repl,
            disk,
            hits: 0,
            misses: 0,
        }
    }

    /// 페이지를 고정하고 프레임 번호를 돌려준다. 모든 프레임이
    /// 고정되어 있으면 `None`. 적중 $O(1)$, 실패 시 디스크 I/O.
    pub fn fetch(&mut self, pid: PageId) -> Option<usize> {
        if let Some(&f) = self.table.get(&pid) {
            self.hits += 1;
            let fr = &mut self.frames[f];
            fr.pins += 1;
            self.repl.access(f);
            self.repl.set_evictable(f, false);
            return Some(f);
        }
        self.misses += 1;
        let f = match self.free.pop() {
            Some(f) => f,
            None => self.repl.evict()?,
        };
        let fr = &mut self.frames[f];
        if let Some(old) = fr.pid.take() {
            if fr.dirty {
                // 쫓겨나는 더티 페이지는 먼저 디스크에 쓴다.
                self.disk.write(old, &fr.page.data);
            }
            self.table.remove(&old);
        }
        self.disk.read(pid, &mut fr.page.data);
        fr.pid = Some(pid);
        fr.pins = 1;
        fr.dirty = false;
        self.table.insert(pid, f);
        self.repl.access(f);
        self.repl.set_evictable(f, false);
        Some(f)
    }

    /// 고정을 하나 푼다. `dirty`면 더티 표시를 남긴다.
    pub fn unpin(&mut self, f: usize, dirty: bool) {
        let fr = &mut self.frames[f];
        assert!(fr.pins > 0, "고정되지 않은 프레임 해제");
        fr.pins -= 1;
        fr.dirty |= dirty;
        if fr.pins == 0 {
            self.repl.set_evictable(f, true);
        }
    }

    pub fn page(&self, f: usize) -> &SlottedPage {
        &self.frames[f].page
    }

    /// 쓰기 접근. 호출자는 `unpin(f, true)`로 돌려줘야 한다.
    pub fn page_mut(&mut self, f: usize) -> &mut SlottedPage {
        assert!(self.frames[f].pins > 0);
        &mut self.frames[f].page
    }

    /// 모든 더티 페이지를 디스크에 쓴다(체크포인트의 일부).
    pub fn flush_all(&mut self) {
        for fr in &mut self.frames {
            if let (Some(pid), true) = (fr.pid, fr.dirty) {
                self.disk.write(pid, &fr.page.data);
                fr.dirty = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::SlotId;
    use crate::replacer::{Clock, Lru};
    use crate::Rng;

    fn run<R: Replacer>(repl: R) {
        let mut rng = Rng::new(42);
        let mut bp = BufferPool::new(8, MemDisk::default(), repl);
        let mut model: HashMap<(PageId, SlotId), Vec<u8>> = HashMap::new();
        for i in 0..20_000u32 {
            let pid = rng.below(40) as PageId;
            let f = bp.fetch(pid).expect("고정된 프레임 없음");
            if rng.below(2) == 0 {
                let rec = i.to_le_bytes().repeat(1 + rng.below(8) as usize);
                if let Some(s) = bp.page_mut(f).insert(&rec) {
                    model.insert((pid, s), rec);
                    bp.unpin(f, true);
                } else {
                    bp.unpin(f, false);
                }
            } else {
                for ((p, s), v) in &model {
                    if *p == pid {
                        assert_eq!(bp.page(f).get(*s), Some(&v[..]));
                    }
                }
                let del: Vec<_> =
                    model.keys().filter(|k| k.0 == pid).copied().collect();
                if let Some(k) = del.first() {
                    assert!(bp.page_mut(f).delete(k.1));
                    model.remove(k);
                    bp.unpin(f, true);
                } else {
                    bp.unpin(f, false);
                }
            }
        }
        bp.flush_all();
        for ((p, s), v) in &model {
            let mut b = SlottedPage::new();
            bp.disk.read(*p, &mut b.data);
            assert_eq!(b.get(*s), Some(&v[..]));
        }
    }

    #[test]
    fn random_lru() {
        run(Lru::new(8));
    }
    #[test]
    fn random_clock() {
        run(Clock::new(8));
    }

    #[test]
    fn all_pinned() {
        let mut bp = BufferPool::new(2, MemDisk::default(), Lru::new(2));
        let a = bp.fetch(1).unwrap();
        let _b = bp.fetch(2).unwrap();
        assert_eq!(bp.fetch(3), None);
        bp.unpin(a, false);
        assert!(bp.fetch(3).is_some());
    }

    /// 순차 범람: 큰 스캔 한 번이 LRU 캐시의 핫 페이지를 모두 밀어낸다.
    #[test]
    fn sequential_flooding() {
        let mut bp = BufferPool::new(10, MemDisk::default(), Lru::new(10));
        let touch = |bp: &mut BufferPool<MemDisk, Lru>, p| {
            let f = bp.fetch(p).unwrap();
            bp.unpin(f, false);
        };
        for _ in 0..3 {
            for p in 0..5 {
                touch(&mut bp, p);
            }
        }
        for p in 100..120 {
            touch(&mut bp, p);
        }
        let before = bp.misses;
        for p in 0..5 {
            touch(&mut bp, p);
        }
        assert_eq!(bp.misses - before, 5, "핫 페이지가 모두 밀려남");
    }
}
