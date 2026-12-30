mod compiler;
mod compiler_config;
pub mod graphicslang;
mod layoutparser;

pub use compiler::*;

use crate::compiler_config::Config;
use crate::graphicslang::{GraphicDrawer, GraphicParser};
use crate::layoutparser::LayoutParser;
use crate::lexer::Lexer;
use crate::parser::{DrawTree, Parser};
use macroquad::prelude::*;
use num_traits::Num;
use std::fs;


#[macroquad::main("Sketch")]
async fn main() {
    let file = fs::read_to_string("source/code/test.java").unwrap();

    let c = &Config::default();

    let a = Lexer::new(&*file, c).lex();

    let mut b = Parser::new(a, &c);
    let b = b.parse();

    println!();
    println!("-----------------------------------------------");
    println!();
    b.draw_tree();
    println!();
    println!("-----------------------------------------------");
    println!();


    let mut gdrawer = GraphicDrawer::new();
    let mut gparser = GraphicParser::new();
    let file = fs::read_to_string("source/gui/draw/default.cve");
    gparser.parse_graphics_lang(&*file.unwrap_or_default());

    let std_atr = GraphicDrawer::attributes(
        200.0,
        75.0,
        100.0,
        100.0,
        Color::from_rgba(255, 0, 255, 255),
        Color::from_rgba(0, 255, 255, 255),
        5.0,
        5.0,
    );
    set_default_font(load_ttf_font("source/gui/fonts/roboto.ttf").await.unwrap());

    let mut a = LayoutParser::new();
    let file = fs::read_to_string("source/gui/main.xml");
    a.parse_layout(&*file.unwrap_or(String::new()));
    loop {
        clear_background(BLACK);

        layoutparser::draw(a.output, &mut gdrawer, &gparser.output);

        next_frame().await;
    }
}
