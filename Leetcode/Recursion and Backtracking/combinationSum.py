class Solution:
    def combinationSum(self, candidates: list[int], target: int) -> list[list[int]]:
        

        # def helper(start, subset, curr_sum):
        #     if curr_sum == target:
        #         ans.append(subset[:])
        #         return

        #     if curr_sum > target:
        #         return

        #     for i in range(start, len(candidates)):
        #         subset.append(candidates[i])
        #         helper(i, subset, curr_sum + candidates[i])  # reuse allowed
        #         subset.pop()
        # # ans = []

        # helper(0, [], 0)

        # return ans
        n = len(candidates)
        ans = []

        def helper(i, subset, curr_sum):
            if curr_sum == target:
                ans.append(subset[:])
                return 
            
            if i >= n or curr_sum > target:
                return 

            subset.append(candidates[i])
            helper(i, subset, curr_sum + candidates[i])

            subset.pop()
            helper(i + 1, subset, curr_sum)

        helper(0, [], 0)
        return ans




# impl Solution {
#     pub fn combination_sum(
#         candidates: Vec<i32>,
#         target: i32,
#     ) -> Vec<Vec<i32>> {

#         let mut ans: Vec<Vec<i32>> = Vec::new();

#         fn combination(
#             i: usize,
#             mut subset: Vec<i32>,
#             nums: &Vec<i32>,
#             ans: &mut Vec<Vec<i32>>,
#             target: i32,
#         ) {
#             if target == 0 {
#                 ans.push(subset);
#                 return;
#             }

#             if i >= nums.len() || target < 0 {
#                 return;
#             }

#             // Pick current element
#             subset.push(nums[i]);

#             combination(
#                 i,
#                 subset.clone(),
#                 nums,
#                 ans,
#                 target - nums[i],
#             );

#             // Don't pick current element
#             subset.pop();

#             combination(
#                 i + 1,
#                 subset,
#                 nums,
#                 ans,
#                 target,
#             );
#         }

#         combination(0, Vec::new(), &candidates, &mut ans, target);

#         ans
#     }
# }
