# Definition for a Node.
class Node:
    def __init__(self, x: int, next: "Node" = None, random: "Node" = None):
        self.val = int(x)
        self.next = next
        self.random = random


class Solution:
    def copyRandomList(self, head: "Optional[Node]") -> "Optional[Node]":
        # TODO: Optimise using copy in original list to track copies.
        old_to_new: dict[Node, Node] = {}
        original_pointer = head

        sentinel = Node(0)
        new_pointer = sentinel

        while original_pointer:
            new_pointer.next = Node(original_pointer.val)
            new_pointer = new_pointer.next
            old_to_new.update({original_pointer: new_pointer})
            original_pointer = original_pointer.next

        original_pointer = head
        new_pointer = sentinel.next

        while original_pointer:
            new_pointer.random = old_to_new.get(original_pointer.random, None)
            original_pointer = original_pointer.next
            new_pointer = new_pointer.next

        return sentinel.next
