import itertools
from collections import deque

EMPTY = 0
FRESH = 1
ROTTEN = 2
DELTAS = ((-1, 0), (0, -1), (1, 0), (0, 1))


class Solution:
    def orangesRotting(self, grid: list[list[int]]) -> int:
        queue = self.queue_initial_rotten(grid)

        minutes = 0
        while queue:
            for _ in range(len(queue)):
                self.update_adjacent_bananas(queue, grid)
            minutes += bool(queue)

        any_fresh = FRESH in itertools.chain.from_iterable(grid)
        return -1 if any_fresh else minutes

    def queue_initial_rotten(self, grid: list[list[int]]):
        rows = len(grid)
        columns = len(grid[0])
        queue: deque[tuple[int, int]] = deque()
        for row in range(rows):
            for column in range(columns):
                banana = grid[row][column]
                if banana != ROTTEN:
                    continue
                queue.append((row, column))
        return queue

    def update_adjacent_bananas(
        self, queue: deque[tuple[int, int]], grid: list[list[int]]
    ):
        rows = len(grid)
        columns = len(grid[0])
        row, column = queue.popleft()

        for row_delta, column_delta in DELTAS:
            new_row, new_column = row + row_delta, column + column_delta
            adjacent_banana_is_fresh = (
                0 <= new_row
                and 0 <= new_column
                and new_row < rows
                and new_column < columns
                and grid[new_row][new_column] == FRESH
            )
            if adjacent_banana_is_fresh:
                grid[new_row][new_column] = ROTTEN
                queue.append((new_row, new_column))
