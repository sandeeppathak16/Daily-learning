
def solve(filename="3.txt"):
    with open(filename, "r") as file:
        grid = [list(line.strip()) for line in file]

    rows = len(grid)
    cols = len(grid[0])

    directions = [
        (0, 1), (0, -1),
        (1, 0), (-1, 0),
        (-1, -1), (1, -1),
        (-1, 1), (1, 1),
    ]

    numbers = set()
    gear_ratio_sum = 0

    for row in range(rows):
        for col in range(cols):
            cell = grid[row][col]

            if cell == "." or cell.isdigit():
                continue

            adjacent_numbers = set()

            for row_offset, col_offset in directions:
                number_row = row + row_offset
                number_col = col + col_offset

                if not (
                    0 <= number_row < rows
                    and 0 <= number_col < cols
                    and grid[number_row][number_col].isdigit()
                ):
                    continue

                start_col = number_col
                end_col = number_col

                while (
                    start_col >= 0
                    and grid[number_row][start_col].isdigit()
                ):
                    start_col -= 1

                while (
                    end_col < cols
                    and grid[number_row][end_col].isdigit()
                ):
                    end_col += 1

                number_position = (number_row, (start_col, end_col))

                numbers.add(number_position)
                adjacent_numbers.add(number_position)

            if cell == "*" and len(adjacent_numbers) == 2:
                gear_ratio = 1

                for number_row, (start_col, end_col) in adjacent_numbers:
                    number = int(
                        "".join(grid[number_row][start_col + 1:end_col])
                    )
                    gear_ratio *= number

                gear_ratio_sum += gear_ratio

    part_number_sum = 0

    for row, (start_col, end_col) in numbers:
        number = int(
            "".join(grid[row][start_col + 1:end_col])
        )
        part_number_sum += number

    return part_number_sum, gear_ratio_sum


print(solve())
