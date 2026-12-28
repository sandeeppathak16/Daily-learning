class Solution:
    def combinationSum3(self, k: int, n: int) -> list[list[int]]:
        ans = []

        def helper(i, subset, current_sum, current_len):
            if current_len == k and current_sum == n:
                ans.append(subset[:])
                return 

            if current_len > k or current_sum > n:
                return 

            for j in range(i, 10):
                subset.append(j)
                helper(j + 1, subset, current_sum + j, current_len + 1)
                subset.pop()

        helper(1, [], 0, 0)
        return ans



# impl Solution {
#     pub fn combination_sum3(k: i32, n: i32) -> Vec<Vec<i32>> {
#         let mut ans: Vec<Vec<i32>> = Vec::new();

#         fn combination(i: usize, mut subset: Vec<i32>, ans: &mut Vec<Vec<i32>>, current_len: i32, current_sum: i32, k: i32, n: i32) {
#             if k == current_len && current_sum == n {
#                 ans.push(subset);
#                 return
#             }

#             if current_len > k || current_sum > n {
#                 return
#             }

#             for j in i..10{
#                 subset.push(j as i32);
#                 combination(j + 1, subset.clone(), ans, current_len + 1, current_sum + j as i32, k, n);
#                 subset.pop();
#             }
#         }

#         combination(1, Vec::new(), &mut ans, 0, 0, k, n);

#         ans
        
#     }
# }