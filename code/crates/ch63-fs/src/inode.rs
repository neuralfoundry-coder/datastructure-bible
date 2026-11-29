//! 유닉스식 아이노드: 직접 블록 12개 + 단일·이중 간접 블록.
//! 블록 장치는 메모리 안 블록 배열로 흉내 낸다.

/// 블록 크기(바이트). 작게 잡아 간접 블록이 금방 쓰이게 한다.
pub const BLOCK: usize = 64;
/// 간접 블록 하나에 든 포인터 수(u32 포인터).
pub const PTRS: usize = BLOCK / 4;
pub const NDIRECT: usize = 12;

/// 블록 번호 0은 "할당 안 됨"(구멍)을 뜻한다.
type Bno = u32;

/// 블록 장치와 할당 비트맵.
#[derive(Debug)]
pub struct Disk {
    blocks: Vec<[u8; BLOCK]>,
    used: Vec<bool>,
}

impl Disk {
    pub fn new(nblocks: usize) -> Self {
        let mut used = vec![false; nblocks];
        used[0] = true; // 0번은 예약.
        Disk {
            blocks: vec![[0; BLOCK]; nblocks],
            used,
        }
    }

    /// 첫 빈 블록을 할당한다. O(블록 수). 꽉 차면 `None`.
    fn alloc(&mut self) -> Option<Bno> {
        let i = self.used.iter().position(|u| !u)?;
        self.used[i] = true;
        self.blocks[i] = [0; BLOCK];
        Some(i as Bno)
    }

    pub fn free_blocks(&self) -> usize {
        self.used.iter().filter(|u| !**u).count()
    }

    fn ptr(&self, b: Bno, i: usize) -> Bno {
        let s = &self.blocks[b as usize][i * 4..i * 4 + 4];
        u32::from_le_bytes(s.try_into().unwrap())
    }

    fn set_ptr(&mut self, b: Bno, i: usize, v: Bno) {
        self.blocks[b as usize][i * 4..i * 4 + 4]
            .copy_from_slice(&v.to_le_bytes());
    }
}

/// 아이노드. 실제 파일 시스템은 여기에 소유자, 권한, 시각 등을 둔다.
#[derive(Debug, Default, Clone)]
pub struct Inode {
    pub size: u64,
    direct: [Bno; NDIRECT],
    single: Bno,
    double: Bno,
}

/// 파일이 가질 수 있는 최대 블록 수.
pub const MAX_BLOCKS: usize = NDIRECT + PTRS + PTRS * PTRS;

#[derive(Debug, PartialEq, Eq)]
pub enum FsError {
    NoSpace,
    TooBig,
}

impl Inode {
    /// 논리 블록 `n`의 물리 블록. `alloc`이면 없을 때 만든다.
    /// 간접 단계마다 블록 하나를 읽으므로 최대 3번 접근.
    fn bmap(
        &mut self,
        d: &mut Disk,
        n: usize,
        alloc: bool,
    ) -> Result<Bno, FsError> {
        if n < NDIRECT {
            if self.direct[n] == 0 && alloc {
                self.direct[n] = d.alloc().ok_or(FsError::NoSpace)?;
            }
            return Ok(self.direct[n]);
        }
        let n = n - NDIRECT;
        if n < PTRS {
            let ind = get_or_alloc(d, &mut self.single, alloc)?;
            return slot(d, ind, n, alloc);
        }
        let n = n - PTRS;
        if n < PTRS * PTRS {
            let top = get_or_alloc(d, &mut self.double, alloc)?;
            let mid = slot(d, top, n / PTRS, alloc)?;
            return slot(d, mid, n % PTRS, alloc);
        }
        Err(FsError::TooBig)
    }

    /// `off`부터 `data`를 쓴다. 필요한 블록만 할당한다.
    pub fn write(
        &mut self,
        d: &mut Disk,
        off: u64,
        data: &[u8],
    ) -> Result<(), FsError> {
        let end =
            off.checked_add(data.len() as u64).ok_or(FsError::TooBig)?;
        if end > (MAX_BLOCKS * BLOCK) as u64 {
            return Err(FsError::TooBig);
        }
        let mut pos = off as usize;
        let mut src = data;
        while !src.is_empty() {
            let (bn, bo) = (pos / BLOCK, pos % BLOCK);
            let k = (BLOCK - bo).min(src.len());
            let b = self.bmap(d, bn, true)?;
            d.blocks[b as usize][bo..bo + k].copy_from_slice(&src[..k]);
            pos += k;
            src = &src[k..];
        }
        self.size = self.size.max(end);
        Ok(())
    }

