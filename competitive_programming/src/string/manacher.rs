/**
 * Find the largest palindrome substring size
 * @param s the target string
 * @return the size of the largest palindrome substring
 */
pub fn manacher(s: &str) -> usize {
    let n = s.len();
    let str = s.chars().collect::<Vec<_>>();

    let mut d1 = vec![1; n];
    let mut d2 = vec![0; n];

    let mut l = 0;
    let mut r = -1;
    let mut len = 0;

    for i in 0..n {
        if i as i32 <= r {
            d1[i] = d1[l + r as usize - i].min(r as usize + 1 - i);
            d2[i] = d2[l + r as usize + 1 - i].min(r as usize + 1 - i);
        }

        while i + d1[i] < n && i >= d1[i] && str[i - d1[i]] == str[i + d1[i]] {
            d1[i] += 1;
        }

        while i + d2[i] < n && i > d2[i] && str[i - d2[i] - 1] == str[i + d2[i]] {
            d2[i] += 1;
        }

        if r < i as i32 + d2[i] as i32 - 1 {
            l = i - d2[i];
            r = i as i32 + d2[i] as i32 - 1;
        }

        if r < i as i32 + d1[i] as i32 - 1 {
            l = i + 1 - d1[i];
            r = i as i32 + d1[i] as i32 - 1;
        }

        len = len.max(r as usize + 1 - l);
    }

    len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_yosupo_sample_test_case_1() {
        let str = String::from("abcbcba");

        let len = manacher(&str);

        assert_eq!(len, 7);
    }

    #[test]
    fn test_yosupo_sample_test_case_2() {
        let str = String::from("mississippi");

        let len = manacher(&str);

        assert_eq!(len, 7);
    }

    #[test]
    fn test_yosupo_sample_test_case_3() {
        let str = String::from("ababacaca");

        let len = manacher(&str);

        assert_eq!(len, 5);
    }

    #[test]
    fn test_yosupo_sample_test_case_4() {
        let str = String::from("aaaaa");

        let len = manacher(&str);

        assert_eq!(len, 5);
    }

    #[test]
    fn test_cses_sample_test_case_1() {
        let str = String::from("aybabtu");

        let len = manacher(&str);

        assert_eq!(len, 3);
    }

    #[test]
    fn test_cses_sample_test_case_2() {
        let str = String::from("ihpohpzoffel");

        let len = manacher(&str);

        assert_eq!(len, 2);
    }

    #[test]
    fn test_cses_sample_test_case_3() {
        let str = String::from("flexflexvpqxierullgcfckjqflexflex");

        let len = manacher(&str);

        assert_eq!(len, 3);
    }

    #[test]
    fn test_cses_sample_test_case_4() {
        let str = String::from("obsession");

        let len = manacher(&str);

        assert_eq!(len, 3);
    }

    #[test]
    fn test_cses_sample_test_case_5() {
        let str = String::from("abcxcbaxcba");

        let len = manacher(&str);

        assert_eq!(len, 7);
    }

    #[test]
    fn test_cses_sample_test_case_6() {
        let str = String::from("aaccaabbaaccaaccaabbaaccaa");

        let len = manacher(&str);

        assert_eq!(len, str.len());
    }

    #[test]
    fn test_cses_sample_test_case_7() {
        let str = String::from("a");

        let len = manacher(&str);

        assert_eq!(len, 1);
    }

    #[test]
    fn test_cses_sample_test_case_8() {
        let str = String::from("abcdba");

        let len = manacher(&str);

        assert_eq!(len, 1);
    }

    #[test]
    fn test_cses_sample_test_case_9() {
        let str = String::from("abb");

        let len = manacher(&str);

        assert_eq!(len, 2);
    }

    #[test]
    fn test_cses_sample_test_case_10() {
        let str = String::from("aaaaaaaaaa");

        let len = manacher(&str);

        assert_eq!(len, str.len());
    }
}
