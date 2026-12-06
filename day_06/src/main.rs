use std::collections::{HashMap, HashSet, VecDeque};

use file_reader::FileReader;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

struct Light {
    connections: HashSet<usize>,
}

fn from_string(s: &str, lights: &mut HashMap<usize, Light>) {
    let splits: Vec<&str> = s.split('-').collect();
    let id = splits[0].parse::<usize>().unwrap();
    let conns: Vec<usize> = splits[1].split(',').map(|v| v.parse().unwrap()).collect();
    lights
        .entry(id)
        .or_insert_with(|| Light {
            connections: HashSet::new(),
        })
        .connections
        .extend(conns.clone());
    for c in conns {
        lights
            .entry(c)
            .or_insert_with(|| Light {
                connections: HashSet::new(),
            })
            .connections
            .insert(id);
    }
}

/// BFS distances from `start` to every light.
fn distances(start: usize, lights: &HashMap<usize, Light>) -> HashMap<usize, usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(cur) = queue.pop_front() {
        let d = dist[&cur];
        for &n in &lights[&cur].connections {
            if !dist.contains_key(&n) {
                dist.insert(n, d + 1);
                queue.push_back(n);
            }
        }
    }
    dist
}

/// The middle of a square grid is the light whose farthest corner is closest.
fn find_middle(lights: &HashMap<usize, Light>) -> usize {
    let corner_dists: Vec<_> = lights
        .iter()
        .filter(|(_, l)| l.connections.len() == 2)
        .map(|(&id, _)| distances(id, lights))
        .collect();
    *lights
        .keys()
        .min_by_key(|id| corner_dists.iter().map(|d| d[id]).max().unwrap())
        .unwrap()
}

fn part_1(input: &[String]) -> String {
    let mut lights: HashMap<usize, Light> = HashMap::new();
    for line in input {
        from_string(line, &mut lights);
    }
    find_middle(&lights).to_string()
}

/// Orients the grid so that the `anchors` (light id, x, y) sit at the given
/// coordinates, and returns the coordinates of `target` as "x,y".
fn locate(input: &[String], anchors: &[(usize, i64, i64)], target: usize) -> String {
    let mut lights: HashMap<usize, Light> = HashMap::new();
    for line in input {
        from_string(line, &mut lights);
    }
    // The grid is square, so the side length is the square root of the light count.
    let side = lights.len().isqrt() as i64;
    let max_coord = side - 1;

    // Build local coordinates from distances to two corners (corners have exactly
    // two connections). Corner `origin` is at (0,0); `x_corner` is a neighbouring
    // corner at (max_coord, 0), i.e. exactly `max_coord` steps away from `origin`.
    let origin = *lights
        .iter()
        .find(|(_, l)| l.connections.len() == 2)
        .unwrap()
        .0;
    let dist_from_origin = distances(origin, &lights);
    let x_corner = *lights
        .iter()
        .find(|(id, l)| l.connections.len() == 2 && dist_from_origin[id] == max_coord as usize)
        .unwrap()
        .0;
    let dist_from_x_corner = distances(x_corner, &lights);

    // For a light at (x, y):
    //   dist_from_origin   = x + y
    //   dist_from_x_corner = (max_coord - x) + y
    // Adding both gives 2y + max_coord, which we solve for y, then x.
    let local_coords = |id: usize| {
        let from_origin = dist_from_origin[&id] as i64;
        let from_x_corner = dist_from_x_corner[&id] as i64;
        let y = (from_origin + from_x_corner - max_coord) / 2;
        let x = from_origin - y;
        (x, y)
    };

    // The real orientation is one of the 8 symmetries of a square (4 rotations,
    // each optionally mirrored). Try each one until all anchors match.
    for symmetry in 0..8 {
        // Local coordinates with the current symmetry applied (before translation).
        let oriented = |id: usize| {
            let (mut x, mut y) = local_coords(id);
            if symmetry & 1 != 0 {
                x = max_coord - x; // mirror horizontally
            }
            if symmetry & 2 != 0 {
                y = max_coord - y; // mirror vertically
            }
            if symmetry & 4 != 0 {
                (x, y) = (y, x); // transpose
            }
            (x, y)
        };

        // The first anchor fixes the translation from local to target coordinates.
        let (first_id, first_x, first_y) = anchors[0];
        let (first_local_x, first_local_y) = oriented(first_id);
        let (shift_x, shift_y) = (first_x - first_local_x, first_y - first_local_y);

        // This symmetry is correct only if every anchor lands on its expected spot.
        let all_anchors_match = anchors.iter().all(|&(id, expected_x, expected_y)| {
            let (x, y) = oriented(id);
            (x + shift_x, y + shift_y) == (expected_x, expected_y)
        });
        if all_anchors_match {
            let (x, y) = oriented(target);
            return format!("{},{}", x + shift_x, y + shift_y);
        }
    }
    panic!("no orientation matches the anchors");
}

fn part_2(input: &[String]) -> String {
    locate(input, &[(1, 47, 30), (2, 29, 59), (3, 56, 35)], 2026)
}

/// Reads and splits the file at `path`. Shared by `main` and the tests so both
/// go through exactly the same code path (change the delimiter in one place).
fn read(path: &str) -> Vec<String> {
    FileReader::new(path)
        .read("\n")
        .unwrap_or_else(|e| panic!("could not read {path}: {e}"))
}

fn main() {
    let input = read(INPUT);
    println!("Part 1: {}", part_1(&input));
    println!("Part 2: {}", part_2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/example.txt");

    #[test]
    fn part_1_example() {
        assert_eq!(part_1(&read(EXAMPLE)), "6");
    }

    #[test]
    fn part_2_example() {
        // Puzzle example: 1 at 11,20, 2 at 10,22, 3 at 12,20 -> light 7 at 12,22
        let anchors = [(1, 11, 20), (2, 10, 22), (3, 12, 20)];
        assert_eq!(locate(&read(EXAMPLE), &anchors, 7), "12,22");
    }
}
