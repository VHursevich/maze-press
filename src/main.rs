//! A perfect maze is a spanning tree of the rectangular grid.
use std::{env, process};

#[derive(Debug)]
struct Maze {
    width: usize,
    height: usize,
    // Each carved passage points back toward the entrance.
    parent: Vec<usize>,
}

fn random(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut x = *state;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

impl Maze {
    fn carve(width: usize, height: usize, mut seed: u64) -> Result<Self, &'static str> {
        if !(1..=300).contains(&width) || !(1..=300).contains(&height) {
            return Err("dimensions must be between 1 and 300");
        }
        let mut parent = vec![usize::MAX; width * height];
        parent[0] = 0;
        let mut stack = vec![0];
        while let Some(&v) = stack.last() {
            let mut candidates = Vec::with_capacity(4);
            if v % width > 0 {
                candidates.push(v - 1)
            }
            if v % width + 1 < width {
                candidates.push(v + 1)
            }
            if v >= width {
                candidates.push(v - width)
            }
            if v + width < parent.len() {
                candidates.push(v + width)
            }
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

    fn solution(&self) -> Vec<usize> {
        let mut v = self.parent.len() - 1;
        let mut path = vec![v];
        while v != 0 {
            v = self.parent[v];
            path.push(v);
        }
        path.reverse();
        path
    }

    fn svg(&self, solved: bool) -> String {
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

fn run() -> Result<(), &'static str> {
    let a: Vec<_> = env::args().skip(1).collect();
    if a.len() != 3 && !(a.len() == 4 && a[3] == "--solve") {
        return Err("usage: maze-press WIDTH HEIGHT SEED [--solve]");
    }
    let maze = Maze::carve(
        a[0].parse().map_err(|_| "invalid width")?,
        a[1].parse().map_err(|_| "invalid height")?,
        a[2].parse().map_err(|_| "invalid seed")?,
    )?;
    println!("{}", maze.svg(a.len() == 4));
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_cell_reaches_start_through_adjacent_steps() {
        for (w, h) in [(1, 1), (1, 20), (14, 1), (13, 19)] {
            for seed in 0..15 {
                let m = Maze::carve(w, h, seed).unwrap();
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
