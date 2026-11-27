use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct KthLargest {
    heap: BinaryHeap<Reverse<i32>>,
}

impl KthLargest {
    pub fn new(k: i32, nums: Vec<i32>) -> Self {
        let to_reversed = |a| Reverse(a);
        let reversed: Vec<_> = nums.into_iter().map(to_reversed).collect();
        let mut heap = BinaryHeap::from(reversed);

        let excess = heap.len().saturating_sub(k as usize);
        for _ in 0..(excess) {
            heap.pop();
        }

        let filler = (k as usize).saturating_sub(heap.len());
        for _ in 0..(filler) {
            heap.push(Reverse(i32::MIN));
        }

        KthLargest { heap }
    }

    pub fn add(&mut self, val: i32) -> i32 {
        self.heap.push(Reverse(val));
        self.heap.pop();
        self.heap.peek().unwrap().0
    }
}
