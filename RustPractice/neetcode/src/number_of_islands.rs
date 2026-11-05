use std::collections::VecDeque;

struct Solution;

impl Solution {
    const CHANGES: [(i32, i32); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
        if grid.is_empty() || grid[0].is_empty() {
            return 0;
        }

        let mut solution = 0;
        let mut grid: Vec<Vec<char>> = grid;
        let (rows, columns) = (grid.len(), grid[0].len());

        for row in 0..rows {
            for column in 0..columns {
                Self::run_the_gauntlet(&mut grid, (row, column), &mut solution);
            }
        }

        solution
    }

    fn run_the_gauntlet(grid: &mut Vec<Vec<char>>, node: (usize, usize), solution: &mut i32) {
        let (row, column) = node;

        if Self::is_island(grid[row][column]) {
            Self::breadth_first_search(grid, node);
            *solution += 1;
        }
    }

    fn breadth_first_search(grid: &mut Vec<Vec<char>>, node: (usize, usize)) {
        let mut queue = VecDeque::new();
        Self::push_and_update_node(&mut queue, grid, node);

        while let Some((row, column)) = queue.pop_front() {
            Self::queue_adjacent_nodes(row, column, &mut queue, grid);
        }
    }

    fn queue_adjacent_nodes(
        row: usize,
        column: usize,
        queue: &mut VecDeque<(usize, usize)>,
        grid: &mut Vec<Vec<char>>,
    ) {
        let (rows, columns) = (grid.len(), grid[0].len());

        for (row_change, column_change) in Self::CHANGES {
            let new_row = row as i32 + row_change;
            let new_column = column as i32 + column_change;
            let new_node = (new_row as usize, new_column as usize);

            let valid_node = Self::is_in_range(new_row, 0, rows as i32)
                && Self::is_in_range(new_column, 0, columns as i32)
                && Self::is_island(grid[new_row as usize][new_column as usize]);

            if valid_node {
                Self::push_and_update_node(queue, grid, new_node);
            }
        }
    }

    fn is_island(node: char) -> bool {
        node == '1'
    }

    fn is_in_range(value: i32, lower_bound: i32, upper_bound: i32) -> bool {
        lower_bound <= value && value < upper_bound
    }

    fn push_and_update_node(
        queue: &mut VecDeque<(usize, usize)>,
        grid: &mut Vec<Vec<char>>,
        node: (usize, usize),
    ) {
        queue.push_back(node);
        grid[node.0][node.1] = '0';
    }
}
