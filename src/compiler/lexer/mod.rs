use crate::lexer::LexerType::*;
use crate::lexer::NumberType::*;
use num_traits::Num;
use std::fmt::Debug;

//FOR CONFIG
const NORMAL: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_1234567890";
const SYNTAX: &str = "!@#$%^&*<({[]})>-=+:;\\,./?\"'";

const STRING: &[(&str, &str)] = &[("\"", "\"")];
const NUMBER_TYPES: &[(&str, NumberType)] = &[("f", F32), ("F", F32), ("d", F64), ("D", F64)];
const NUMBER_BASES: &[(&str, u32)] = &[("0x", 16), ("0", 8), ("0b", 2), ("0o", 8)];
const KEYWORDS: &[(&str)] = &["if", "else", "while", "class", "let"];

//------

trait CharType {
    fn is_syntax(&self) -> bool;
    fn is_normal(&self) -> bool;
}

impl CharType for char {
    fn is_syntax(&self) -> bool {
        SYNTAX.contains(*self)
    }
    fn is_normal(&self) -> bool {
        NORMAL.contains(*self)
    }
}

#[derive(Debug, Copy, Clone)]
pub enum NumberType {
    U8,
    U16,
    U32,
    U64,
    U128,
    I8,
    I16,
    I32,
    I64,
    I128,
    F32,
    F64,
}

impl NumberType {
    fn is_float(&self) -> bool {
        match self {
            F32 => true,
            F64 => true,
            _ => false,
        }
    }
}
#[derive(Debug)]
pub enum LexerType<'a> {
    Keyword(&'a str),              // like if and class and else and let
    Integer(i128, NumberType), // like 5 or 0x3
    Float(f64, NumberType),    // like 5.0
    String(&'a str, usize),        // raw strings, and their type
    Char(&'a str),                 // chars
    Identifier(&'a str), //identifiers like custom types, method and variable names or anything unknown
    Constant(&'a str),   //constants like true, false and null
    SyntaxChar(&'a str),
    Dummy(&'a str), // for testing
}

enum ReadMode {
    Number,        // this to not split 5.5 into 3 tokens
    String(usize), // string mode and the type of string
    Normal,        // for the normal chars
    Syntax,        // for the syntax chars
}

#[derive(Debug)]
pub struct Lexicon<'a> {
    value: LexerType<'a>,
    index_start: usize,
    index_end: usize,
}
pub struct Lexer<'a> {
    source: &'a str,
    view_start: usize,
    view_end: usize,
    view: &'a str,
    last_view: &'a str,
    lex_mode: ReadMode,
    line: usize,
    char: char,
    last_char: char,
    pub lexicons: Vec<Lexicon<'a>>,
}

impl Lexer<'_> {
    fn number_type_of(test: &str, base: u32) -> (usize, &NumberType) {
        for value in NUMBER_TYPES.iter() {
            if value.0.chars().last().unwrap_or('\0').is_digit(base) {
                continue;
            }
            if test.ends_with(value.0) {
                if test.len() == value.0.len() {
                    break;
                }
                return (test.len() - value.0.len(), &value.1);
            }
        }
        (test.len(), &I32)
    }
    fn number_base_of(test: &str) -> (usize, u32) {
        for value in NUMBER_BASES.iter() {
            if test.starts_with(value.0) {
                if test.len() == value.0.len() {
                    break;
                }
                return (value.0.len(), value.1);
            }
        }
        (0, 10)
    }
    fn parse_number<'a>(test: &str) -> Option<LexerType> {
        let negative = test.starts_with('-');
        let test = if negative { &test[1..] } else { test };
        let base = Lexer::number_base_of(test);
        let mut test = &test[base.0..];

        let typ = Self::number_type_of(test, base.1);
        test = &test[..typ.0];

        let mut out: Option<LexerType> = None;
        if test.contains('.') || typ.1.is_float() {
            let float = f64::from_str_radix(test, base.1);
            if let Ok(float) = float {
                out = Some(Float(float * if negative { -1. } else { 1. }, typ.1.clone()));
            }
        } else {
            let int = i128::from_str_radix(test, base.1);
            if let Ok(int) = int {
                out = Some(Integer(int * if negative { -1 } else { 1 }, typ.1.clone()));
            }
        }
        out
    }
    fn determine_type(test: &str) -> LexerType {
        if let Some(number) = Self::parse_number(test) {
            number
        } else if KEYWORDS.contains(&test) {
            Keyword(test)
        } else {
            Identifier(test)
        }
    }

    fn parse_string_starter(test: &str) -> Option<usize> {
        for s in 0..STRING.len() {
            if STRING[s].0 == test {
                return Some(s);
            }
        }
        None
    }
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Lexer<'a> {
        Lexer {
            source,
            view_start: 0,
            view_end: 0,
            lex_mode: ReadMode::Normal,
            line: 0,
            view: "",
            last_view: "",
            char: '\0',
            last_char: '\0',
            lexicons: Vec::new(),
        }
    }
    pub fn lex(mut self) -> Vec<Lexicon<'a>> {
        self.view_start = 0;
        self.view_end = 0;
        for c in self.source.chars() {
            self.last_char = self.char;
            self.char = c;
            self.view_end += 1;

            if c == ' ' {
                self.emit();
                self.lex_mode = ReadMode::Normal;
            }

            match self.lex_mode {
                // ReadMode::Number => self.number_mode(),
                // ReadMode::String(typ) => self.string_mode(typ),
                ReadMode::Normal => self.normal_mode(),
                ReadMode::Syntax => self.syntax_mode(),
                _ => (),
            }

            self.view = &self.source[self.view_start..self.view_end];
        }

        self.lexicons
    }

    fn syntax_mode(&mut self) {
        if self.char.is_normal() {
            self.emit();
            self.lex_mode = ReadMode::Normal;
        }
    }
    fn normal_mode(&mut self) {
        if self.char.is_syntax() {
            self.emit();
            self.lex_mode = ReadMode::Syntax;
        }
    }

    fn emit(&mut self) {
        let res = self.view.trim();
        let lexicon = Lexicon{
            value: Dummy(self.view),
            index_start: self.view_start,
            index_end: self.view_end
        };
        self.view_start = self.view_end - 1;
        if res.is_empty() {
            return;
        }
        println!("{res}");

    }
}
