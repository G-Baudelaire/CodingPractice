# Definition for singly-linked list.


class ListNode:
    def __init__(self, val=0, next=None):
        self.val = val
        self.next = next


class Solution:
    def addTwoNumbers(
        self, l1: ListNode | None, l2: ListNode | None
    ) -> ListNode | None:
        carry = 0
        summation_sentinel = ListNode()
        summation_pointer = summation_sentinel
        l1_pointer = l1
        l2_pointer = l2

        while l1_pointer and l2_pointer:
            summation = l1_pointer.val + l2_pointer.val + carry
            carry = summation // 10
            summation_pointer.next = ListNode(val=summation % 10)
            summation_pointer = summation_pointer.next
            l1_pointer = l1_pointer.next
            l2_pointer = l2_pointer.next

        larger_value_pointer = l1_pointer or l2_pointer

        while larger_value_pointer:
            summation = larger_value_pointer.val + carry
            carry = summation // 10
            summation_pointer.next = ListNode(val=summation % 10)
            summation_pointer = summation_pointer.next
            larger_value_pointer = larger_value_pointer.next

        if carry != 0:
            summation_pointer.next = ListNode(val=carry)

        return summation_sentinel.next
