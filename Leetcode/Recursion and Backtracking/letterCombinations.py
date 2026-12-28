class Solution:
    def letterCombinations(self, digits: str) -> list[str]:
        mapp = {
            '2': 'abc',
            '3': 'def',
            '4': 'ghi',
            '5': 'jkl',
            '6': 'mno',
            '7': 'pqrs',
            '8': 'tuv',
            '9': 'wxyz'
        }

        def helper(i, subset):
            if len(subset) == len(digits):
                if subset:
                    ans.append("".join(subset[:]))
                return

            
            for c in mapp[digits[i]]:
                subset.append(c)
                helper(i + 1, subset)
                subset.pop()


        ans = []
        helper(0, [])
        return ans



# impl Solution {
#     pub fn letter_combinations(digits: String) -> Vec<String> {

#         let mapp = [
#             "abc", "def", "ghi", "jkl",
#             "mno", "pqrs", "tuv", "wxyz"
#         ];

#         fn helper(
#             i: usize,
#             subset: &mut String,
#             digits: &[u8],
#             mapp: &[&str],
#             ans: &mut Vec<String>,
#         ) {
#             if subset.len() == digits.len() {
#                 if !subset.is_empty() {
#                     ans.push(subset.clone());
#                 }
#                 return;
#             }

#             let idx = (digits[i] - b'2') as usize;

#             for c in mapp[idx].chars() {
#                 subset.push(c);

#                 helper(i + 1, subset, digits, mapp, ans);

#                 subset.pop();
#             }
#         }

#         let mut ans: Vec<String> = Vec::new();
#         let mut subset = String::new();

#         helper(0, &mut subset, digits.as_bytes(), &mapp, &mut ans);

#         ans
#     }
# }
