mod compiler;
mod compiler_config;
pub mod graphicslang;
mod layoutparser;

pub use compiler::*;

use crate::compiler_config::Config;
use crate::graphicslang::{GraphicDrawer, GraphicParser};
use crate::layoutparser::LayoutParser;
use macroquad::prelude::*;
use std::fs;
use std::fs::{FileType, ReadDir};
use crate::parser::BigIdentifier;

fn add_folder(dir: ReadDir, vec: &mut Vec<String>){
    for file in dir{
        if let Ok(file) = file{
            if file.path().is_file(){
                vec.push(file.path().into_string().unwrap());
            } else if file.path().is_dir(){
                add_folder(fs::read_dir(file.path()).unwrap(), vec);
            }
        }
    }
}


#[macroquad::main("Sketch")]
async fn main() {

    let mut paths: Vec<String> = Vec::new();

    if let Ok(dir) =  fs::read_dir("source/code/"){
        add_folder(dir, &mut paths);
    } else {
        println!("No code directory found");
    }

    compile(paths, &Config::default());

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
