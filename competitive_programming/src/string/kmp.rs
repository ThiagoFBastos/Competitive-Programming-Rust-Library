/**
 * KMP algorithm for strings
 * @param str the target string
 * @return an array containing the result of KMP algorithm
 */
pub fn kmp(str: &str) -> Vec<usize> {
    let chars = str.chars().collect::<Vec<_>>();

    let mut kmp = Vec::with_capacity(str.len());

    kmp.push(0);

    for i in 1..chars.len() {
        let mut k = kmp[i - 1];

        while k > 0 && chars[k] != chars[i] {
            k = kmp[k - 1];
        }

        if chars[k] == chars[i] {
            k += 1;
        }

        kmp.push(k);
    }

    kmp
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_simple_match() {
        let s = String::from("abc");
        let t = String::from("xyzabc");

        let pattern = format!("{}#{}", s, t);

        let suf = kmp(&pattern);

        assert_eq!(*suf.iter().max().unwrap(), 3);
    }

    #[test]
    fn test_multiple_pattern_match() {
        let s = String::from("abc");
        let t = String::from("abcxabcxabcxabc");

        let pattern = format!("{}#{}", s, t);

        let suf = kmp(&pattern);

        let count = suf.iter().filter(|element| **element == s.len()).count();

        assert_eq!(count, 4);
        assert_eq!(*suf.iter().max().unwrap(), 3);
    }

    #[test]
    fn test_simple_pattern_match_without_any_match() {
        let s = String::from("abc");
        let t = String::from("cba");

        let pattern = format!("{}#{}", s, t);

        let suf = kmp(&pattern);

        let count = suf.iter().filter(|element| **element == s.len()).count();

        assert_eq!(count, 0);
        assert_eq!(*suf.iter().max().unwrap(), 1);
    }
}
