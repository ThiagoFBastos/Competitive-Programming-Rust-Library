/**
 * Given a string calculates its z-function
 * @param s the target string
 * @return a vector with the results of z-function
 */
pub fn z_function(s: &str) -> Vec<usize> {
    let n = s.len();
    let str = s.chars().collect::<Vec<_>>();
    let mut z = vec![0; n];

    let mut l = 0;
    let mut r = 0;

    for i in 1..n {
        if i <= r {
            z[i] = z[i - l].min(r - i + 1);
        }

        while i + z[i] < n && str[z[i]] == str[i + z[i]] {
            z[i] += 1;
        }

        if i + z[i] - 1 > r {
            l = i;
            r = i + z[i] - 1;
        }
    }

    z
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_yosupo_sample_test_case_1() {
        let str = String::from("abcbcba");

        let z = z_function(&str);

        let expected = vec![0, 0, 0, 0, 0, 0, 1];

        assert_eq!(z, expected);
    }

    #[test]
    fn test_yosupo_sample_test_case_2() {
        let str = String::from("mississippi");

        let z = z_function(&str);

        let expected = vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

        assert_eq!(z, expected);
    }

    #[test]
    fn test_yosupo_sample_test_case_3() {
        let str = String::from("ababacaca");

        let z = z_function(&str);

        let expected = vec![0, 0, 3, 0, 1, 0, 1, 0, 1];

        assert_eq!(z, expected);
    }

    #[test]
    fn test_yosupo_sample_test_case_4() {
        let str = String::from("aaaaa");

        let z = z_function(&str);

        let expected = vec![0, 4, 3, 2, 1];

        assert_eq!(z, expected);
    }
}
