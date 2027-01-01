use std::string::String;
use crate::compiler_config::{Config, Global};
use crate::lexer::LexerType::*;
use crate::lexer::ValueType::*;
use crate::parser::{BigIdentifier, Node};
use num_traits::Num;
use smallvec::SmallVec;
use std::fmt::{Debug, Formatter, Write};
use colored::Colorize;
use toml::Value;



#[derive( Clone, Default, PartialEq)]
pub enum ValueType<'a> {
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
    Bool,
    String,
    Char,
    #[default]
    Void,
    Pointer(BigIdentifier<'a>),
    PointerWithGenerics(BigIdentifier<'a>, Vec<ValueType<'a>>),
    Array(Box<ValueType<'a>>),
}


pub trait ListValueTypeVec{
    fn list_string(&self) -> std::string::String;
}

impl ListValueTypeVec for Vec<ValueType<'_>>{
    fn list_string(&self) -> std::string::String {
        let mut out : String = String::new();
        let mut index: usize = 0;
        for value in self{
            out.push_str(&*format!("{:?}", value));
            index += 1;
            if index < self.len(){
                out.push_str(", ");
            }
        }
        out
    }
}
impl Debug for ValueType<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let r = match self{
            Pointer(a) => {format!("{:?}", a)}
            PointerWithGenerics(a, b) => {
                format!("{:?}<{}>", a, b.list_string())
            }
            Array(a) => {format!("{:?}[]", a)}
            _ => format!("{}", match self{
                U8 => {"u8"}
                U16 => {"u16"}
                U32 => {"u32"}
                U64 => {"u64"}
                U128 => {"u128"}
                I8 => {"i8"}
                I16 => {"i16"}
                I32 => {"i32"}
                I64 => {"i64"}
                I128 => {"i128"}
                F32 => {"f32"}
                F64 => {"f64"}
                ValueType::Bool => {"bool"}
                ValueType::String => {"string"}
                ValueType::Char => {"char"}
                Void => {"void"}
                _ => unreachable!()
            })
        };
        f.write_fmt(format_args!("{}",r.bold().bright_white().italic()))
    }
}

#[derive(Debug, Copy, Clone)]
pub enum Keyword {
    If,
    Package,
    Else,
    While,
    For,
    Class,
    New,
    Return,
    Public,
    Private,
    EnterScope,
    ExitScope,
    Abstract,
    Final,
    Static,
    Import,
}

