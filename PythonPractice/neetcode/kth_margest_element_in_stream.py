import heapq

_NEGATIVE_INFINITY = -float("inf")


class KthLargest:
    def __init__(self, k: int, nums: list[int]):
        self._heap: list[int] = nums
        heapq.heapify(self._heap)

        excess_values = len(self._heap) - k
        for _ in range(excess_values):
            heapq.heappop(self._heap)

        missing_values = k - len(self._heap)
        for _ in range(missing_values):
            heapq.heappush(self._heap, _NEGATIVE_INFINITY)

    def add(self, val: int) -> int:
        heapq.heappush(self._heap, val)
        heapq.heappop(self._heap)
        return self._heap[0]
