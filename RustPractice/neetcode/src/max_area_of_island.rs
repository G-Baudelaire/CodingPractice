struct Solution;

impl Solution {
    pub fn max_area_of_island(grid: Vec<Vec<i32>>) -> i32 {
        if grid.is_empty() || grid[0].is_empty() {
            return 0;
        }

        let mut grid: Vec<Vec<i32>> = grid;
        let mut maximum_area = 0;

        for row in 0..grid.len() {
            for column in 0..grid[0].len() {
                if grid[row][column] == 1 {
                    let area = Self::get_area_of_island(row, column, &mut grid);
                    maximum_area = maximum_area.max(area);
                }
            }
        }

        maximum_area
    }

    fn get_area_of_island(row: usize, column: usize, grid: &mut [Vec<i32>]) -> i32 {
        let mut stack = Vec::new();
        let mut area = 0;

        Self::push_and_update(&mut stack, row, column, grid, &mut area);

        while let Some((r, c)) = stack.pop() {
            if r > 0 && grid[r - 1][c] == 1 {
                Self::push_and_update(&mut stack, r - 1, c, grid, &mut area);
            }

            if c > 0 && grid[r][c - 1] == 1 {
                Self::push_and_update(&mut stack, r, c - 1, grid, &mut area);
            }

            let row_plus_one = r + 1;
            if r < grid.len() - 1 && grid[row_plus_one][c] == 1 {
                Self::push_and_update(&mut stack, row_plus_one, c, grid, &mut area);
            }

            let column_plus_one = c + 1;
            if c < grid[0].len() - 1 && grid[r][c + 1] == 1 {
                Self::push_and_update(&mut stack, r, column_plus_one, grid, &mut area);
            }
        }

        area
    }

    fn push_and_update(
        stack: &mut Vec<(usize, usize)>,
        row: usize,
        column: usize,
        grid: &mut [Vec<i32>],
        area: &mut i32,
    ) {
        stack.push((row, column));
        grid[row][column] = 0;
        *area += 1;
    }
}