impl<'a> ValueType<'a> {
    pub fn get_dominant(&self, compare: &ValueType<'a>) -> ValueType<'a> {
        if self.bits() > compare.bits() {self.clone()} else {compare.clone()}
    }
    pub fn bits(&self) -> u8{
        match self{
            U8 => {8}
            U16 => {16}
            U32 => {32}
            U64 => {64}
            U128 => {128}
            I8 => {8}
            I16 => {16}
            I32 => {32}
            I64 => {64}
            I128 => {128}
            F32 => {32}
            F64 => {64}
            ValueType::Bool => {1}
            _ => 0
        }
    }

    fn is_float(&self) -> bool {
        match self {
            F32 => true,
            F64 => true,
            _ => false,
        }
    }
}

pub const DN: Node = Node::Default;

#[derive(Debug,  Clone)]
pub enum LexerType<'a> {
    Keyword(Keyword),             // like if and class and else and let
    Integer(i128, ValueType<'a>), // like 5 or 0x3
    Float(f64, ValueType<'a>),    // like 5.0
    String(&'a str, usize),       // raw strings, and their type
    Char(&'a str),                // chars
    Identifier(&'a str), //identifiers like custom types, method and variable names or anything unknown
    Null,
    Bool(bool),
    SyntaxSymbol(&'a str), //like + or - or *, only a str because the examples listed can all be unary too.. so not determining the meaning here.
    Primitive(ValueType<'a>),
    GenericTemplate(&'a [&'a str]),
    BIdentifier(BigIdentifier<'a>),
    NoToken
}

impl<'a> LexerType<'a> {
    pub fn to_node(&self) -> Option<Node<'a>> {
        match self {
            Integer(a, b) => Some(Node::Integer(*a, b.clone())),
            Float(a, b) => Some(Node::Float(*a, b.clone())),
            LexerType::String(a, b) => Some(Node::String(*a, *b)),
            LexerType::Char(a) => Some(Node::Char(*a)),
            BIdentifier(a) => Some(Node::Identifier(a.clone())),
            LexerType::Bool(a) => Some(Node::Bool(*a)),
            Primitive(a) => Some(Node::Type(a.clone())),
            Null => Some(Node::Null),

            Keyword(a) => match a {
                Keyword::If => Some(Node::If(DN.boxed(), DN.boxed())),
                Keyword::Else => Some(Node::Else(DN.boxed())),
                Keyword::While => Some(Node::While(DN.boxed(), DN.boxed())),
                Keyword::For => Some(Node::For(DN.boxed(), DN.boxed())),
                Keyword::Return => Some(Node::Return(DN.boxed())),
                _ => None,
            },
            _ => None,
        }
    }
}

#[derive(Debug)]
enum ReadMode {
    Number,        // this to not split 5.5 into 3 tokens
    String(usize), // string mode and the type of string
    Normal,        // for the normal chars
    Syntax,        // for the syntax chars
}

#[derive( Clone)]
pub struct Lexicon<'a> {
    pub value: LexerType<'a>,
    pub text: &'a str,
    pub index_start: usize,
    pub index_end: usize,
}

impl Debug for Lexicon<'_>{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&*format!("\"{}\" characters {} - {}, type: {:?}",self.text, self.index_start, self.index_end, self.value))
    }
}

impl<'a> Lexicon<'a>{
    pub fn none(mut self) -> Lexicon<'a>{
        self.value = NoToken;
        self
    }

}

pub struct Lexer<'a> {
    config: &'a Config<'a>,
    source: &'a str,
    view_start: usize,
    view_end: usize,
    view: &'a str,
    next_view: &'a str,
    lex_mode: ReadMode,
    line: usize,
    char: char,
    pub lexicons: Vec<Lexicon<'a>>,
    pub last_char: char,
}

impl<'a> Lexer<'a> {
    fn number_type_of(&self, test: &str, base: u32) -> (usize, &ValueType<'a>) {
        for value in self.config.number_types.iter() {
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
    fn number_base_of(&self, test: &str) -> (usize, u32) {
        for value in self.config.number_bases.iter() {
            if test.starts_with(value.0) {
                if test.len() == value.0.len() {
                    break;
                }
                return (value.0.len(), value.1);
            }
        }
        (0, 10)
    }
    fn parse_number(&self, test: &str) -> Option<LexerType<'a>> {
        if test.starts_with('-') || test.starts_with('+') {
            return None;
        }
        let base = self.number_base_of(test);
        let mut test = &test[base.0..];

        let typ = self.number_type_of(test, base.1);
        test = &test[..typ.0];

        let mut out: Option<LexerType> = None;
        let int = i128::from_str_radix(test, base.1);
        if let Ok(int) = int {
            out = Some(Integer(int, typ.1.clone()));
        } else if let Err(e) = int {
            let float = f64::from_str_radix(test, base.1);
            if let Ok(float) = float {
                out = Some(Float(float, typ.1.clone()));
            }
        }
        out
    }
    fn determine_type(&self, test: &'a str) -> LexerType<'a> {
        if let Some(number) = self.parse_number(test) {
            number
        } else if let Some(test) = self.config.keywords.get(test) {
            Keyword(*test)
        } else if self.config.complex_symbols.contains(&test) || self.last_char_is_syntax() {
            SyntaxSymbol(test)
        } else if test == self.config.true_value {
            LexerType::Bool(true)
        } else if test == self.config.false_value {
            LexerType::Bool(false)
        } else if test == self.config.null_value {
            Null
        } else if let Some(test) = self.config.types.get(test) {
            Primitive(test.clone())
        } else {
            Identifier(test)
        }
    }

    fn emit(&mut self) {
        let text = self.view;

        let value = self.determine_type(text);
        let lexicon = Lexicon {
            text,
            value,
            index_start: self.view_start,
            index_end: self.view_end,
        };
        self.view_start = self.view_end - 1;
        if self.view.is_empty() {
            return;
        }
        self.lexicons.push(lexicon);
    }

    fn parse_string_starter(&self, test: &str) -> Option<usize> {
        for s in 0..self.config.string_symbols.len() {
            if self.config.string_symbols[s].0 == test {
                return Some(s);
            }
        }
        None
    }

    pub fn new(source: &'a str, config: &'a Config) -> Lexer<'a> {
        Lexer {
            source,
            view_start: 0,
            view_end: 0,
            lex_mode: ReadMode::Normal,
            line: 0,
            view: "",
            next_view: "",
            char: '\0',
            last_char: '\0',
            lexicons: Vec::new(),
            config,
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
                // ReadMode::String(typ) => self.string_mode(typ),
                ReadMode::Normal => self.normal_mode(),
                ReadMode::Syntax => self.syntax_mode(),
                _ => (),
            }

            self.view = &self.source[self.view_start..self.view_end].trim();
            self.next_view = if self.view_end + 1 > self.source.len() {
                self.view
            } else {
                &self.source[self.view_start..self.view_end + 1].trim()
            };
        }
        self.emit();

        self.lexicons
    }

    fn number_check(&self) -> bool {
        if let Some(_) = self.parse_number(&self.view) {
            true
        } else {
            false
        }
    }

    fn last_char_is_syntax(&self) -> bool {
        self.config.syntax_chars.contains(self.last_char)
    }

    fn char_is_syntax(&self) -> bool {
        self.config.syntax_chars.contains(self.char)
    }

    fn char_is_normal(&self) -> bool {
        self.config.normal_chars.contains(self.char)
    }

    fn syntax_mode(&mut self) {
        // if self.char_is_normal() || (!self.config.complex_symbols.contains(&self.next_view)) {
        //     if self.number_check() {
        //         self.lex_mode = ReadMode::Number;
        //         return;
        //     }
        //     self.emit();
        //     self.lex_mode = ReadMode::Normal;
        // }
    }

    fn normal_mode(&mut self) {
        if self.number_check() {
            self.lex_mode = ReadMode::Number;
            return;
        }
        if self.char_is_syntax() {
            self.emit();
            self.lex_mode = ReadMode::Syntax;
        }
    }
}
