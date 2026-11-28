struct Solution;

impl Solution {
    pub fn is_happy(n: i32) -> bool {
        let mut fast = n;
        let mut slow = n;

        loop {
            fast = Self::f(Self::f(fast));
            if fast == 1 {
                return true;
            }

            slow = Self::f(slow);
            if slow == fast {
                return false;
            }
        }
    }

    fn f(mut n: i32) -> i32 {
        let mut summation = 0;
        while n != 0 {
            let digit = n % 10;
            summation += digit * digit;
            n /= 10;
        }
        summation
    }
}
