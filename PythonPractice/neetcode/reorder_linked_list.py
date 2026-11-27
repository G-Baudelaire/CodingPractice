# Definition for singly-linked list.
from typing import Optional


class ListNode:
    def __init__(self, val: int = 0, next: "ListNode | None" = None):
        self.val: int = val
        self.next: ListNode | None = next


class Solution:
    def reorderList(self, head: ListNode | None) -> None:
        second_half = self.split_list_in_half(head)
        reversed_second_half = self.reverse_linked_list(second_half)
        self.merge_lists(head, reversed_second_half)

    def print_list(self, head: ListNode | None):
        values: list[int] = []
        pointer = head

        while pointer is not None:
            values.append(pointer.val)
            pointer = pointer.next

        print(values)

    def split_list_in_half(self, head: ListNode | None) -> ListNode | None:
        slow = head
        fast = head

        if not slow or not fast:
            return None

        while slow.next and fast.next and fast.next.next:
            slow = slow.next
            fast = fast.next.next

        second_half = slow.next
        slow.next = None

        return second_half

    def reverse_linked_list(self, head: ListNode | None) -> ListNode | None:
        previous = None
        pointer = head

        while pointer:
            next_pointer = pointer.next
            pointer.next = previous
            previous = pointer
            pointer = next_pointer

        return previous

    def merge_lists(self, head: ListNode | None, second_list: ListNode | None):
        pointer1 = head
        pointer2 = second_list

        while pointer1 and pointer2:
            temp = pointer2.next
            pointer2.next = pointer1.next
            pointer1.next = pointer2
            pointer1 = pointer1.next.next
            pointer2 = temp
