use std::iter::chain;

struct Solution;

impl Solution {
    pub fn largest_rectangle_area(heights: Vec<i32>) -> i32 {
        let mut largest_area = 0;
        let mut stack = Vec::new();

        for (index, height) in chain(heights, vec![0]).enumerate() {
            let mut insert_index = index;
            while let Some((previous_index, previous_height)) = stack.pop() {
                if height <= previous_height {
                    insert_index = previous_index;
                    let width = index - previous_index;
                    let area = previous_height * width as i32;
                    largest_area = largest_area.max(area);
                } else {
                    stack.push((previous_index, previous_height));
                    break;
                }
            }

            stack.push((insert_index, height));
        }

        largest_area
    }
}
