use crate::graphicslang;
use std::fs::{metadata};
use std::process::exit;
use colored::Colorize;

pub struct Source {
    draw_calls: Vec<graphicslang::DrawELement>,
}

pub struct SourceReader<'a> {
    pub path: &'a str,
}

impl<'a> SourceReader<'a> {
    pub fn new(path: &'a str) -> SourceReader<'a> {
        Self { path }
    }

    pub fn create_source(&mut self) -> Source {
        let mut out = Source {
            draw_calls: Vec::new(),
        };

        out
    }

    pub fn dir_exists(&self, sub: &str) -> bool {
        let owned_root = self.path.to_owned();

        let path = owned_root + sub;
        if let Ok(a) = metadata(path) {a.is_dir()} else { false }
    }

    pub fn valid(&self) -> bool {
        let mut out = true;
        out &= self.dir_exists("/code");
        if !out { println!("{} {}", "crucial directory missing:".red(), "/code".on_white().black()) }
        out &= self.dir_exists("/gui");
        if !out { println!("{} {}", "crucial directory missing:".red(), "/gui".on_white().black()) }
        out &= self.dir_exists("/gui/attributes");
        if !out { println!("{} {}", "crucial directory missing:".red(), "/gui/attributes".on_white().black()) }
        out &= self.dir_exists("/gui/draw");
        if !out { println!("{} {}", "crucial directory missing:".red(), "/gui/draw".on_white().black()) }
        out &= self.dir_exists("/gui/fonts");
        if !out { println!("{} {}", "crucial directory missing:".red(), "/gui/fonts".on_white().black()) }
        if !out{ exit(65) }
        true
    }
}
