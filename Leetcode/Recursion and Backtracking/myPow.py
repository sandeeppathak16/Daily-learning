def myPow(x: float, n: int) -> float:
    def helper(exp):
        if exp == 0:
            return 1
        half = helper(exp // 2)
        if exp % 2 == 0:
            return half * half
        else:
            return half * half * x

    if n < 0:
        return 1 / helper(-n)
    return helper(n)




# impl Solution {
#     pub fn my_pow(x: f64, n: i32) -> f64 {
#         fn helper(x: f64, n: i64) -> f64 {
#             if n == 0 {
#                 return 1.0;
#             }

#             let half = helper(x, n / 2);

#             if n % 2 == 0 {
#                 half * half
#             } else {
#                 half * half * x
#             }
#         }

#         let n = n as i64;

#         if n < 0 {
#             1.0 / helper(x, -n)
#         } else {
#             helper(x, n)
#         }
#     }
# }
