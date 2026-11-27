struct Solution;

impl Solution {
    pub fn rob(nums: Vec<i32>) -> i32 {
        let mut previous_best = 0;
        let mut current_best = 0;

        for money in nums {
            let updated_best = current_best.max(previous_best + money);
            previous_best = current_best;
            current_best = updated_best;
        }

        current_best
    }
}
