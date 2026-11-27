from collections import defaultdict


# class Solution:
#     def groupAnagrams(self, strs: list[str]) -> list[list[str]]:
#         anagrams: defaultdict[str, list[str]] = defaultdict(list)
#         for string in strs:
#             sorted_string = str(sorted(string))
#             matching_anagrams = anagrams[sorted_string]
#             matching_anagrams.append(string)
#         return list(anagrams.values())


class Solution:
    INDEX_OFFSET: int = ord("a")

    def groupAnagrams(self, strs: list[str]) -> list[list[str]]:
        anagrams: defaultdict[tuple[int, ...], list[str]] = defaultdict(list)
        for string in strs:
            character_counts = self.get_character_counts(string)
            matching_anagrams = anagrams[character_counts]
            matching_anagrams.append(string)
        return list(anagrams.values())

    def get_character_counts(self, word: str) -> tuple[int, ...]:
        character_counts = [0] * 26
        for c in word:
            index = ord(c) - self.INDEX_OFFSET
            character_counts[index] += 1
        return tuple(character_counts)
