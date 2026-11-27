# Definition for singly-linked list.
class ListNode:
    def __init__(self, val: int = 0, next: "ListNode | None" = None):
        self.val: int = val
        self.next = next


class Solution:
    def removeNthFromEnd(self, head: ListNode | None, n: int) -> ListNode | None:
        sentinel = ListNode(0, head)
        leader = head
        follower = sentinel

        for _ in range(n):
            leader = leader.next

        while leader:
            leader = leader.next
            follower = follower.next

        follower.next = follower.next.next
        return sentinel.next
