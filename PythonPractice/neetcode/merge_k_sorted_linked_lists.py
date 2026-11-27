# Definition for singly-linked list.
from bisect import bisect_right


class ListNode:
    def __init__(self, val=0, next=None):
        self.val = val
        self.next = next


class Solution:
    def mergeKLists(self, lists: list[ListNode | None]) -> ListNode | None:
        lists = _filter_list_nodes(lists)
        lists = _sort_lists(lists)
        lists: list[ListNode]

        sentinel = ListNode()
        pointer = sentinel

        while lists:
            node = lists.pop(0)
            next_node = node.next
            node.next = None
            pointer.next = node
            pointer = pointer.next

            if next_node is not None:
                _insert_list_node_retaining_sorted(lists, next_node)

        return sentinel.next


def _filter_list_nodes(lists: list[ListNode | None]) -> list[ListNode]:
    is_list_node = lambda x: x is not None
    return list(filter(is_list_node, lists))  # pyright: ignore[reportReturnType]


def _sort_lists(lists: list[ListNode]) -> list[ListNode]:
    return sorted(lists, key=_value_projection)


def _insert_list_node_retaining_sorted(lists: list[ListNode], node: ListNode):
    insert_index = bisect_right(lists, node.val, key=_value_projection)
    lists.insert(insert_index, node)


def _value_projection(node: ListNode) -> int:
    return node.val
