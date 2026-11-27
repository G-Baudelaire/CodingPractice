struct Solution;

impl Solution {
    pub fn check_inclusion(s1: String, s2: String) -> bool {
        if s1.len() > s2.len() {
            return false;
        }

        let s1 = Self::sort_string(s1);

        let difference = s2.len() - s1.len();
        for start in 0..=difference {
            let end = start + s1.len();
            let subset = Self::sort_string(s2[start..end].to_string());
            if s1 == subset {
                return true;
            }
        }

        false
    }

    fn sort_string(s: String) -> String {
        let mut array_of_chars: Vec<char> = s.chars().collect();
        array_of_chars.sort();
        array_of_chars.iter().collect()
    }
}
