impl Solution {
    pub fn subsets_with_dup(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        nums.sort();

        fn helper(i: usize, mut subset: Vec<i32>, nums: &Vec<i32>, ans: &mut Vec<Vec<i32>>) {
            ans.push(subset.clone());

            for j in i..nums.len() {
                if j != i && nums[j] == nums[j - 1]{
                    continue
                }

                subset.push(nums[j]);

                helper(j + 1, subset.clone(), nums, ans);

                subset.pop();
            }
        }

        let mut ans: Vec<Vec<i32>> = Vec::new();
        helper(0, Vec::new(), &nums, &mut ans);

        ans
        
    }
}