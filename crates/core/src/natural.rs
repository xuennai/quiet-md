//! Titles in the order the Finder lists names: numbers by their value
//! (`第2章` before `第10章`), letters whatever their case; the rest by code
//! point as before.

use std::cmp::Ordering;

/// A digit's value: ASCII and full-width (as typed with a Chinese input method).
fn digit(c: char) -> Option<u32> {
    match c {
        '0'..='9' => Some(c as u32 - '0' as u32),
        '０'..='９' => Some(c as u32 - '０' as u32),
        _ => None,
    }
}

/// `a` against `b` the Finder's way. Names that only differ in what that
/// passes over (`01` and `1`, `A` and `a`) are then told apart as written,
/// so the order is total and stable.
pub fn cmp(a: &str, b: &str) -> Ordering {
    let (x, y): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (mut i, mut j) = (0, 0);
    while i < x.len() && j < y.len() {
        if digit(x[i]).is_some() && digit(y[j]).is_some() {
            let run = |s: &[char], k: usize| { let mut e = k; while e < s.len() && digit(s[e]).is_some() { e += 1; } e };
            let (ei, ej) = (run(&x, i), run(&y, j));
            // The value: without leading zeros, more digits is more, then digit by digit.
            let sig = |s: &[char]| { let z = s.iter().take_while(|c| digit(**c) == Some(0)).count(); s[z..].iter().map(|c| digit(*c).unwrap()).collect::<Vec<_>>() };
            let (p, q) = (sig(&x[i..ei]), sig(&y[j..ej]));
            let o = p.len().cmp(&q.len()).then_with(|| p.cmp(&q));
            if o != Ordering::Equal { return o }
            (i, j) = (ei, ej);
            continue;
        }
        // Full-width digits must also compare like ASCII digits against
        // letters. Otherwise 2 < A < １ < 2 makes the order cyclic.
        let key = |c: char| digit(c).map_or(c, |d| char::from(b'0' + d as u8)).to_lowercase();
        let o = key(x[i]).cmp(key(y[j]));
        if o != Ordering::Equal { return o }
        i += 1;
        j += 1;
    }
    (x.len() - i).cmp(&(y.len() - j)).then_with(|| a.cmp(b))
}

#[cfg(test)]
mod tests {
    use super::cmp;

    fn sorted(names: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = names.iter().map(|s| s.to_string()).collect();
        v.sort_by(|a, b| cmp(a, b));
        v
    }

    #[test]
    fn mixed_width_digits_and_letters_have_a_total_order() {
        assert_eq!(sorted(&["Ａ", "2", "A", "１", "1", "中"]), ["1", "１", "2", "A", "中", "Ａ"]);
        let names = ["a2", "a２", "a", "aA", "a01", "a１", "a2a", "a０", "a!", "a中"];
        for a in names {
            for b in names {
                for c in names {
                    if cmp(a, b).is_le() && cmp(b, c).is_le() { assert!(cmp(a, c).is_le(), "{a:?} {b:?} {c:?}"); }
                }
            }
        }
    }

    #[test]
    fn numbers_by_value_letters_in_any_case() {
        assert_eq!(sorted(&["第10章", "第2章", "第1章", "第1章 补充", "第20章"]), ["第1章", "第1章 补充", "第2章", "第10章", "第20章"]);
        assert_eq!(sorted(&["img12.png", "img2.png", "img1.png", "img10.png"]), ["img1.png", "img2.png", "img10.png", "img12.png"]);
        // Leading zeros: the same value, then as written (a stable order).
        assert_eq!(sorted(&["01", "1", "001", "2", "010"]), ["001", "01", "1", "2", "010"]);
        assert_eq!(cmp("a01b", "a1c"), std::cmp::Ordering::Less, "equal numbers go on to what follows");
        // Case does not split the list; the same name in two cases still has an order.
        assert_eq!(sorted(&["banana", "Apple", "cherry", "apple"]), ["Apple", "apple", "banana", "cherry"]);
        // Full-width digits count as digits; Chinese titles keep their order.
        assert_eq!(sorted(&["第１０章", "第２章"]), ["第２章", "第１０章"]);
        assert_eq!(sorted(&["笔记", "周报", "周报 2", "周报 10"]), ["周报", "周报 2", "周报 10", "笔记"]);
        // A huge number is no trouble.
        assert_eq!(sorted(&["v99999999999999999999999", "v100000000000000000000000"]), ["v99999999999999999999999", "v100000000000000000000000"]);
        // Descending is the reverse.
        let mut v = sorted(&["第2章", "第10章", "第1章"]);
        v.sort_by(|a, b| cmp(b, a));
        assert_eq!(v, ["第10章", "第2章", "第1章"]);
    }
}
