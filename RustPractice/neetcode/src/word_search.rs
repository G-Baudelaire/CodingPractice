use std::{collections::HashSet, ops::Index};

struct RowColumn(usize, usize);

struct Solution;

impl Solution {
    pub fn exist(board: Vec<Vec<char>>, word: String) -> bool {
        todo!()
    }

    fn dfs(
        row: i32,
        column: i32,
        index: usize,
        word: &String,
        path: &HashSet<RowColumn>,
        board: &Vec<Vec<char>>,
    ) -> bool {
        if index == word.len() {
            return true;
        }

        if Self::outside_board(row, column, board)
            || Self::character_mismatch(word, index, board, row, column)
        {
            return false;
        }

        todo!()
    }

    fn outside_board(row: i32, column: i32, board: &Vec<Vec<char>>) -> bool {
        row < 0 || column < 0 || row >= board.len() as i32 || column >= board[0].len() as i32
    }
    fn character_mismatch(
        word: &String,
        index: usize,
        board: &Vec<Vec<char>>,
        row: i32,
        column: i32,
    ) -> bool {
        let character = word.chars().nth(index).unwrap();
        character != board[row as usize][column as usize]
    }
}
