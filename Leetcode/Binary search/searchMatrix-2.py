
# Search in a Row-wise and Column-wise Sorted Matrix
#
# IDEA:
# Start searching from the TOP-RIGHT corner of the matrix.
#
# 1. Initialize:
#    r = 0          (first row)
#    c = cols - 1   (last column)
#
# 2. Compare the current element with the target:
#
#    If matrix[r][c] == target:
#       Target found, return True.
#
#    If matrix[r][c] < target:
#       Move DOWN (r += 1).
#       Why? All elements to the LEFT are even smaller,
#       so they cannot be the target.
#
#    If matrix[r][c] > target:
#       Move LEFT (c -= 1).
#       Why? All elements BELOW are even larger,
#       so they cannot be the target.
#
# 3. Continue until the target is found or we move
#    outside the matrix boundaries.
#
# 4. If the loop ends, return False.
#
# COMPLEXITY:
# Time  : O(R + C) - At most R downward and C leftward moves.
# Space : O(1)
#
# KEY TAKEAWAY:
# Start at the top-right corner:
#   Smaller than target -> Move DOWN.
#   Greater than target -> Move LEFT.
#
# Each move eliminates an entire row or column from consideration.


class Solution:
    def searchMatrix(self, matrix: List[List[int]], target: int) -> bool:
        rows = len(matrix)
        cols = len(matrix[0])

        r = 0
        c = cols - 1

        while r < rows and c >= 0:
            if matrix[r][c] == target:
                return True

            elif matrix[r][c] < target:
                r += 1
            else:
                c -= 1

        return False 
        