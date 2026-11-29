//! 버로우즈–휠러 변환(BWT).
//!
//! 텍스트 끝에 감시 문자 0을 붙인다고 보고, 본문에는 0 바이트가
//! 없어야 한다. 출력 BWT에는 감시 문자 0이 정확히 한 번 나온다.

/// 감시 문자가 붙은 텍스트의 접미사 배열(접두사 배가, O(n log^2 n)).
/// 마지막 원소가 감시 문자다.
pub fn suffix_array(t: &[u8]) -> Vec<usize> {
    let n = t.len();
    let mut sa: Vec<usize> = (0..n).collect();
    let mut rank: Vec<usize> = t.iter().map(|&c| c as usize).collect();
    let mut tmp = vec![0usize; n];
    let mut k = 1;
    loop {
        let key =
            |i: usize| (rank[i], rank.get(i + k).map_or(0, |r| r + 1));
        sa.sort_by_key(|&i| key(i));
        tmp[sa[0]] = 0;
        for w in 1..n {
            let inc = (key(sa[w]) != key(sa[w - 1])) as usize;
            tmp[sa[w]] = tmp[sa[w - 1]] + inc;
        }
        std::mem::swap(&mut rank, &mut tmp);
        if n == 0 || rank[sa[n - 1]] == n - 1 {
            return sa;
        }
        k *= 2;
    }
}

/// 텍스트에 감시 문자 0을 붙인 사본. 본문의 0은 거부한다.
pub fn with_sentinel(text: &[u8]) -> Result<Vec<u8>, &'static str> {
    if text.contains(&0) {
        return Err("본문에 감시 문자(0)가 있다");
    }
    let mut t = text.to_vec();
    t.push(0);
    Ok(t)
}

/// BWT[i] = T[SA[i] - 1] (SA[i] = 0 이면 마지막 글자).
pub fn bwt_from_sa(t: &[u8], sa: &[usize]) -> Vec<u8> {
    let n = t.len();
    sa.iter().map(|&p| t[(p + n - 1) % n]).collect()
}

/// 텍스트 → BWT. O(n log^2 n) (접미사 배열 구성이 지배).
pub fn bwt(text: &[u8]) -> Result<Vec<u8>, &'static str> {
    let t = with_sentinel(text)?;
    let sa = suffix_array(&t);
    Ok(bwt_from_sa(&t, &sa))
}

/// 회전 행렬을 직접 정렬하는 나이브 BWT. O(n^2 log n), 테스트용.
pub fn bwt_naive(text: &[u8]) -> Vec<u8> {
    let mut t = text.to_vec();
    t.push(0);
    let n = t.len();
    let mut rots: Vec<Vec<u8>> = (0..n)
        .map(|i| t[i..].iter().chain(&t[..i]).copied().collect())
        .collect();
    rots.sort();
    rots.iter().map(|r| r[n - 1]).collect()
}

/// LF 매핑으로 BWT를 되돌린다. O(n + σ).
///
/// LF(i) = C[L[i]] + (L[0..i]에서 L[i]의 개수). 감시 문자 행(0행)
/// 에서 출발해 LF를 따라가면 텍스트를 뒤에서부터 읽는다.
pub fn inverse(l: &[u8]) -> Vec<u8> {
    let n = l.len();
    let mut cnt = [0usize; 256];
    let mut occ = vec![0usize; n];
    for (i, &c) in l.iter().enumerate() {
        occ[i] = cnt[c as usize];
        cnt[c as usize] += 1;
    }
    let mut c_arr = [0usize; 256];
    let mut sum = 0;
    for c in 0..256 {
        c_arr[c] = sum;
        sum += cnt[c];
    }
    let mut out = vec![0u8; n.saturating_sub(1)];
    let mut row = 0; // 0행 = 감시 문자로 시작하는 회전
    for k in (0..out.len()).rev() {
        let c = l[row];
        out[k] = c;
        row = c_arr[c as usize] + occ[row];
    }
    out
}

/// 앞으로 옮기기(move-to-front) 부호화. BWT 뒤에 붙이면 같은 글자
/// 덩어리가 작은 수(대부분 0)로 바뀌어 엔트로피 부호화가 쉬워진다.
pub fn mtf(data: &[u8]) -> Vec<u8> {
    let mut table: Vec<u8> = (0..=255).collect();
    data.iter()
        .map(|&c| {
            let pos = table.iter().position(|&x| x == c).unwrap();
            table.remove(pos);
            table.insert(0, c);
            pos as u8
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Rng;

    #[test]
    fn banana() {
        assert_eq!(bwt(b"banana").unwrap(), b"annb\0aa".to_vec());
        assert_eq!(inverse(b"annb\0aa"), b"banana".to_vec());
        assert!(bwt(b"a\0b").is_err());
        assert_eq!(bwt(b"").unwrap(), vec![0]);
        assert_eq!(inverse(&[0]), Vec::<u8>::new());
    }

    #[test]
    fn random_roundtrip() {
        let rng = Rng::new(2024);
        for _ in 0..300 {
            let t =
                rng.text(rng.below(80) as usize, 1 + rng.below(4) as u8);
            let b = bwt(&t).unwrap();
            assert_eq!(b, bwt_naive(&t));
            assert_eq!(inverse(&b), t);
        }
    }

    #[test]
    fn mtf_clusters() {
        let t: Vec<u8> = b"abracadabra ".repeat(50);
        let m = mtf(&bwt(&t).unwrap());
        let zeros = m.iter().filter(|&&x| x == 0).count();
        // BWT 뒤 MTF는 0이 압도적으로 많다.
        assert!(zeros * 2 > m.len());
    }
}
