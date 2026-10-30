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