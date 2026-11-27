use std::collections::HashMap;

struct Solution;

impl Solution {
    const INDEX_OFFSET: usize = 'a' as usize;

    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut anagrams: HashMap<_, Vec<String>> = HashMap::new();

        for string in strs {
            let mut character_counts = vec![0u8; 26];
            let closure = |c| {
                let index = c as usize - Self::INDEX_OFFSET;
                character_counts[index] += 1;
            };
            string.chars().for_each(closure);
            anagrams
                .entry(character_counts)
                .or_insert(Vec::new())
                .push(string);
        }

        anagrams.into_values().collect()
    }
}
