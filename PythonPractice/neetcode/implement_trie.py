class TreeNode:
    def __init__(self) -> None:
        self.children: dict[str, TreeNode] = {}
        self.is_terminal: bool = False


class PrefixTree:
    def __init__(self):
        self._dummy_node: TreeNode = TreeNode()

    def insert(self, word: str) -> None:
        current_node = self._dummy_node

        for character in word:
            node = current_node.children.get(character)

            if not node:
                node = TreeNode()
                current_node.children[character] = node
            current_node = node

        current_node.is_terminal = True

    def search(self, word: str) -> bool:
        current_node = self._dummy_node

        for character in word:
            node = current_node.children.get(character)
            if not node:
                return False
            current_node = node

        return current_node.is_terminal

    def startsWith(self, prefix: str) -> bool:
        current_node = self._dummy_node

        for character in prefix:
            node = current_node.children.get(character)
            if not node:
                return False
            current_node = node

        return True
