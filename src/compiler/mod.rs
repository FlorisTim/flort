use std::fs;
use colored::Colorize;
use crate::compiler_config::{Config, Global, WARN_COUNT};
use crate::lexer::Lexer;
use crate::parser::{Classes, DrawTree, Parser};
use crate::semantic_analyser::SemanticAnalyser;

pub mod lexer;
pub mod parser;
pub mod semantic_analyser;

pub fn compile(files: Vec<String>, config: &Config) {

    let mut code: Vec<String> = Vec::new();
    let mut classes:  Vec<Classes> = Vec::new();

    for str in files{
        let file = fs::read_to_string(str).unwrap();
        code.push(file);
    }

    for str in &code{
        let a = Lexer::new(str, config).lex();
        let b = Parser::new(a, config).parse();
        classes.push(b);
    }

    let c = SemanticAnalyser::new(classes, config).analyse();

    let warns = unsafe {WARN_COUNT};
    println!();
    if warns > 0 {
        println!("---------------------------------------");
        println!(" {} {}{}", warns, "Warning".bright_yellow(), if warns != 1 { "s" } else { "" }.yellow());
    }
    println!("------------------AST------------------");
    for class in c{
        println!();
        class.draw_tree();
    }
    println!();
    println!("---------------------------------------");
    println!();
}