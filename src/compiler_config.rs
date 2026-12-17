use crate::lexer::Constant::*;
use crate::lexer::Keyword::*;
use crate::lexer::ValueType::*;
use crate::lexer::{Constant, Keyword, ValueType};
use colored::Colorize;
use std::collections::HashMap;
use std::fmt::Arguments;

pub struct Config<'a> {
    pub normal_chars: &'a str,
    pub syntax_chars: &'a str,
    pub string_symbols: &'a [(&'a str, &'a str)],
    pub number_types: &'a [(&'a str, ValueType<'a>)],
    pub number_bases: &'a [(&'a str, u32)],
    pub keywords: HashMap<&'a str, Keyword>,
    pub complex_symbols: &'a [&'a str],
    pub constants: HashMap<&'a str, Constant>,
    pub types: HashMap<&'a str, ValueType<'a>>,
}

impl<'a> Config<'a> {
    pub fn default() -> Config<'a> {
        Config {
            normal_chars: "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_1234567890",
            syntax_chars: "!@#$%^&*<({[]})>-=+:;\\,./?\"'",
            string_symbols: &[("\"", "\"")],
            number_types: &[("f", F32), ("F", F32), ("d", F64), ("D", F64)],
            number_bases: &[("0x", 16), ("0", 8), ("0b", 2), ("0o", 8)],
            keywords: HashMap::from([
                ("if", If),
                ("else", Else),
                ("while", While),
                ("class", Class),
                ("new", New),
                ("return", Return),
                ("public", Public),
                ("{", EnterScope),
                ("}", ExitScope),
                ("abstract", Abstract),
                ("final", Final),
                ("static", Static),
            ]),
            complex_symbols: &[
                "+=", "-=", "/=", "^=", ">>=", "<<=", "~=", "..", "==", "!=", ">=", "<=", "=>",
            ],
            constants: HashMap::from([("true", True), ("false", False), ("null", Null)]),
            types: HashMap::from([
                ("int", I32),
                ("long", I64),
                ("float", F32),
                ("double", F64),
                ("char", Char),
                ("String", String),
                ("boolean", Bool),
                ("void", Void),
            ]),
        }
    }
}

pub struct Global;
impl Global {
    pub fn error(err: Arguments) -> ! {
        println!(
            "{}{}",
            "error: ".red().on_black(),
            format!("{}", err).bright_yellow().on_black()
        );
        std::process::exit(-1)
    }
}
