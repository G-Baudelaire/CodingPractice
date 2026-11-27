class ListNode:
    def __init__(self, val=0, next=None):
        self.val: int = val
        self.next: ListNode | None = next


class Solution:
    def mergeTwoLists(
        self, list1: ListNode | None, list2: ListNode | None
    ) -> ListNode | None:
        sentinel = ListNode()
        pointer = sentinel

        while list1 and list2:
            if list1.val <= list2.val:
                node = list1
                list1 = node.next
            else:
                node = list2
                list2 = node.next

            node.next = None
            pointer.next = node
            pointer = pointer.next

        pointer.next = list1 or list2

        return sentinel.next
