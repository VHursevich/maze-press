//! A perfect maze is a spanning tree of the rectangular grid.
use std::collections::VecDeque;

#[derive(Debug)]
pub struct Maze {
    pub width: usize,
    pub height: usize,
    // Each carved passage points back toward the entrance.
    pub parent: Vec<usize>,
}

fn random(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut x = *state;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

fn neighbors(v: usize, width: usize, cells: usize) -> Vec<usize> {
    let mut list = Vec::with_capacity(4);
    if v % width > 0 {
        list.push(v - 1);
    }
    if v % width + 1 < width {
        list.push(v + 1);
    }
    if v >= width {
        list.push(v - width);
    }
    if v + width < cells {
        list.push(v + width);
    }
    list
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Survey {
    pub moves: usize,
    pub turns: usize,
    pub choices: usize,
    pub traps: usize,
    pub depth: usize,
}

impl Maze {
    pub fn carve(width: usize, height: usize, mut seed: u64) -> Result<Self, &'static str> {
        if !(1..=300).contains(&width) || !(1..=300).contains(&height) {
            return Err("dimensions must be between 1 and 300");
        }
        let mut parent = vec![usize::MAX; width * height];
        parent[0] = 0;
        let mut stack = vec![0];
        while let Some(&v) = stack.last() {
            let mut candidates = neighbors(v, width, parent.len());
            candidates.retain(|&i| parent[i] == usize::MAX);
            if candidates.is_empty() {
                stack.pop();
                continue;
            }
            let next = candidates[(random(&mut seed) % candidates.len() as u64) as usize];
            parent[next] = v;
            stack.push(next);
        }
        Ok(Self {
            width,
            height,
            parent,
        })
    }

    /// Repeatedly pick an edge leaving the carved region. Edges whose
    /// far end has since been visited can be discarded when drawn.
    pub fn frontier(width: usize, height: usize, mut seed: u64) -> Result<Self, &'static str> {
        if !(1..=300).contains(&width) || !(1..=300).contains(&height) {
            return Err("dimensions must be between 1 and 300");
        }
        let mut parent = vec![usize::MAX; width * height];
        parent[0] = 0;
        let mut edges: Vec<_> = neighbors(0, width, parent.len())
            .into_iter()
            .map(|next| (0, next))
            .collect();
        while !edges.is_empty() {
            let at = (random(&mut seed) % edges.len() as u64) as usize;
            let (from, to) = edges.swap_remove(at);
            if parent[to] != usize::MAX {
                continue;
            }
            parent[to] = from;
            for next in neighbors(to, width, parent.len()) {
                if parent[next] == usize::MAX {
                    edges.push((to, next));
                }
            }
        }
        Ok(Self {
            width,
            height,
            parent,
        })
    }

    pub fn survey(&self) -> Survey {
        let path = self.solution();
        let turns = path
            .windows(3)
            .filter(|p| p[1] as isize - p[0] as isize != p[2] as isize - p[1] as isize)
            .count();
        let mut degree = vec![0; self.parent.len()];
        for (i, &p) in self.parent.iter().enumerate().skip(1) {
            degree[i] += 1;
            degree[p] += 1;
        }
        let choices = path[..path.len() - 1]
            .iter()
            .filter(|&&c| degree[c] > if c == 0 { 1 } else { 2 })
            .count();
        let traps = degree
            .iter()
            .enumerate()
            .filter(|&(i, d)| i > 0 && i + 1 < degree.len() && *d == 1)
            .count();
        // Multi-source BFS from every solution cell, following only tree
        // edges. Each off-route branch has exactly one attachment point.
        let mut distance = vec![usize::MAX; degree.len()];
        let mut queue = VecDeque::new();
        for &c in &path {
            distance[c] = 0;
            queue.push_back(c);
        }
        while let Some(c) = queue.pop_front() {
            for next in neighbors(c, self.width, degree.len()) {
                if distance[next] == usize::MAX
                    && (self.parent[c] == next || self.parent[next] == c)
                {
                    distance[next] = distance[c] + 1;
                    queue.push_back(next);
                }
            }
        }
        Survey {
            moves: path.len() - 1,
            turns,
            choices,
            traps,
            depth: *distance.iter().max().unwrap(),
        }
    }

    pub fn solution(&self) -> Vec<usize> {
        let mut v = self.parent.len() - 1;
        let mut path = vec![v];
        while v != 0 {
            v = self.parent[v];
            path.push(v);
        }
        path.reverse();
        path
    }

    pub fn svg(&self, solved: bool) -> String {
        let (w, h) = (self.width * 20, self.height * 20);
        let mut walls = format!("M20 20h{w}v{h}H20Z");
        for (i, &p) in self.parent.iter().enumerate() {
            let (x, y) = (20 + i % self.width * 20, 20 + i / self.width * 20);
            if i % self.width > 0 && p != i - 1 && self.parent[i - 1] != i {
                walls += &format!("M{x} {y}v20");
            }
            if i >= self.width && p != i - self.width && self.parent[i - self.width] != i {
                walls += &format!("M{x} {y}h20");
            }
        }
        let mut svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}">
<rect width="100%" height="100%" fill="white"/>
<path stroke="#171717" stroke-width="2" fill="none" d="{walls}"/>"##,
            w + 40,
            h + 40
        );
        if solved {
            let points = self
                .solution()
                .iter()
                .map(|&i| format!("{},{}", 30 + i % self.width * 20, 30 + i / self.width * 20))
                .collect::<Vec<_>>()
                .join(" ");
            svg += &format!(
                r##"<polyline points="{points}" fill="none" stroke="#b62927" stroke-width="3" stroke-dasharray="5 3" stroke-linejoin="round"/>"##
            );
        }
        svg += &format!(
            r##"<circle cx="30" cy="30" r="7" fill="black"/><rect x="{}" y="{}" width="12" height="12" fill="black"/></svg>"##,
            w + 4,
            h + 4
        );
        svg
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_cell_reaches_start_through_adjacent_steps() {
        for (w, h) in [(1, 1), (1, 20), (14, 1), (13, 19)] {
            for seed in 0..15 {
                for m in [
                    Maze::carve(w, h, seed).unwrap(),
                    Maze::frontier(w, h, seed).unwrap(),
                ] {
                    for i in 0..w * h {
                        let mut cell = i;
                        for _ in 0..w * h {
                            if cell == 0 {
                                break;
                            }
                            let p = m.parent[cell];
                            assert_eq!((p % w).abs_diff(cell % w) + (p / w).abs_diff(cell / w), 1);
                            cell = p;
                        }
                        assert_eq!(cell, 0);
                    }
                    assert_eq!(m.solution().last(), Some(&(w * h - 1)));
                    assert!(m.survey().depth < w * h);
                }
            }
        }
    }
    #[test]
    fn solution_is_optional() {
        let m = Maze::carve(5, 6, 18).unwrap();
        assert!(!m.svg(false).contains("polyline"));
        assert!(m.svg(true).contains("polyline"));
        assert_eq!(m.svg(true), Maze::carve(5, 6, 18).unwrap().svg(true));
    }
    #[test]
    fn allocation_is_bounded() {
        assert!(Maze::carve(0, 8, 2).is_err());
        assert!(Maze::carve(8, usize::MAX, 0).is_err());
    }
}

