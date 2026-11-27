use std::{
    cmp::{max, min},
    iter::zip,
};

pub struct Solution;

// TODO: Re-implement in O(1) space.
impl Solution {
    pub fn trap(height: Vec<i32>) -> i32 {
        let mut left_maximum = vec![0; height.len()];
        let mut right_maximum = vec![0; height.len()];

        for i in 0..height.len() - 1 {
            left_maximum[i + 1] = max(left_maximum[i], height[i]);
        }

        for i in (0..height.len() - 1).rev() {
            right_maximum[i - 1] = max(right_maximum[i], height[i]);
        }

        let mut result = 0;
        for (h, (left, right)) in zip(height, zip(left_maximum, right_maximum)) {
            let shortest_wall = min(left, right);
            let trapped_water = max(0, shortest_wall - h);
            result += trapped_water;
        }

        result
    }
}
