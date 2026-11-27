OFFSET_INDEX = ord("A")


class Solution:
    def characterReplacement(self, s: str, k: int) -> int:
        character_counts = [0] * 26
        longest_length = 0
        left = 0

        for right, char in enumerate(s):
            self.add_to_char_count(character_counts, char, 1)

            distance_from_distinct = (right - left + 1) - max(character_counts)
            if k < distance_from_distinct:
                start_char = s[left]
                self.add_to_char_count(character_counts, start_char, -1)
                left += 1
            else:
                longest_length += 1

        return longest_length

    def add_to_char_count(self, char_counts: list[int], index: str, value: int):
        char_counts[self._get_character_index(index)] += value

    @staticmethod
    def _get_character_index(char: str) -> int:
        return ord(char) - OFFSET_INDEX
