use std::fmt::Arguments;
use colored::Colorize;
use crate::lexer::NumberType;
use crate::lexer::NumberType::{F32, F64};

pub struct Config<'a> {
    pub normal_chars: &'a str,
    pub syntax_chars: &'a str,
    pub string_symbols: &'a [(&'a str, &'a str)],
    pub number_types: &'a[(&'a str, NumberType)],
    pub number_bases: &'a[(&'a str, u32)],
    pub keywords: &'a[&'a str],
    pub complex_symbols: &'a [&'a str],
    pub constants: &'a [&'a str],
}

impl<'a> Config<'a>{
    pub fn default() -> Config<'a>{
        Config{
            normal_chars:  "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_1234567890",
            syntax_chars:  "!@#$%^&*<({[]})>-=+:;\\,./?\"'",
            string_symbols: &[("\"","\"")],
            number_types: &[("f", F32), ("F", F32), ("d", F64), ("D", F64)],
            number_bases: &[("0x", 16), ("0", 8), ("0b", 2), ("0o", 8)],
            keywords: &["if", "else", "while", "class", "let","new","return"],
            complex_symbols: &["+=","-=","/=","^=", ">>=", "<<=", "~=", "..","==","!=",">=","<=","=>"],
            constants: &["true","false","null"]
        }
    }
}

pub struct Global;
impl Global{
    pub fn error(err: Arguments) -> !{
        println!("{}{}","error: ".red().on_black(),format!("{}", err).bright_yellow().on_black());
        std::process::exit(-1)
    }
}