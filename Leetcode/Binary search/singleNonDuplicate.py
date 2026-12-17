class Solution:
    def singleNonDuplicate(self, nums: List[int]) -> int:
        ans = nums[0]
        for ele in nums[1:]:
            ans ^= ele

        return ans



class Solution:
    # whole idea here is the befor the singel element pairs
    # start at even indices 
    # after the single element this patterns shilfs pairs start
    # at odd indices 
    def singleNonDuplicate(self, nums: List[int]) -> int:

        l = 0
        r = len(nums) - 1

        while l < r:
            m = (l + r) // 2

            if m % 2 == 1:
                m -= 1

            if nums[m] == nums[m + 1]:
                l = m + 2
            else:
                r = m

        return nums[l]