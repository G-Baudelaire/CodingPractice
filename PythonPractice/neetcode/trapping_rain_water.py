class Solution:
    def trap(self, height: list[int]) -> int:
        height_length = len(height)
        left_max = [0] * height_length
        right_max = [0] * height_length

        for index in range(0, height_length - 1):
            h = height[index]
            left_max[index + 1] = max(left_max[index], h)

        for index in range(height_length - 1, 0, -1):
            h = height[index]
            right_max[index - 1] = max(right_max[index], h)

        rain_water = 0
        for h, left, right in zip(height, left_max, right_max):
            lowest_wall = min(left, right)
            trapped_water = max(0, lowest_wall - h)
            rain_water += trapped_water

        return rain_water


if __name__ == "__main__":
    height = [4, 2, 0, 3, 2, 5]
    Solution().trap(height)
