class Solution:
    def findMin(self, nums: list[int]) -> int:
        l = 0
        r = len(nums) - 1

        while l <= r:
            m = (l + r) // 2

            # if mid element is greater then right most element
            # then smallest will be some where in right side 
            if nums[m] > nums[r]:
                l = m + 1
            # if mid is less then the right side 
            # then smallest will be some where in l to m
            elif nums[m] < nums[r]:
                r = m
            # if mid and right is equal then we don't know which side
            # smallest is there so we could safly ignore right 
            else:
                r -= 1

        return nums[l]