#[test]
fn finish_marker_is_centered_in_last_cell() {
    let image = Maze::carve(4, 3, 0).unwrap().svg(false);
    assert!(image.contains(r#"<rect x="84" y="64" width="12" height="12""#));
}

#[test]
fn branches_behind_the_finish_do_not_inflate_decisions() {
    // 0 -- 1    2
    // |    |    |
    // 3    4 -- 5
    // 0 is the only decision. From 5, 2 is irrelevant to solving.
    let m = Maze {
        width: 3,
        height: 2,
        parent: vec![0, 0, 5, 0, 1, 4],
    };
    assert_eq!(
        m.survey(),
        Survey {
            moves: 3,
            turns: 2,
            choices: 1,
            traps: 2,
            depth: 1
        }
    );
}

#[test]
fn dead_ends_two_steps_off_the_route() {
    // 0 -- 1 -- 2
    // |    |    |
    // 3    4    5
    // |    |
    // 6    7 -- 8
    let m = Maze {
        width: 3,
        height: 3,
        parent: vec![0, 0, 1, 0, 1, 2, 3, 4, 7],
    };
    assert_eq!(
        m.survey(),
        Survey {
            moves: 4,
            turns: 2,
            choices: 2,
            traps: 2,
            depth: 2
        }
    );
}

#[test]
fn straight_lines_have_no_detours() {
    for (w, h) in [(1, 1), (1, 10), (10, 1)] {
        assert_eq!(
            Maze::frontier(w, h, 0).unwrap().survey(),
            Survey {
                moves: w * h - 1,
                turns: 0,
                choices: 0,
                traps: 0,
                depth: 0
            }
        );
    }
}
