

class Solution:
    def subsets(self, nums: List[int]) -> List[List[int]]:
        ans = []

        def helper(i, subset):
            if i == len(nums):
                ans.append(subset[:])
                return

            subset.append(nums[i])
            helper(i + 1, subset)

            subset.pop()

            helper(i + 1, subset)

        helper(0, [])
        return ans


# impl Solution {
#     pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
#         let mut ans: Vec<Vec<i32>> = Vec::new();

#         fn helper(i: usize, mut subset: Vec<i32>, nums: &Vec<i32>, ans: &mut Vec<Vec<i32>>) {
#             if i == nums.len() {
#                 ans.push(subset);
#                 return;
#             }

#             subset.push(nums[i]);

#             helper(i + 1, subset.clone(), nums, ans);

#             subset.pop();

#             helper(i + 1, subset.clone(), nums, ans);
#         }

#         helper(0, Vec::new(), &nums, &mut ans);

#         ans        
#     }
# }