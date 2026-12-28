def combinationSum2(self, candidates: list[int], target: int) -> list[list[int]]:
        n = len(candidates)
        candidates.sort()

        def helper(start, subset, target):
            if target == 0:
                ans.append(subset[:])
                return 

            for i in range(start, n):
                if start < i and candidates[i] == candidates[i - 1]:
                    continue

                if candidates[i] > target:
                    break

                subset.append(candidates[i])
                helper(i + 1, subset, target - candidates[i])
                subset.pop()

        ans = []
        helper(0, [], target)

        return ans 


# impl Solution {
#     pub fn combination_sum2(mut candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
#         candidates.sort();
#         let mut ans: Vec<Vec<i32>> = Vec::new();

#         fn combination(i: usize, mut subset: Vec<i32>, nums: &Vec<i32>, ans: &mut Vec<Vec<i32>>, target: i32) {
#             if target == 0 {
#                 ans.push(subset);
#                 return
#             }

#             for j in i..nums.len() {
#                 if j > i && nums[j] == nums[j - 1] {
#                     continue
#                 }

#                 if nums[i] > target {
#                     break
#                 }

#                 subset.push(nums[j]);
#                 combination(j + 1, subset.clone(), nums, ans, target - nums[j]);
#                 subset.pop();
#             }
#         }

#         combination(0, Vec::new(), &candidates, &mut ans, target);
        
#         ans
#     }
# }