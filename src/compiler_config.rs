use crate::lexer::Constant::*;
use crate::lexer::Keyword::*;
use crate::lexer::ValueType::*;
use crate::lexer::{Constant, Keyword, ValueType};
use crate::parser::Operation;
use crate::parser::Operation::*;
use colored::Colorize;
use std::collections::HashMap;
use std::fmt::Arguments;
use macroquad::miniquad::Equation::Subtract;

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
    pub precedence: HashMap<Operation, u8>,
    pub binary_ops: HashMap<&'a str, Operation>,
    pub left_unary_ops: HashMap<&'a str, Operation>,
    pub right_unary_ops: HashMap<&'a str, Operation>,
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
            precedence: HashMap::from([
                (FunctionCall, 1),
                (FieldAccess, 15),
                (PostDecrement, 14),
                (PostIncrement, 14),
                (PreDecrement, 14),
                (PreIncrement, 14),
                (Negative, 14),
                (Positive, 14),
                (Reference, 14),
                (Dereference, 14),
                (BitwiseNot, 14),
                (LogicNot, 14),
                (Multiplication, 13),
                (Division, 13),
                (Modulo, 13),
                (Addition, 12),
                (Subtraction, 12),
                (BitShiftRight, 11),
                (BitShiftLeft, 11),
                (BitwiseAnd, 10),
                (BitwiseXor, 9),
                (BitwiseOr, 8),
                (MoreThan, 7),
                (LessThan, 7),
                (MoreThanEquals, 7),
                (LessThanEquals, 7),
                (Equals, 7),
                (NotEquals, 7),
                (LogicAnd, 6),
                (LogicXor, 5),
                (LogicOr, 4),
                (Assignment, 3),
            ]),
            binary_ops: HashMap::from([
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