    /// `off`부터 최대 `len`바이트. 구멍은 0으로 읽힌다.
    pub fn read(&mut self, d: &mut Disk, off: u64, len: usize) -> Vec<u8> {
        let end = (off.saturating_add(len as u64)).min(self.size);
        let mut out = Vec::new();
        let mut pos = off;
        while pos < end {
            let (bn, bo) = ((pos as usize) / BLOCK, (pos as usize) % BLOCK);
            let k = (BLOCK - bo).min((end - pos) as usize);
            match self.bmap(d, bn, false) {
                Ok(b) if b != 0 => {
                    out.extend_from_slice(&d.blocks[b as usize][bo..bo + k])
                }
                _ => out.extend(std::iter::repeat(0).take(k)),
            }
            pos += k as u64;
        }
        out
    }
}

fn get_or_alloc(
    d: &mut Disk,
    p: &mut Bno,
    alloc: bool,
) -> Result<Bno, FsError> {
    if *p == 0 && alloc {
        *p = d.alloc().ok_or(FsError::NoSpace)?;
    }
    Ok(*p)
}

/// 간접 블록 `ind`의 `i`번 칸. `ind`가 0(구멍)이면 0.
fn slot(
    d: &mut Disk,
    ind: Bno,
    i: usize,
    alloc: bool,
) -> Result<Bno, FsError> {
    if ind == 0 {
        return Ok(0);
    }
    let mut v = d.ptr(ind, i);
    if v == 0 && alloc {
        v = d.alloc().ok_or(FsError::NoSpace)?;
        d.set_ptr(ind, i, v);
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn sparse_file_uses_few_blocks() {
        let mut d = Disk::new(4096);
        let free0 = d.free_blocks();
        let mut ino = Inode::default();
        // 이중 간접 영역 끝 가까이에 1바이트만 쓴다.
        let off = ((MAX_BLOCKS - 1) * BLOCK) as u64;
        ino.write(&mut d, off, b"z").unwrap();
        // 데이터 1 + 이중 간접 2 = 3블록만 쓴다.
        assert_eq!(free0 - d.free_blocks(), 3);
        assert_eq!(ino.read(&mut d, off - 2, 10), vec![0, 0, b'z']);
        assert_eq!(
            ino.write(&mut d, off + BLOCK as u64, b"x"),
            Err(FsError::TooBig)
        );
    }

    #[test]
    fn disk_full() {
        let mut d = Disk::new(5);
        let mut ino = Inode::default();
        let r = ino.write(&mut d, 0, &[1u8; BLOCK * 10]);
        assert_eq!(r, Err(FsError::NoSpace));
    }

    #[test]
    fn random_against_vec() {
        let mut r = Rng(17);
        for _ in 0..40 {
            let mut d = Disk::new(1 << 13);
            let mut ino = Inode::default();
            let mut model: Vec<u8> = Vec::new();
            let limit = (MAX_BLOCKS * BLOCK) as u64;
            for _ in 0..200 {
                let off = if r.below(4) == 0 {
                    r.below(limit - 300)
                } else {
                    r.below(model.len() as u64 + 1).min(limit - 300)
                };
                let n = r.below(300) as usize;
                let data: Vec<u8> =
                    (0..n).map(|_| r.next() as u8).collect();
                ino.write(&mut d, off, &data).unwrap();
                let end = off as usize + n;
                if model.len() < end {
                    model.resize(end, 0);
                }
                model[off as usize..end].copy_from_slice(&data);
                let q = r.below(model.len() as u64 + 10);
                let len = r.below(500) as usize;
                let lo = (q as usize).min(model.len());
                let hi = (lo + len).min(model.len());
                assert_eq!(
                    ino.read(&mut d, q, len),
                    model[lo..hi].to_vec()
                );
            }
            assert_eq!(ino.size as usize, model.len());
        }
    }
}
