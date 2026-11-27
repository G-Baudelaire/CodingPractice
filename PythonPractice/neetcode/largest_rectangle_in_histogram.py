class Solution:
    def largestRectangleArea(self, heights: list[int]) -> int:
        stack: list[tuple[int, int]] = []
        max_area = 0

        for index, height in enumerate(heights + [0]):
            insert_index = index

            while stack:
                previous_index, previous_height = stack.pop()
                if height <= previous_height:
                    width = index - previous_index
                    area = width * previous_height
                    max_area = max(max_area, area)
                    insert_index = previous_index
                else:
                    stack.append((previous_index, previous_height))
                    break

            stack.append((insert_index, height))

        return max_area
