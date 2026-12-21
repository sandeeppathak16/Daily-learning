
# Minimize Maximum Distance Between Gas Stations
#
# IDEA:
# We are given positions of existing gas stations and can add
# at most k new stations.
#
# Our goal is to place these new stations such that the maximum
# distance between any two adjacent stations is as small as possible.
#
# Instead of directly finding where to place stations, we use
# BINARY SEARCH ON THE ANSWER.
#
# We guess a maximum allowed distance (dist) and check whether
# we can achieve it using at most k new stations.
#
# 1. Calculate gaps between existing stations:
#    gaps = arr[i+1] - arr[i]
#
#    Each gap represents the distance between two adjacent
#    existing gas stations.
#
#    We only need to distribute new stations inside these gaps.
#
# 2. Define the binary search range:
#    l = 0
#       Theoretically, the minimum possible distance.
#       We cannot actually achieve a distance of zero.
#
#    r = max(gaps)
#       The largest existing gap.
#       This is always feasible because we can add zero stations
#       and allow the maximum distance to remain unchanged.
#
# 3. Create can_place(dist):
#    This function answers:
#       "If the maximum allowed distance is dist,
#        how many new stations do we need?"
#
#    For each gap:
#
#       required = ceil(gap / dist) - 1
#
#    WHY?
#    If a gap has length 10 and the maximum allowed distance
#    is 4, we need to divide it into at least 3 smaller segments:
#
#          10
#       |-------|-------|-------|
#          4       4       2
#
#    Number of segments = ceil(10 / 4) = 3
#    New stations needed = segments - 1 = 2
#
#    Therefore:
#       new stations = ceil(gap / dist) - 1
#
#    Add the required stations from every gap.
#
#    If total required stations > k:
#       Return False (not possible).
#
#    Otherwise:
#       Return True (possible).
#
#    We return False immediately when the required stations
#    exceed k because checking the remaining gaps is unnecessary.
#
# 4. Binary search on the answer:
#    m = (l + r) / 2
#
#    We are guessing that the maximum allowed distance is m.
#
#    If can_place(m) is True:
#       We can achieve this distance.
#       But maybe we can achieve an even smaller distance.
#       So move right boundary left:
#           r = m
#
#    If can_place(m) is False:
#       We need more stations than allowed.
#       Therefore, the distance is too small.
#       Increase the distance:
#           l = m
#
# 5. Why use while r - l > 1e-6?
#    We are searching for a decimal answer, not an integer.
#    We continue binary search until the search range becomes
#    smaller than our acceptable precision (0.000001).
#
# 6. Why return r?
#    r always represents a feasible distance.
#    l represents an infeasible distance.
#    We keep narrowing the gap between them.
#    So when the loop ends, r is approximately the smallest
#    feasible maximum distance.
#
# COMPLEXITY:
#    Let n = number of existing gas stations.
#    Time  : O(n * log(max_gap / epsilon))
#    Space : O(n) for storing the gaps.
#
# KEY TAKEAWAY:
#    We are NOT directly deciding where to place new stations.
#    We are guessing the maximum allowed distance and checking
#    whether k new stations are sufficient.
#
#    Smaller distance -> more new stations required.
#    Larger distance  -> fewer new stations required.
#
#    Binary search finds the smallest feasible distance.



import math

def minimize_max_distance(arr, k):

    # Step 1: Calculate distances between existing stations
    gaps = [
        arr[i + 1] - arr[i]
        for i in range(len(arr) - 1)
    ]

    # Step 2: Define the answer search space
    l = 0
    r = max(gaps)

    # Step 3: Check if a guessed distance is possible
    def can_place(dist):
        required = 0

        for gap in gaps:

            # Minimum new stations needed for this gap
            required += math.ceil(gap / dist) - 1

            # Already exceeded our station budget
            if required > k:
                return False

        return True

    # Step 4: Binary search for the minimum feasible distance
    while r - l > 1e-6:

        m = (l + r) / 2

        if can_place(m):
            # Possible: try a smaller distance
            r = m
        else:
            # Impossible: increase the distance
            l = m

    # Step 5: Return the smallest feasible boundary
    return r
