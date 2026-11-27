class Solution:
    def findDuplicate(self, nums: list[int]) -> int:
        fast = slow = 0

        while True:
            fast = nums[nums[fast]]
            slow = nums[slow]
            if fast == slow:
                break

        fast = 0
        while True:
            previous = fast
            fast = nums[fast]
            slow = nums[slow]
            if fast == slow:
                return nums[previous]
