//! A booklet is a reproducible sequence of distinct puzzles. Order by
//! choices along the answer route, then by the longest wrong branch.
use super::{maze::Survey, Design, Maze};
use std::fmt::Write;

struct Sheet {
    maze: Maze,
    seed: u64,
    survey: Survey,
}

fn select(design: Design, count: usize) -> Result<Vec<Sheet>, &'static str> {
    if !(1..=36).contains(&count) {
        return Err("book size must be 1 to 36");
    }
    if !(2..=80).contains(&design.width) || !(2..=80).contains(&design.height) {
        return Err("book dimensions must be 2 to 80");
    }
    if design.width * design.height * count > 60000 {
        return Err("book exceeds 60000 cells");
    }
    let mut sheets: Vec<Sheet> = vec![];
    for offset in 0..count * 16 {
        let seed = design.seed.wrapping_add(offset as u64);
        let maze = Design { seed, ..design }.draw()?;
        if sheets.iter().any(|s| s.maze.parent == maze.parent) {
            continue;
        }
        sheets.push(Sheet {
            seed,
            survey: maze.survey(),
            maze,
        });
        if sheets.len() == count {
            break;
        }
    }
    if sheets.len() < count {
        return Err("too few distinct puzzles found, try a larger grid");
    }
    sheets.sort_by_key(|s| (s.survey.choices, s.survey.depth, s.survey.moves));
    Ok(sheets)
}

pub fn render(design: Design, count: usize) -> Result<String, &'static str> {
    let sheets = select(design, count)?;
    let method = if design.frontier {
        "frontier"
    } else {
        "depth first"
    };
    let mut doc = format!(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Maze Press · {} × {} · {method}</title>
<style>{}</style></head>
<body><main>
<header><h1>Maze Press</h1><p>From the dot to the square. Use arrow keys or tap the next cell. Backtrack with Undo. Print for clean sheets followed by the answer key.</p></header>
"#,
        design.width,
        design.height,
        include_str!("paper.css")
    );
    for (i, sheet) in sheets.iter().enumerate() {
        let n = i + 1;
        writeln!(doc,r##"<section class="puzzle" data-width="{}" data-tree="{:?}">
<div class="line"><h2>Maze {n:02}</h2><span>{method} · seed {}</span></div>
<div class="board" tabindex="0" role="group" aria-label="Maze {n}. Use arrow keys to move.">{}</div>
<div class="actions"><button type="button" class="undo">Undo</button><button type="button" class="reset">Reset</button><output aria-live="polite"></output><a href="#key-{n}">Answer {n}</a></div>
</section>"##,design.width,sheet.maze.parent,sheet.seed,sheet.maze.svg(false)).unwrap();
    }
    doc.push_str("<aside aria-label=\"Answer key\">\n");
    for (i, sheet) in sheets.iter().enumerate() {
        let n = i + 1;
        let s = sheet.survey;
        writeln!(
            doc,
            r#"<section class="key" id="key-{n}"><h2>Answer {n:02}</h2>
<p>{} moves · {} choices · {} turns</p>{}</section>"#,
            s.moves,
            s.choices,
            s.turns,
            sheet.maze.svg(true)
        )
        .unwrap();
    }
    write!(
        doc,
        "</aside></main><script>{}</script></body></html>",
        include_str!("play.js")
    )
    .unwrap();
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn design() -> Design {
        Design {
            width: 7,
            height: 9,
            seed: u64::MAX,
            frontier: true,
        }
    }
    #[test]
    fn sorted_distinct_and_wrapping_seed() {
        let sheets = select(design(), 8).unwrap();
        assert!(sheets.iter().any(|s| s.seed == 0));
        for (i, s) in sheets.iter().enumerate() {
            assert!(sheets[..i]
                .iter()
                .all(|other| other.survey.choices <= s.survey.choices
                    && s.maze.parent != other.maze.parent));
        }
    }
    #[test]
    fn prevent_unprintable_or_huge_books() {
        for n in [0, 37, usize::MAX] {
            assert!(select(design(), n).is_err());
        }
        assert!(select(
            Design {
                width: 80,
                height: 80,
                ..design()
            },
            10
        )
        .is_err());
        assert!(select(
            Design {
                width: 2,
                height: 2,
                ..design()
            },
            5
        )
        .is_err());
    }
    #[test]
    fn emit_all_answers_separately() {
        let doc = render(design(), 4).unwrap();
        assert_eq!(doc, render(design(), 4).unwrap());
        let (puzzles, answers) = doc.split_once("<aside").unwrap();
        assert_eq!(puzzles.matches("data-tree=").count(), 4);
        assert!(!puzzles.contains("<polyline"));
        assert_eq!(answers.matches("<polyline").count(), 4);
    }
}
