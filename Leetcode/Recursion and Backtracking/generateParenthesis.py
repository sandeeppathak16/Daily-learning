def generateParenthesis(self, n: int) -> list[str]:
    res = []

    def dfs(l, r, s):
        if len(s) == 2 * n:
            res.append(s)
            return

        if l < n:
            dfs(l + 1, r, s + '(')
        
        if r < l:
            dfs(l, r + 1, s + ')')

    dfs(0, 0, '')
    
    return res

# impl Solution {
#     pub fn generate_parenthesis(n: i32) -> Vec<String> {
#         let mut res: Vec<String> = Vec::new();

#         fn dfs(
#             l: i32,
#             r: i32,
#             n: i32,
#             s: String,
#             res: &mut Vec<String>,
#         ) {
#             if s.len() == (2 * n) as usize {
#                 res.push(s);
#                 return;
#             }

#             if l < n {
#                 let mut new_s = s.clone();
#                 new_s.push('(');
#                 dfs(l + 1, r, n, new_s, res);
#             }

#             if r < l {
#                 let mut new_s = s.clone();
#                 new_s.push(')');
#                 dfs(l, r + 1, n, new_s, res);
#             }
#         }

#         dfs(0, 0, n, String::new(), &mut res);

#         res
#     }
# }