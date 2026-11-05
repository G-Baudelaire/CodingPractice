struct Solution;

impl Solution {
    pub fn generate_parenthesis(n: i32) -> Vec<String> {
        let mut result = vec![];
        Self::backtracking(&mut result, &mut String::new(), n, 0, 0);
        result
    }

    fn backtracking(
        result: &mut Vec<String>,
        string: &mut String,
        n: i32,
        opens: i32,
        closes: i32,
    ) {
        if Self::invalid_string(n, opens, closes) {
            return;
        }

        if Self::finished_string(n, opens, closes) {
            result.push(string.clone());
        }

        string.push('(');
        Self::backtracking(result, string, n, opens + 1, closes);
        string.pop();
        string.push(')');
        Self::backtracking(result, string, n, opens, closes + 1);
        string.pop();
    }

    fn invalid_string(n: i32, opens: i32, closes: i32) -> bool {
        opens < closes || opens > n || closes > n
    }

    fn finished_string(n: i32, opens: i32, closes: i32) -> bool {
        opens == n && closes == n
    }
}
