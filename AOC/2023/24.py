import re
from sympy import symbols, Eq, solve


def _solve(filename='4.txt'):
    pattern = r"(-?\d+),\s*(-?\d+),\s*(-?\d+)\s*@\s*(-?\d+),\s*(-?\d+),\s*(-?\d+)"

    inputs = []
    with open(filename, 'r') as f:
        for line in f.readlines():
            line = line.strip()
            match = re.match(pattern, line)
            inputs.append(list(map(int, match.groups())))

    t1, t2 = symbols("t1 t2")

    minimum = 200000000000000
    maximum = 400000000000000

    count = 0

    for i, (x1, y1, z1, vx1, vy1, vz1) in enumerate(inputs):
        for j in range(i + 1, len(inputs)):
            x2, y2, z2, vx2, vy2, vz2 = inputs[j]

            if vx1 * vy2 == vy1 * vx2:
                continue

            equation_x = Eq(x1 + t1 * vx1, x2 + t2 * vx2)
            equation_y = Eq(y1 + t1 * vy1, y2 + t2 * vy2)

            solution = solve(
                (equation_x, equation_y),
                (t1, t2),
                dict=True
            )

            if not solution:
                continue

            time1 = solution[0][t1]
            time2 = solution[0][t2]

            if time1 < 0 or time2 < 0:
                continue

            x = x1 + vx1 * time1
            y = y1 + vy1 * time1

            if minimum <= x <= maximum and minimum <= y <= maximum:
                count += 1

    print(count)

_solve()




        

                


