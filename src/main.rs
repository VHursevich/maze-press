mod book;
mod maze;
use maze::Maze;
use std::{
    env,
    io::{self, Write},
    process,
};

const USAGE: &str = "maze-press WIDTH HEIGHT SEED [--frontier] [--solve | --stats | --book COUNT]";
#[derive(Clone, Copy)]
struct Design {
    width: usize,
    height: usize,
    seed: u64,
    frontier: bool,
}

impl Design {
    fn draw(&self) -> Result<Maze, &'static str> {
        (if self.frontier {
            Maze::frontier
        } else {
            Maze::carve
        })(self.width, self.height, self.seed)
    }
}

fn run() -> Result<String, &'static str> {
    let mut args = env::args().skip(1);
    let first = args.next().ok_or(USAGE)?;
    if first == "--help" || first == "-h" {
        return Ok(USAGE.into());
    }
    let mut design = Design {
        width: first.parse().map_err(|_| "invalid width")?,
        height: args
            .next()
            .ok_or(USAGE)?
            .parse()
            .map_err(|_| "invalid height")?,
        seed: args
            .next()
            .ok_or(USAGE)?
            .parse()
            .map_err(|_| "invalid seed")?,
        frontier: false,
    };
    let mut mode = None;
    let mut count = 0;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--frontier" if !design.frontier => design.frontier = true,
            "--stats" | "--solve" if mode.is_none() => mode = Some(arg),
            "--book" if mode.is_none() => {
                count = args
                    .next()
                    .ok_or(USAGE)?
                    .parse()
                    .map_err(|_| "invalid book size")?;
                mode = Some(arg);
            }
            _ => return Err(USAGE),
        }
    }
    if mode.as_deref() == Some("--book") {
        return book::render(design, count);
    }
    let maze = design.draw()?;
    if mode.as_deref() == Some("--stats") {
        let s = maze.survey();
        return Ok(format!(
            "moves\tturns\tchoices\tdead_ends\tdeepest_branch\n{}\t{}\t{}\t{}\t{}",
            s.moves, s.turns, s.choices, s.traps, s.depth
        ));
    }
    Ok(maze.svg(mode.is_some()))
}

fn main() -> process::ExitCode {
    match run() {
        Ok(text) => match writeln!(io::stdout().lock(), "{text}") {
            Ok(()) => process::ExitCode::SUCCESS,
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                process::ExitCode::from(2)
            }
        },
        Err(msg) => {
            eprintln!("{msg}");
            process::ExitCode::from(2)
        }
    }
}
