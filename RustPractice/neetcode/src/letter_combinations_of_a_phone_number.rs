use std::collections::{HashMap, HashSet};

struct Solution;

impl Solution {
    const PAIRINGS: [&str; 10] = [
        "", "", "abc", "def", "ghi", "jkl", "mno", "pqrs", "tuv", "wxyz",
    ];

    pub fn letter_combinations(digits: String) -> Vec<String> {
        if digits.is_empty() {
            return Vec::new();
        }

        let mut results: Vec<String> = Vec::new();
        Self::backtracking(&mut results, &mut String::new(), &digits, 0);
        results
    }

    fn backtracking(results: &mut Vec<String>, result: &mut String, digits: &String, index: usize) {
        let Some(digit) = digits.chars().nth(index) else {
            results.push(result.clone());
            return;
        };

        let pairing_index = Self::character_to_usize(digit);
        for character in Self::PAIRINGS[pairing_index].chars() {
            result.push(character);
            Self::backtracking(results, result, digits, index + 1);
            result.pop();
        }
    }

    fn character_to_usize(c: char) -> usize {
        (c as u8 - b'0') as usize
    }
}
