
# Row With Maximum Number of 1s
#
# IDEA:
# Every row is sorted (all 0s followed by all 1s).
# So, use binary search to find the first occurrence of 1 in each row.
#
# 1. Find the first index containing 1 using lower bound:
#    If arr[m] >= 1, it could be the first 1, so search LEFT.
#    Otherwise, search RIGHT.
#
# 2. If no 1 is found, return -1 for that row.
#
# 3. Calculate the number of 1s:
#    ones = len(row) - first_index
#
# 4. Compare the number of 1s in each row and store the
#    index of the row having the maximum number of 1s.
#
# 5. Return the row index (-1 if no 1 exists in the matrix).
#
# COMPLEXITY:
# Time  : O(R * log(C))
# Space : O(1)
#
# KEY TAKEAWAY:
# Instead of counting 1s one by one, use binary search to
# find the first 1. Everything after that index is also 1.


def rowWithMax1s(self, mat):

    def lowerbound(arr):
        l = 0
        r = len(arr) - 1
        ans = -1

        while l <= r:
            m = (l + r) // 2

            if arr[m] >= 1:
                ans = m
                r = m - 1
            else:
                l = m + 1

        return ans

    ans = -1
    max_ones = 0

    for i, row in enumerate(mat):
        findex = lowerbound(row)

        if findex != -1:
            ones = len(row) - findex

            if ones > max_ones:
                max_ones = ones
                ans = i

    return ans
