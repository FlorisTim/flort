use crate::lexer::Keyword::*;
use crate::lexer::ValueType::*;
use crate::lexer::{Keyword, ValueType};
use crate::parser::Operation;
use crate::parser::Operation::*;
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
    pub types: HashMap<&'a str, ValueType<'a>>,
    pub precedence: HashMap<Operation, u8>,
    pub binary_ops: HashMap<&'a str, Operation>,
    pub left_unary_ops: HashMap<&'a str, Operation>,
    pub right_unary_ops: HashMap<&'a str, Operation>,
    pub true_value: &'a str,
    pub false_value: &'a str,
    pub null_value: &'a str,
    pub import_splitter: &'a str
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
                ("import", Import),
                ("package", Package),
            ]),
            complex_symbols: &[
                "+=", "-=", "/=", "^=", ">>=", "<<=", "~=", "..", "==", "!=", ">=", "<=", "=>",
            ],
            true_value: "true",
            false_value: "false",
            null_value: "null",
            import_splitter: "::",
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
            precedence: HashMap::from([
                (FunctionCall, 30),
                (Index, 30),
                (Lambda, 30),
                (FieldAccess, 29),
                (PostDecrement, 28),
                (PostIncrement, 28),
                (PreDecrement, 28),
                (PreIncrement, 28),
                (Negative, 28),
                (Positive, 28),
                (Reference, 28),
                (Dereference, 28),
                (BitwiseNot, 28),
                (LogicNot, 28),
                (Multiplication, 26),
                (Division, 26),
                (Modulo, 26),
                (Addition, 24),
                (Subtraction, 24),
                (BitShiftRight, 22),
                (BitShiftLeft, 22),
                (BitwiseAnd, 20),
                (BitwiseXor, 18),
                (BitwiseOr, 16),
                (Range, 15),
                (MoreThan, 14),
                (LessThan, 14),
                (MoreThanEquals, 14),
                (LessThanEquals, 14),
                (Equals, 14),
                (NotEquals, 14),
                (LogicAnd, 12),
                (LogicXor, 10),
                (LogicOr, 8),
                (Assignment, 6),


            ]),
            binary_ops: HashMap::from([
                ("..", Range),
                ("->", Lambda),
                (".", FieldAccess),
                ("-", Subtraction),
                ("+", Addition),
                ("*", Multiplication),
                ("/", Division),
                (">", MoreThan),
                ("<", LessThan),
                ("<=", LessThanEquals),
                (">=", MoreThanEquals),
                ("!=", NotEquals),
                ("==", Equals),
                (">>", BitShiftRight),
                ("<<", BitShiftLeft),
                ("&&", LogicAnd),
                ("||", LogicOr),
                ("^^", LogicXor),
                ("|", BitwiseOr),
                ("&", BitwiseAnd),
                ("^", BitwiseXor),
                ("=", Assignment),
                ("+=", AssignAddition),
                ("%=", AssignModulo),
                ("-=", AssignSubtraction),
                ("*=", AssignMultiplication),
                ("/=", AssignDivision),
                ("^=", AssignBitwiseXor),
                ("&=", AssignBitwiseAnd),
                ("|=", AssignBitwiseOr),
                ("&&=", AssignLogicAnd),
                ("||=", AssignLogicOr),
                ("^^=", AssignLogicXor),
            ]),
            left_unary_ops: HashMap::from([
                ("--", PreDecrement),
                ("++", PreIncrement),
                ("-", Negative),
                ("+", Positive),
                ("*", Dereference),
                ("&", Reference),
                ("~", BitwiseNot),
                ("!", LogicNot),
            ]),
            right_unary_ops: HashMap::from([
                ("--", PostDecrement),
                ("++", PostIncrement),
            ]),
        }
    }

    pub fn keyword_of(&self, kwd: Keyword) -> &str{
        self.keywords.iter().find(|(a, b)| if let Public = b { true} else {false}).unwrap_or((&"no keyword?", &Public)).0
    }

    pub fn precedence_of(&self, op: &Operation) -> u8 {
        if let Some(i) = self.precedence.get(op) {
            return *i;
        } else if op.is_assignment() {
            if let Some(i) = self.precedence.get(&Assignment){
                return *i;
            }
        }
        0
    }
}
pub static mut WARN_COUNT: u32 = 0;
pub struct Global;
impl Global {
    pub fn warn(warn: Arguments) {
        unsafe {
            WARN_COUNT += 1;
        }
        println!(
            "{}{}",
            "warning: ".bright_purple(),
            format!("{}", warn).purple()
        );

    }
    pub fn error(err: Arguments) -> ! {
        println!();
        println!("{}", "-------------------------------------");
        println!();
        println!(
            "{}{}",
            "error: ".red(),
            format!("{}", err).bright_yellow()
        );
        println!();
        println!("{}", "-------------------------------------");
        std::process::exit(-1)
    }
}
