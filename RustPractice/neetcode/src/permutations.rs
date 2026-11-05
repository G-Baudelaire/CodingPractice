struct Solution;

impl Solution {
    pub fn permute(nums: Vec<i32>) -> Vec<Vec<i32>> {
        // TODO: Re implement using backtracking.
        if nums.is_empty() {
            return vec![vec![]];
        }

        let mut result = Vec::new();
        for index in 0..nums.len() {
            let value = nums[index];
            let nums_with_missing_index = [&nums[0..index], &nums[index + 1..]].concat();
            let subset_permutations = Self::permute(nums_with_missing_index);
            for mut subset in subset_permutations {
                subset.push(value);
                result.push(subset);
            }
        }
        result
    }
}
