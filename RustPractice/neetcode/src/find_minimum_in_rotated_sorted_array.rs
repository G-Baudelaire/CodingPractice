use std::cmp::Ordering;

struct Solution;

impl Solution {
    pub fn find_min(nums: Vec<i32>) -> i32 {
        let mut left_pointer = 0;
        let mut right_pointer = nums.len() - 1;

        while left_pointer < right_pointer {
            Self::update_pointers(&nums, &mut left_pointer, &mut right_pointer);
        }

        nums[left_pointer]
    }

    fn update_pointers(nums: &[i32], left_pointer: &mut usize, right_pointer: &mut usize) {
        let middle_pointer: usize = *left_pointer + (*right_pointer - *left_pointer) / 2;
        let left_value = nums[*left_pointer];
        let right_value = nums[*right_pointer];

        match left_value.cmp(&right_value) {
            Ordering::Less => *right_pointer = middle_pointer,
            Ordering::Greater => {
                let middle_value = nums[middle_pointer];
                if left_value <= middle_value {
                    *left_pointer = middle_pointer + 1;
                } else {
                    *right_pointer = middle_pointer
                }
            }
            Ordering::Equal => panic!("They're equal for some reason."),
        }
    }
}
