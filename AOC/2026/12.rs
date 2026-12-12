use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::{fs, thread};

const INF: u64 = u64::MAX;
const LEVELS: usize = 9;
const TOP: usize = 0;
const BOTTOM: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

struct Room {
    name: char,
    template: Vec<Vec<char>>,
    floor: Vec<Vec<bool>>,
}

fn parse(text: &str) -> Vec<Room> {
    let mut rooms = Vec::new();
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    while let Some(line) = lines.next() {
        if !line.starts_with("Room ") {
            continue;
        }
        let name = line.split('"').nth(1).and_then(|s| s.chars().next()).expect("bad room header");
        let mut grid = || -> Vec<Vec<char>> {
            let first: Vec<char> = lines.next().expect("missing grid").chars().collect();
            let n = first.len();
            let mut g = vec![first];
            for _ in 1..n {
                g.push(lines.next().expect("short grid").chars().collect());
            }
            g
        };
        let template = grid();
        let floor = grid().iter().map(|r| r.iter().map(|&c| c == '.').collect()).collect();
        rooms.push(Room { name, template, floor });
    }
    rooms
}

type Matrix = Vec<u64>;

fn base_matrix(room: &Room, offsets: &[usize]) -> Matrix {
    let k = room.floor.len();
    let m = offsets.len();
    let cell = |side: usize, o: usize| match side {
        TOP => (0, o),
        BOTTOM => (k - 1, o),
        LEFT => (o, 0),
        _ => (o, k - 1),
    };
    let mut out = vec![INF; 16 * m * m];
    for a in 0..4 * m {
        let (r, c) = cell(a / m, offsets[a % m]);
        if !room.floor[r][c] {
            continue;
        }
        let mut dist = vec![INF; k * k];
        dist[r * k + c] = 0;
        let mut queue = VecDeque::from([(r, c)]);
        while let Some((r, c)) = queue.pop_front() {
            for (nr, nc) in [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)] {
                if nr < k && nc < k && room.floor[nr][nc] && dist[nr * k + nc] == INF {
                    dist[nr * k + nc] = dist[r * k + c] + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
        for b in 0..4 * m {
            let (r, c) = cell(b / m, offsets[b % m]);
            out[a * 4 * m + b] = dist[r * k + c];
        }
    }
    out
}

fn dijkstra(children: &[&Matrix], n: usize, m: usize, sources: &[usize]) -> Vec<u64> {
    let ports = 4 * m;
    let total = n * n * ports;
    let mut dist = vec![INF; total];
    let mut need_internal = vec![false; total];
    let mut heap = BinaryHeap::new();
    for &s in sources {
        dist[s] = 0;
        need_internal[s] = true;
        heap.push(Reverse((0u64, s)));
    }
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        let child = u / ports;
        let port = u % ports;
        let (row, col) = (child / n, child % n);
        let (side, idx) = (port / m, port % m);

        let next = match side {
            TOP if row > 0 => Some((child - n, BOTTOM)),
            BOTTOM if row + 1 < n => Some((child + n, TOP)),
            LEFT if col > 0 => Some((child - 1, RIGHT)),
            RIGHT if col + 1 < n => Some((child + 1, LEFT)),
            _ => None,
        };
        if let Some((c, s)) = next {
            let v = c * ports + s * m + idx;
            if children[c][(s * m + idx) * (ports + 1)] != INF && d + 1 < dist[v] {
                dist[v] = d + 1;
                need_internal[v] = true;
                heap.push(Reverse((d + 1, v)));
            }
        }

        if need_internal[u] {
            let rowv = &children[child][port * ports..(port + 1) * ports];
            for (p, &w) in rowv.iter().enumerate() {
                if w == INF {
                    continue;
                }
                let v = child * ports + p;
                if d + w < dist[v] {
                    dist[v] = d + w;
                    need_internal[v] = false;
                    heap.push(Reverse((d + w, v)));
                }
            }
        }
    }
    dist
}

fn border_node(side: usize, i: usize, n: usize, m: usize) -> usize {
    let (t, idx) = (i / m, i % m);
    let child = match side {
        TOP => t,
        BOTTOM => (n - 1) * n + t,
        LEFT => t * n,
        _ => t * n + n - 1,
    };
    child * 4 * m + side * m + idx
}

fn solve(rooms: &[Room], max_ports: usize, prune: bool, threads: usize) -> Option<u64> {
    let n = rooms[0].template.len();
    let k = rooms[0].floor.len();
    let id = |c: char| rooms.iter().position(|r| r.name == c).unwrap_or_else(|| panic!("unknown room {}", c));
    let templates: Vec<Vec<usize>> = rooms
        .iter()
        .map(|r| r.template.iter().flatten().map(|&c| id(c)).collect())
        .collect();

    let mut offsets: Vec<usize> = (0..k)
        .filter(|&o| {
            rooms.iter().any(|r| r.floor[0][o] || r.floor[k - 1][o] || r.floor[o][0] || r.floor[o][k - 1])
        })
        .collect();
    let mut matrices: Vec<Matrix> = rooms.iter().map(|r| base_matrix(r, &offsets)).collect();
    let mut size = k;

    for _level in 1..LEVELS {
        let m = offsets.len();
        let live: Vec<usize> = (0..n * m)
            .filter(|&i| {
                !prune || templates.iter().any(|t| {
                    (0..4).any(|s| {
                        let node = border_node(s, i, n, m);
                        let (child, port) = (node / (4 * m), node % (4 * m));
                        let row = &matrices[t[child]][port * 4 * m..(port + 1) * 4 * m];
                        row.iter().filter(|&&d| d != INF).count() > 1
                    })
                })
            })
            .collect();
        let keep = live.len().min(max_ports);
        let chosen: Vec<usize> = (0..keep).map(|i| live[(2 * i + 1) * live.len() / (2 * keep)]).collect();
        if keep == 0 {
            return None;
        }

        let next: Vec<Matrix> = templates
            .iter()
            .map(|t| {
                let children: Vec<&Matrix> = t.iter().map(|&x| &matrices[x]).collect();
                let ends: Vec<usize> = (0..4)
                    .flat_map(|s| chosen.iter().map(move |&i| border_node(s, i, n, m)))
                    .collect();
                let mut out = vec![INF; ends.len() * ends.len()];
                let per_thread = ends.len().div_ceil(threads);
                thread::scope(|scope| {
                    for (j, block) in out.chunks_mut(per_thread * ends.len()).enumerate() {
                        let (children, ends) = (&children, &ends);
                        scope.spawn(move || {
                            for (a, row) in block.chunks_mut(ends.len()).enumerate() {
                                let src = ends[j * per_thread + a];
                                let ports = 4 * m;
                                if children[src / ports][(src % ports) * (ports + 1)] == INF {
                                    continue;
                                }
                                let dist = dijkstra(children, n, m, &[src]);
                                for (slot, &e) in row.iter_mut().zip(ends) {
                                    *slot = dist[e];
                                }
                            }
                        });
                    }
                });
                out
            })
            .collect();

        offsets = chosen.iter().map(|&i| (i / m) * size + offsets[i % m]).collect();
        matrices = next;
        size *= n;
    }

    let m = offsets.len();
    let root = id('T');
    let children: Vec<&Matrix> = templates[root].iter().map(|&x| &matrices[x]).collect();
    let open = |node: usize| children[node / (4 * m)][(node % (4 * m)) * (4 * m + 1)] != INF;
    let sources: Vec<usize> = (0..n * m).map(|i| border_node(LEFT, i, n, m)).filter(|&x| open(x)).collect();
    let dist = dijkstra(&children, n, m, &sources);
    (0..n * m)
        .map(|i| dist[border_node(RIGHT, i, n, m)])
        .min()
        .filter(|&d| d != INF)
}

fn main() {
    let text = fs::read_to_string("12.txt").unwrap_or_else(|e| panic!("cannot read {}", e));
    let rooms = parse(&text);
    eprintln!(
        "{} room types, {}x{} templates, {}x{} floors",
        rooms.len(),
        rooms[0].template.len(),
        rooms[0].template.len(),
        rooms[0].floor.len(),
        rooms[0].floor.len()
    );
    let threads = thread::available_parallelism().map_or(4, |x| x.get());

    let mut best: Option<u64> = None;
    for max_ports in [5, 10, 15, 25, 35, 50, 75, 100] {
        for prune in [false, true] {
            let found = solve(&rooms, max_ports, prune, threads);
            best = best.into_iter().chain(found).min();
        }
        match best {
            Some(steps) => eprintln!("  up to {:>3} doorways per side: best so far {}", max_ports, steps),
            None => eprintln!("  up to {:>3} doorways per side: no path yet", max_ports),
        }
    }
    match best {
        Some(steps) => println!("Fewest steps: {}", steps),
        None => println!("No path found"),
    }
}