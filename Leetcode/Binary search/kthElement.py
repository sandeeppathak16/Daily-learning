
# K-th Smallest Element in Two Sorted Arrays
#
# IDEA:
# We need to find the k-th smallest element from two sorted arrays.
# Instead of merging both arrays (which takes O(n1 + n2) time),
# we use binary search to find the correct partition.
#
# PARTITION CONCEPT:
# Imagine dividing all elements into two groups:
#   1. Left partition  -> exactly k elements
#   2. Right partition -> all remaining elements
#
# If every element on the left is <= every element on the right,
# then the k-th smallest element is the largest element on the left.
#
# We don't actually merge the arrays. Instead, we decide how many
# elements to take from each array for the left partition.
#
# 1. Always keep the smaller array as 'a'.
#    We perform binary search on the smaller array to reduce the
#    search space and achieve O(log(min(n1, n2))) time complexity.
#
# 2. cut1 = number of elements taken from array 'a'.
#    cut2 = number of elements taken from array 'b'.
#    Since the left partition must contain exactly k elements:
#        cut1 + cut2 = k
#        cut2 = k - cut1
#
# 3. Find the valid range for cut1:
#    l = max(0, k - n2)
#       Minimum elements we must take from 'a'.
#       Why? 'b' may not have enough elements to provide all k.
#       So 'a' must provide the remaining elements.
#
#    r = min(k, n1)
#       Maximum elements we can take from 'a'.
#       Why? We cannot take more than k elements or more than
#       the total elements available in 'a'.
#
# 4. Use binary search to find the correct cut:
#    cut1 = (l + r) // 2
#    cut2 = k - cut1
#
# 5. Identify the four boundary elements:
#    l1 = last element in the left partition of 'a'
#    l2 = last element in the left partition of 'b'
#    r1 = first element in the right partition of 'a'
#    r2 = first element in the right partition of 'b'
#
#    Use -infinity when a left partition is empty.
#    Use +infinity when a right partition is empty.
#    This handles edge cases without extra conditions.
#
# 6. Check whether the partition is correct:
#       l1 <= r2 AND l2 <= r1
#
#    If both conditions are true, all elements on the left
#    are <= all elements on the right.
#
#    Therefore, return max(l1, l2), because it is the largest
#    element among the first k elements.
#
# 7. If the partition is incorrect, adjust binary search:
#
#    Case 1: l1 > r2
#       We took too many elements from 'a'.
#       Move the cut in 'a' to the LEFT.
#       r = cut1 - 1
#
#    Case 2: Otherwise, l2 > r1
#       We took too few elements from 'a'.
#       Move the cut in 'a' to the RIGHT.
#       l = cut1 + 1
#
# COMPLEXITY:
# Time  : O(log(min(n1, n2)))
# Space : O(1) auxiliary space
#
# KEY TAKEAWAY:
# We are NOT searching for the k-th element directly.
# We are searching for the correct partition.
# Once the partition is correct, the answer is max(l1, l2).



class Solution:
    def kthElement(self, a, b, k):
        n1, n2 = len(a), len(b)

        if n1 > n2:
            return self.kthElement(b, a, k)

        l = max(0, k - n2)
        r = min(k, n1)

        while l <= r:
            cut1 = (l + r) // 2
            cut2 = k - cut1

            l1 = float("-inf") if cut1 == 0 else a[cut1 - 1]
            l2 = float("-inf") if cut2 == 0 else b[cut2 - 1]

            r1 = float("inf") if cut1 == n1 else a[cut1]
            r2 = float("inf") if cut2 == n2 else b[cut2]

            if l1 <= r2 and l2 <= r1:
                return max(l1, l2)

            elif l1 > r2:
                r = cut1 - 1

            else:
                l = cut1 + 1