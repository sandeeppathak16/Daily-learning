
# Find a Peak Element in a 2D Matrix
#
# IDEA:
# Use binary search on columns instead of searching every element.
# A peak is an element greater than its four adjacent neighbours.
#
# 1. Binary search over columns:
#    Select the middle column (m).
#
# 2. Find the maximum element in that column:
#    mxrow(m) returns the row index of the maximum element.
#
#    Its top and bottom neighbours cannot be larger because
#    it is the maximum element in its column.
#
# 3. Compare this element with its LEFT and RIGHT neighbours:
#
#    If both neighbours are smaller:
#       We found a peak. Return [row, col].
#
#    If the left neighbour is greater:
#       Move binary search to the LEFT half.
#       r = m - 1
#
#    Otherwise:
#       The right neighbour is greater.
#       Move binary search to the RIGHT half.
#       l = m + 1
#
# 4. Treat out-of-bound neighbours as -infinity so that
#    boundary elements can also be peaks.
#
# COMPLEXITY:
# Time  : O(R * log(C))
# Space : O(1)
#
# KEY TAKEAWAY:
# Find the maximum element in the middle column.
# If it is not a peak, move towards the larger horizontal neighbour.
# A peak is guaranteed to exist in that direction.



class Solution:
    def findPeakGrid(self, mat: list[list[int]]) -> list[int]:
        rows = len(mat)
        cols = len(mat[0])

        l = 0
        r = cols - 1

        def mxrow(c):
            maxr = float("-inf")
            maxi = -1

            for row in range(rows):
                if mat[row][c] > maxr:
                    maxr = mat[row][c]
                    maxi = row

            return maxi

        while l <= r:
            m = (r + l) // 2

            maxrow = mxrow(m)

            left = mat[maxrow][m - 1] if m > 0 else float("-inf")
            right = mat[maxrow][m + 1] if m + 1 < cols else float("-inf")

            if left < mat[maxrow][m] and mat[maxrow][m] > right:
                return [maxrow, m]

            elif left > mat[maxrow][m]:
                r = m - 1

            else:
                l = m + 1

        return [-1, -1]
