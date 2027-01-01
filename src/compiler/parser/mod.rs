use crate::compiler_config::{Config, Global};

use crate::lexer::Keyword::*;
use crate::lexer::LexerType::*;
use crate::lexer::ValueType::{Array, Pointer, PointerWithGenerics};
use crate::lexer::{DN, LexerType};
use crate::lexer::{Lexicon, ValueType};
use crate::parser::Node::BinaryOp;
use crate::parser::Operation::{FunctionCall, Index};
use smallvec::{SmallVec, smallvec};
use std::collections::HashMap;
use std::default::Default;
use std::fmt::{Arguments, Debug, Display, Formatter};
use colored::Colorize;

pub struct Parser<'a> {
    config: &'a Config<'a>,
    source: Vec<Lexicon<'a>>,
    index: usize,
    depth: usize,
}

pub trait DrawTree {
    fn draw_tree(&self);
    fn draw_tree_depth(&self, depth: usize);
}

impl DrawTree for Vec<ClassDescription<'_>> {
    fn draw_tree(&self) {
        for class in self.iter() {
            if class.generics.is_empty() {
                print!("|-> {}", class.name.display());
            } else {
                print!("|-> {} <", class.name.display());
                let mut count = 1;
                for arg in &class.generics {
                    if count == class.generics.len() {
                        print!("{}", arg);
                    } else {
                        print!("{}, ", arg);
                    }
                    count += 1;
                }
                print!(">");
            }
            if class.abstrct {
                print!(" (abstract)")
            }
            if class.finl {
                print!(" (final)")
            }
            if class.public {
                print!(" (public)")
            }
            if !class.public {
                print!(" (private)")
            }
            println!();
            class.fields.draw_tree();
            class.methods.draw_tree();
            println!("|   ");
        }
    }

    fn draw_tree_depth(&self, depth: usize) {
        self.draw_tree()
    }
}
impl DrawTree for Vec<MethodDescription<'_>> {
    fn draw_tree(&self) {
        for method in self.iter() {
            print!("|   |-> {}(", method.name.display());
            let mut count = 1;
            for arg in &method.arguments {
                if count == method.arguments.len() {
                    print!("{}: {:?}", arg.1.display(), arg.0);
                } else {
                    print!("{}: {:?}, ", arg.1.display(), arg.0);
                }
                count += 1;
            }
            if method.generics.is_empty() {
                println!("): {:?}", method.output);
            } else {
                print!(")<");
                count = 1;
                for arg in &method.generics {
                    if count == method.generics.len() {
                        print!("{}", arg);
                    } else {
                        print!("{}, ", arg);
                    }
                    count += 1;
                }
                println!(">: {:?}", method.output);
            }
            if let Node::Block(block) = &method.body {
                for node in &block.nodes {
                    node.draw_tree_depth(3)
                }
            }

            println!("|   |");
        }
    }

    fn draw_tree_depth(&self, depth: usize) {
        self.draw_tree()
    }
}
trait Disp {
    fn display(&self) -> std::string::String;
}
impl Disp for Vec<&str> {
    fn display(&self) -> std::string::String {
        self.join("::")
    }
}
impl DrawTree for Vec<FieldDescription<'_>> {
    fn draw_tree(&self) {
        for field in self.iter() {
            println!("|   |-> {}: {:?}", field.name.display(), field.typ);
            field.value.draw_tree_depth(3);
            println!("|   |");
        }
    }

    fn draw_tree_depth(&self, depth: usize) {
        self.draw_tree()
    }
}

impl DrawTree for Node<'_> {
    fn draw_tree(&self) {}

    fn draw_tree_depth(&self, depth: usize) {
        match self {
            Node::BinaryOp(op, a, b) => {
                print!("{}", "|   ".repeat(depth - 1));
                println!("|-> {op:?}");
                a.draw_tree_depth(depth + 1);
                if let Operation::FunctionCall = op {
                    print!("{}", "|   ".repeat(depth));
                    println!("Arguments")
                }
                b.draw_tree_depth(depth + 1);
                print!("{}", "|   ".repeat(depth));
                println!();
            }
            Node::LeftUnaryOp(op, a) | Node::RightUnaryOp(op, a) => {
                print!("{}", "|   ".repeat(depth - 1));
                println!("|-> {op:?}");
                a.draw_tree_depth(depth + 1);
                print!("{}", "|   ".repeat(depth));
                println!();
            }
            Node::Arguments(args) => {
                for arg in args.iter() {
                    arg.draw_tree_depth(depth);
                }
            }
            Node::ArgumentSeparator => {
                print!("{}", "|   ".repeat(depth));
                println!();
            }
            Node::Elif(a, b) => {
                print!("{}", "|   ".repeat(depth - 1));
                println!("|-> Else If");
                a.draw_tree_depth(depth + 1);
                print!("{}", "|   ".repeat(depth - 1));
                println!("|-> Then");
                b.draw_tree_depth(depth + 1);
            }
            Node::If(a, b) => {
                print!("{}", "|   ".repeat(depth - 1));
                println!("|-> If");
                a.draw_tree_depth(depth + 1);
                print!("{}", "|   ".repeat(depth - 1));
                println!("|-> Then");
                b.draw_tree_depth(depth + 1);
            }
            Node::Else(a) => {
                print!("{}", "|   ".repeat(depth - 1));
                println!("|-> Else");
                a.draw_tree_depth(depth + 1);
            }
            Node::Block(block) => {
                print!("{}", "|   ".repeat(depth - 1));
                println!("{}", "{");
                for ex in &block.nodes {
                    ex.draw_tree_depth(depth);
                }
                print!("{}", "|   ".repeat(depth - 1));
                println!("{}", "}");
            }
            a => {
                print!("{}", "|   ".repeat(depth - 1));
                println!("|-> {a:?}");
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Block<'a> {
    pub nodes: Vec<Node<'a>>,
}

impl<'a> Block<'a> {
    fn new_node(body: Vec<Node>) -> Node {
        Node::Block(Self::new(body))
    }
    fn new(body: Vec<Node>) -> Block {
        Block { nodes: body }
    }
}

#[derive(Debug, Eq, PartialEq, Hash, Copy, Clone)]
pub enum Operation {
    Addition,
    Subtraction,
    Multiplication,
    Division,
    Modulo,
    Negative,
    Positive,
    Reference,
    Dereference,
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    BitwiseNot,
    BitShiftLeft,
    BitShiftRight,
    MoreThan,
    LessThan,
    Equals,
    NotEquals,
    MoreThanEquals,
    LessThanEquals,
    Assignment,
    AssignAddition,
    AssignSubtraction,
    AssignMultiplication,
    AssignDivision,
    AssignModulo,
    AssignBitwiseAnd,
    AssignBitwiseOr,
    AssignBitwiseXor,
    AssignBitShiftLeft,
    AssignBitShiftRight,
    LogicNot,
    LogicAnd,
    LogicOr,
    LogicXor,
    AssignLogicNot,
    AssignLogicAnd,
    AssignLogicOr,
    AssignLogicXor,
    PostIncrement,
    PostDecrement,
    PreIncrement,
    PreDecrement,
    FieldAccess,
    FunctionCall,
    Range,
    Lambda,
    Index,
}

impl Operation {
    pub fn is_assignment(&self) -> bool {
        match self {
            Operation::Assignment
            | Operation::AssignAddition
            | Operation::AssignSubtraction
            | Operation::AssignMultiplication
            | Operation::AssignDivision
            | Operation::AssignModulo
            | Operation::AssignBitwiseAnd
            | Operation::AssignBitwiseOr
            | Operation::AssignBitwiseXor
            | Operation::AssignBitShiftLeft
            | Operation::AssignBitShiftRight
            | Operation::AssignLogicNot
            | Operation::AssignLogicAnd
            | Operation::AssignLogicOr
            | Operation::AssignLogicXor => true,
            _ => false,
        }
    }
}

#[derive(Clone)]
pub enum Node<'a> {
    Block(Block<'a>),
    TempOp(&'a str),
    BinaryOp(Operation, Box<Node<'a>>, Box<Node<'a>>),
    LeftUnaryOp(Operation, Box<Node<'a>>),
    RightUnaryOp(Operation, Box<Node<'a>>),
    Integer(i128, ValueType<'a>),  // like 5 or 0x3
    Float(f64, ValueType<'a>),     // like 5.0
    String(&'a str, usize),        // raw strings, and their type
    Char(&'a str),                 // chars
    Identifier(BigIdentifier<'a>), //identifiers like custom types, method and variable names or anything unknown
    Bool(bool),
    Null,
    Default,
    Terminator,
    Type(ValueType<'a>),
    While(Box<Node<'a>>, Box<Node<'a>>),
    For(Box<Node<'a>>, Box<Node<'a>>),
    If(Box<Node<'a>>, Box<Node<'a>>),
    Else(Box<Node<'a>>),
    Elif(Box<Node<'a>>, Box<Node<'a>>),
    ArgumentSeparator,
    Return(Box<Node<'a>>),
    Arguments(Vec<Node<'a>>),
    Cast(Box<Node<'a>>, ValueType<'a>),
}

impl ValueType<'_>{
    pub fn coercible(&self, typ: &ValueType) -> bool{
        let a = self.metatype() + typ.metatype();
        self.metatype() == typ.metatype() ||
            a > 0 && a < 3
    }


    pub fn metatype(&self) -> u8{
        match self{
            ValueType::U8 => {0}
            ValueType::U16 => {0}
            ValueType::U32 => {0}
            ValueType::U64 => {0}
            ValueType::U128 => {0}
            ValueType::I8 => {0}
            ValueType::I16 => {0}
            ValueType::I32 => {0}
            ValueType::I64 => {0}
            ValueType::I128 => {0}
            ValueType::F32 => {1}
            ValueType::F64 => {1}
            ValueType::Bool => {2}
            _ => 3,
        }
    }
}

impl<'a> Node<'a> {
    pub fn try_coerce_to(&mut self, typ: &ValueType<'a>) -> bool {
        println!("coerce {:?} to {:?}",self, typ);
        let metatype: u8 = typ.metatype();
        match self{
            Node::Float(a,b) => {
                *self = if metatype == 0 {
                    Node::Integer(*a as i128, typ.clone())
                } else if metatype == 1 {
                    Node::Float(*a as f64, typ.clone())
                } else {return false;}
            }
            Node::Integer(a,b) => {
                *self = if metatype == 0 {
                    Node::Integer(*a as i128, typ.clone())
                } else if metatype == 1 {
                    Node::Float(*a as f64, typ.clone())
                } else if metatype == 2 {
                    Node::Bool(*a > 0)
                }
                else {return false;}
            }
            Node::Bool(a) => {
                *self = if metatype == 0 {
                    Node::Integer(*a as i128, typ.clone())
                } else if metatype == 2{
                    Node::Bool(*a)
                }
                else {return false;}
            }
            _ => return false,
        }
        true
    }
}

impl Debug for Node<'_>{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Node::Block(a) => {write!(f, "block {:?}", a.nodes)}
            Node::TempOp(_) => {write!(f, "?")}
            BinaryOp(a, b, c) => {write!(f, "( {:?} on {:?} and {:?} )", a, b, c) }
            Node::LeftUnaryOp(a,b) => {write!(f, "{:?} applied to {:?}", a, b) }
            Node::RightUnaryOp(a, b) => {write!(f, "{:?} applied to {:?}", a, b) }
            Node::Integer(v, t) =>  {write!(f, "{:?} ({:?})", v, t) }
            Node::Float(v, t) => {write!(f, "{:?} ({:?})", v, t) }
            Node::String(a, b) => {write!(f, "string '{:?}' of type {}", a, b) }
            Node::Char(a) => {write!(f, "char '{:?}'", a) }
            Node::Identifier(ident) =>  {write!(f, "{:?}", ident) }
            Node::Bool(a) => {write!(f, "{}", if *a { "true" } else { "false" }) }
            Node::Null => {write!(f, "null")}
            Node::Default =>  {write!(f, "default / empty")}
            Node::Terminator => {write!(f, ";")}
            Node::Type(a) => {write!(f, "{:?}", a)}
            Node::While(a, b) => {write!(f, "while ({:?}) {:?}", a, b)}
            Node::For(a,b) => {write!(f, "for ({:?}) {:?}", a, b)}
            Node::If(a, b) =>  {write!(f, "if ({:?}) {:?}", a, b)}
            Node::Else(a) => {write!(f, "else {:?}", a)}
            Node::Elif(a, b) => {write!(f, "else if ({:?}) {:?}", a, b)}
            Node::ArgumentSeparator => {write!(f, ",")}
            Node::Return(v) => {write!(f, "return {:?}",v)}
            Node::Arguments(arg) => {write!(f, "arguments ({:?})",arg)}
            Node::Cast(a,b) => {write!(f, "{a:?} as {b:?}",)}
        }
    }
}

impl<'a> Node<'a> {
    pub fn is_keyword(&self) -> bool {
        match self {
            Node::If(..) | Node::While(..) | Node::For(..) | Node::Else(..) => true,
            Node::Elif(..) => true,
            Node::Terminator => true,
            Node::Return(..) => true,
            Node::ArgumentSeparator => true,
            _ => false,
        }
    }
    pub fn binary_op(op: Operation) -> Node<'a> {
        BinaryOp(op, Node::Default.boxed(), Node::Default.boxed())
    }
    pub fn give_left(&mut self, node: Node<'a>) {
        if self.left_available() {
            match self {
                Node::RightUnaryOp(_, a)
                | Node::If(a, _)
                | Node::Elif(a, _)
                | Node::While(a, _)
                | Node::For(a, _)
                | Node::Else(a)
                | Node::Return(a)
                | Node::BinaryOp(_, a, _) => *a = node.boxed(),
                _ => (),
            }
        }
    }
    pub fn give_right(&mut self, node: Node<'a>) {
        if self.right_available() {
            match self {
                Node::LeftUnaryOp(_, a)
                | Node::If(_, a)
                | Node::Elif(_, a)
                | Node::While(_, a)
                | Node::For(_, a)
                | Node::BinaryOp(_, _, a) => *a = node.boxed(),
                _ => (),
            }
        }
    }
    pub fn operation(&self) -> Option<Operation> {
        match self {
            Node::BinaryOp(op, ..) | Node::LeftUnaryOp(op, ..) | Node::RightUnaryOp(op, ..) => {
                Some(*op)
            }
            _ => None,
        }
    }
    pub fn is_full(&self) -> bool {
        !(self.left_available() || self.right_available())
    }
    pub fn right_available(&self) -> bool {
        match self {
            BinaryOp(_, _, a)
            | Node::If(_, a)
            | Node::Elif(_, a)
            | Node::While(_, a)
            | Node::For(_, a)
            | Node::LeftUnaryOp(_, a) => matches!(**a, Node::Default),
            _ => false,
        }
    }
    pub fn left_available(&self) -> bool {
        match self {
            BinaryOp(_, a, _)
            | Node::If(a, _)
            | Node::Elif(a, _)
            | Node::While(a, _)
            | Node::For(a, _)
            | Node::Else(a)
            | Node::Return(a)
            | Node::RightUnaryOp(_, a) => matches!(**a, Node::Default),
            _ => false,
        }
    }
    pub fn boxed(self) -> Box<Self> {
        Box::new(self)
    }
    pub fn is_temp(&self) -> bool {
        match self {
            Node::TempOp(..) => true,
            a => a.is_keyword(),
        }
    }

    pub fn determine_temp(
        &self,
        nodes: &Vec<Node<'a>>,
        index: usize,
        left: Option<&Node<'a>>,
        binary: &HashMap<&str, Operation>,
        left_unary: &HashMap<&str, Operation>,
        right_unary: &HashMap<&str, Operation>,
    ) -> Option<Node<'a>> {
        if let Node::TempOp(string) = self {
            let old_left = if index > 0 {
                nodes.get(index - 1)
            } else {
                None
            };
            let right = nodes.get(index + 1);
            let next_right = nodes.get(index + 2);
            let right_valid = !right.is_some_temp();
            let left_valid = !left.is_some_temp();
            let old_left_valid = !old_left.is_some_temp();
            let next_right_valid = !next_right.is_some_temp() || matches!(next_right, None);
            return if old_left_valid && right_valid {
                binary.binary_op(string)
            } else if right_valid {
                left_unary.left_unary_op(string)
            } else if left_valid {
                if right.is_some_temp() {
                    if let Some(right) = right {
                        if let Node::TempOp(right) = *right {
                            if left_unary.contains_key(right) && next_right_valid {
                                return binary.binary_op(string);
                            }
                        }
                    }
                }
                right_unary.right_unary_op(string)
            } else {
                None
            };
        };
        None
    }
}

trait OperationHashHelper<'a> {
    fn binary_op(&self, key: &str) -> Option<Node<'a>>;
    fn left_unary_op(&self, key: &str) -> Option<Node<'a>>;
    fn right_unary_op(&self, key: &str) -> Option<Node<'a>>;
}

impl<'a> OperationHashHelper<'a> for HashMap<&str, Operation> {
    fn binary_op(&self, key: &str) -> Option<Node<'a>> {
        if let Some(a) = self.get(key) {
            return Some(Node::BinaryOp(
                *a,
                Node::Default.boxed(),
                Node::Default.boxed(),
            ));
        }
        None
    }

    fn left_unary_op(&self, key: &str) -> Option<Node<'a>> {
        if let Some(a) = self.get(key) {
            return Some(Node::LeftUnaryOp(*a, Node::Default.boxed()));
        }
        None
    }

    fn right_unary_op(&self, key: &str) -> Option<Node<'a>> {
        if let Some(a) = self.get(key) {
            return Some(Node::RightUnaryOp(*a, Node::Default.boxed()));
        }
        None
    }
}

trait SomeNode {
    fn is_some_temp(&self) -> bool;
    fn uncertain_precedence(&self, config: &Config) -> u8;
}
impl SomeNode for Option<&Node<'_>> {
    fn is_some_temp(&self) -> bool {
        if let Some(node) = self {
            node.is_temp()
        } else {
            true
        }
    }
    fn uncertain_precedence(&self, config: &Config) -> u8 {
        let Some(node) = self else { return 0 };
        let Some(p) = node.operation() else { return 0 };
        if node.is_full() {
            0
        } else {
            config.precedence_of(&p)
        }
    }
}

impl Default for Node<'_> {
    fn default() -> Self {
        Node::Default
    }
}

#[derive(Default, Debug)]
pub struct ClassDescription<'a> {
    pub name: BigIdentifier<'a>,
    pub fields: Vec<FieldDescription<'a>>,
    pub methods: Vec<MethodDescription<'a>>,
    pub generics: Vec<&'a str>,
    pub abstrct: bool,
    pub public: bool,
    pub finl: bool,
}
impl<'a> ClassDescription<'a> {
    pub fn new() -> ClassDescription<'a> {
        Self::default()
    }
}

#[derive(Debug)]
struct SemiDescription<'a> {
    method: bool,
    name: BigIdentifier<'a>,
    arguments: SmallVec<[(ValueType<'a>, BigIdentifier<'a>); 16]>,
    typ: ValueType<'a>,
    abstrct: bool,
    public: bool,
    finl: bool,
    statc: bool,
    generics: Vec<&'a str>,
    body: Node<'a>,
}

impl<'a> SemiDescription<'a> {
    pub fn new() -> SemiDescription<'a> {
        SemiDescription {
            method: false,
            name: BigIdentifier::new(),
            typ: ValueType::Void,
            abstrct: false,
            public: false,
            finl: false,
            statc: false,
            arguments: SmallVec::new(),
            body: Node::default(),
            generics: Default::default(),
        }
    }
    pub fn field(self) -> FieldDescription<'a> {
        FieldDescription {
            name: self.name,
            typ: self.typ,
            abstrct: self.abstrct,
            public: self.public,
            statc: self.statc,
            finl: self.finl,
            value: self.body,
        }
    }

    pub fn method(mut self) -> MethodDescription<'a> {
        if let Some(a) = self.arguments.last() {
            if let &(ValueType::Void, _) = a {
                self.arguments.pop();
            }
        }
        MethodDescription {
            name: self.name,
            output: self.typ,
            abstrct: self.abstrct,
            public: self.public,
            statc: self.finl || self.statc,
            arguments: self.arguments,
            generics: self.generics,
            body: self.body,
        }
    }
}
#[derive(Default, Debug)]
pub struct FieldDescription<'a> {
    pub name: BigIdentifier<'a>,
    pub typ: ValueType<'a>,
    pub abstrct: bool,
    pub public: bool,
    pub statc: bool,
    pub finl: bool,
    pub value: Node<'a>,
}

impl<'a> FieldDescription<'a> {
    pub fn new() -> FieldDescription<'a> {
        FieldDescription {
            name: BigIdentifier::default(),
            typ: ValueType::Void,
            abstrct: false,
            public: false,
            statc: false,
            finl: false,
            value: Node::default(),
        }
    }
}

impl<'a> MethodDescription<'a> {
    pub fn new() -> MethodDescription<'a> {
        MethodDescription {
            name: BigIdentifier::default(),
            output: ValueType::Void,
            abstrct: false,
            public: false,
            statc: false,
            arguments: Default::default(),
            generics: Default::default(),
            body: Node::default(),
        }
    }
}
#[derive(Default, Debug)]
pub struct MethodDescription<'a> {
    pub name: BigIdentifier<'a>,
    pub arguments: SmallVec<[(ValueType<'a>, BigIdentifier<'a>); 16]>,
    pub output: ValueType<'a>,
    pub abstrct: bool,
    pub public: bool,
    pub statc: bool,
    pub generics: Vec<&'a str>,
    pub body: Node<'a>,
}

#[derive(Debug, Clone, Default)]
pub enum IdentifierType {
    Type,
    Identifier,
    #[default]
    Unknown,
}

#[derive(Clone, Default, PartialEq)]
pub struct BigIdentifier<'a> {
    pub value: Vec<&'a str>,
    pre_inserted: usize,

}

impl Debug for BigIdentifier<'_> {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.value.join("::").bright_white().bold()))
    }
}
impl<'a> BigIdentifier<'a> {
    pub fn equals(&self, other: &BigIdentifier) -> bool {
        self.value.eq(&other.value)
    }
    pub fn ends_with_str(&self, other: &str) -> bool {
        self.value.ends_with(&[other])
    }
    pub fn ends_with(&self, other: &BigIdentifier<'a>) -> bool {
        self.value.ends_with(&other.value)
    }
    pub fn starts_with(&self, other: &BigIdentifier<'a>) -> bool {
        self.value.starts_with(&other.value)
    }
    pub fn without_last(&mut self) -> &BigIdentifier<'a> {
        self.value.pop();
        self
    }
    pub fn from_str(str: &str) -> BigIdentifier {
        BigIdentifier {
            value: vec![str],
            pre_inserted: 0,
        }
    }
    pub fn new() -> BigIdentifier<'a> {
        BigIdentifier {
            value: Vec::new(),
            pre_inserted: 0,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }
    pub fn first(&self) -> Option<&&'a str> {
        self.value.first()
    }
    pub fn last(&self) -> Option<&&'a str> {
        self.value.last()
    }
    pub fn display(&self) -> std::string::String {
        if self.is_empty() {
            "<unnamed>".to_owned()
        } else {
            self.value.display()
        }
    }
    pub fn push(&mut self, s: &'a str) {
        self.value.push(s);
    }

    pub fn pre_insert_without_last(&mut self, ident: &BigIdentifier<'a>) -> &Self {
        let mut offset: usize = 0;
        for str in &ident.value {
            if offset + 1 == ident.value.len() {
                continue;
            }
            self.pre_inserted += 1;
            self.value.insert(offset, str);
            offset += 1;
        }
        self
    }

    pub fn pre_insert(&mut self, ident: &BigIdentifier<'a>) -> &Self {
        let mut offset: usize = 0;
        self.pre_inserted = 0;
        for str in &ident.value {
            self.pre_inserted += 1;
            self.value.insert(offset, str);
            offset += 1;
        }
        self
    }

    pub fn revert_insert(&mut self) -> &Self {
        println!("current {:?}", self.value);
        while self.pre_inserted > 0 {
            println!("removed {:?}", self.value.get(0));
            self.value.remove(0);
            self.pre_inserted -= 1;
        }
        println!("reverted {:?}", self.value);
        self
    }
}

pub trait BigIdentHelpers {
    fn is_unnamed(&self) -> bool;
}

impl<'a> BigIdentHelpers for BigIdentifier<'a> {
    fn is_unnamed(&self) -> bool {
        if self.is_empty() {
            true
        } else if self.first().unwrap().is_empty() {
            true
        } else {
            false
        }
    }
}

pub struct Classes<'a> {
    pub classes: Vec<ClassDescription<'a>>,
    pub imports: Vec<BigIdentifier<'a>>,
    pub package: BigIdentifier<'a>,
}

impl DrawTree for Classes<'_> {
    fn draw_tree(&self) {
        println!("package {}", self.package.display());
        for import in &self.imports {
            println!("| \"{}\": \"{}\"", import.last().unwrap(), import.display());
        }
        println!("|");
        self.classes.draw_tree();
    }

    fn draw_tree_depth(&self, depth: usize) {
        self.draw_tree()
    }
}

impl<'a> Parser<'a> {
    pub fn parse(&mut self) -> Classes<'a> {
        self.resolve_big_identifiers();
        self.resolve_types();
        self.index = 0;
        self.get_classes()
    }

    fn resolve_big_identifiers(&mut self) {
        self.index = 0;
        let mut eliminated: Vec<usize> = Vec::new();
        let mut added: Vec<(usize, Lexicon)> = Vec::new();

        let mut current: BigIdentifier = Default::default();
        let mut expect_ident = true;

        let splitter = self.config.import_splitter;

        while let Some(token) = self.next_token() {
            match &token.value {
                Identifier(a) => {
                    if expect_ident {
                        current.push(*a);
                        expect_ident = false;
                        eliminated.push(self.index - 1);
                    } else if !current.is_empty() {
                        expect_ident = true;
                        let mut clone = token.clone();
                        clone.value = BIdentifier(current);
                        added.push((self.index - 1, clone));
                        current = BigIdentifier::default();
                        self.index -= 1;
                    }
                }
                a => {
                    if let SyntaxSymbol(a) = a {
                        if *a == splitter {
                            expect_ident = true;
                            eliminated.push(self.index - 1);
                            continue;
                        }
                    }
                    if !current.is_empty() {
                        expect_ident = true;
                        let mut clone = token.clone();
                        clone.value = BIdentifier(current);
                        added.push((self.index - 1, clone));
                        current = BigIdentifier::default();
                    }
                }
            }
        }

        for i in eliminated {
            if let Some(a) = self.source.get_mut(i) {
                *a = a.clone().none()
            }
        }
        let mut c = 0;
        for t in added {
            let i = t.0;
            let l = t.1;
            self.source.insert(i + c, l);
            c += 1;
        }
        c = 0;
        for i in 0..self.source.len() {
            if let Some(a) = self.source.get(i - c) {
                if let NoToken = a.value {
                    self.source.remove(i - c);
                    c += 1;
                }
            }
        }
    }

    fn resolve_types(&mut self) {
        let mut out = Vec::new();
        self.index = 0;
        let mut terminated: bool = true;
        while let Some(token) = self.next_token() {
            let clone = token.clone();
            match token.value {
                SyntaxSymbol(";") | Keyword(ExitScope) | Keyword(EnterScope) => terminated = true,
                Keyword(Class) | SyntaxSymbol("<") => terminated = false,
                _ => {}
            }
            if let BIdentifier(_) | Primitive(_) = token.value {
                if terminated {
                    let assignment = self.peek_assignment();
                    if assignment {
                        terminated = false;
                        let mut token = clone;

                        if let Some(v) = self.parse_type() {
                            token.value = Primitive(v);
                        }

                        out.push(token);
                        continue;
                    }
                }
            }
            out.push(clone);
        }

        self.source = out;
    }

    fn parse_type(&mut self) -> Option<ValueType<'a>> {
        let mut name: BigIdentifier = BigIdentifier::default();
        let mut out = None;
        let mut expect_closing = false;
        self.index -= 1;

        'm: while let Some(token) = self.next_token() {
            match &token.value {
                Primitive(p) => {
                    name = BigIdentifier::default();
                    out = Some(p.clone());
                }
                SyntaxSymbol("<") => {
                    if let Some(_) = out {
                        let a = self.parse_generics();
                        out = Some(PointerWithGenerics(name.clone(), a));
                    }
                }
                SyntaxSymbol("[") => expect_closing = true,
                SyntaxSymbol("]") => {
                    if expect_closing {
                        out = Some(Array(Box::from(out.unwrap())));
                        expect_closing = false;
                    }
                }
                BIdentifier(a) => {
                    if let None = out {
                        name = a.clone();
                        out = Some(Pointer(name.clone()))
                    } else {
                        break 'm;
                    }
                }
                SyntaxSymbol(_) => break 'm,
                _ => (),
            }
        }
        self.index -= 1;
        out
    }

    fn parse_generics(&mut self) -> Vec<ValueType<'a>> {
        let mut out: Vec<ValueType<'a>> = Vec::new();

        'm: while let Some(token) = self.next_token() {
            match &token.value {
                BIdentifier(_) | Primitive(_) => {
                    let typ = self.parse_type();
                    if let Some(typ) = typ {
                        out.push(typ);
                    }
                }
                SyntaxSymbol(">") => {
                    break 'm;
                }
                _ => {}
            }
        }
        out
    }

    fn peek_assignment(&mut self) -> bool {
        let index = self.index;
        let mut ident_count = 0u8;
        let mut depth = 0usize;
        let mut steps = 0u8;
        while let Some(token) = self.next_token() {
            if let SyntaxSymbol("<") | SyntaxSymbol("[") = token.value {
                depth += 1;
            }
            if let SyntaxSymbol(">") | SyntaxSymbol("]") = token.value {
                if depth == 0 {
                    self.index = index;
                    return false;
                }
                depth -= 1;
            }
            if depth == 0 {
                if let BIdentifier(..) = token.value {
                    ident_count += 1;
                }
                steps += 1;
                if let SyntaxSymbol(a) = token.value {
                    let op = self.config.binary_ops.get(a);
                    if if let Some(Operation::Assignment) = op {
                        true
                    } else {
                        a == "(" || a == ";"
                    } {
                        self.index = index;
                        return if ident_count == 1 { true } else { false };
                    }
                    continue;
                }
                if steps > 4 || ident_count > 2 {
                    self.index = index;
                    return false;
                }
            }
        }
        self.index = index;
        false
    }

    fn next_token(&mut self) -> Option<&Lexicon<'a>> {
        let out = Some(self.source.get(self.index)?);
        self.index += 1;
        out
    }
    fn peek(&self) -> Option<&Lexicon<'a>> {
        let out = Some(self.source.get(self.index)?);
        out
    }

    fn parse_import(&mut self) -> Option<BigIdentifier<'a>> {
        let mut out = None;
        if let Some(token) = self.next_token() {
            if let BIdentifier(a) = &token.value {
                out = Some(a.clone());
            }
        }
        self.index += 1;
        out
    }

    fn get_classes(&mut self) -> Classes<'a> {
        let mut package = BigIdentifier::default();
        let mut imports = Vec::new();
        let mut classes = Vec::new();
        let mut current = ClassDescription::new();
        let mut class_keyword = false;
        while let Some(token) = self.next_token() {
            match &token.value {
                SyntaxSymbol("<") => {
                    self.parse_generics_template(&mut current.generics);
                }
                Keyword(Import) => {
                    let a = self.parse_import();
                    if let Some(a) = a {
                        imports.push(a);
                    }
                }
                Keyword(Class) => {
                    class_keyword = true;
                }
                Keyword(Public) => current.public = true,
                Keyword(Private) => current.public = false,
                Keyword(EnterScope) => {
                    if !class_keyword {
                        Global::error(format_args!(
                            "expected \"class\" got  \"{}\" instead",
                            token.text
                        ))
                    }
                    self.depth += 1;
                    self.put_methods_fields(
                        &current.name,
                        &mut current.methods,
                        &mut current.fields,
                    );
                    if package.is_empty() && !current.public {
                        Global::error(format_args!(
                            "Classes in the unnamed package cannot be private \"{:?}\"\n{} make the public with the keyword: \"{}\"",
                            current.name,
                            "help:".bright_green(),
                            self.config.keyword_of(Public)
                        ))
                    }
                    classes.push(current);
                    current = ClassDescription::new();
                }
                Keyword(Package) => {
                    let a = self.parse_import();

                    if let Some(a) = a {
                        package = a;
                    }
                }
                Keyword(Abstract) => current.abstrct = true,
                Keyword(Static) => current.finl = true,
                Keyword(Final) => current.finl = true,

                BIdentifier(name) => {
                    current.name = name.clone();
                }
                _ => Global::error(format_args!("unexpected token {:?}", token)),
            }
        }
        Classes {
            classes,
            imports,
            package,
        }
    }

    fn parse_generics_template(&mut self, vec: &mut Vec<&'a str>) {
        while let Some(token) = self.next_token() {
            match &token.value {
                SyntaxSymbol(",") => {}
                SyntaxSymbol(">") => {
                    return;
                }
                BIdentifier(name) => {
                    vec.push(name.first().unwrap());
                }
                _ => Global::error(format_args!("unexpected token {:?}", token)),
            }
        }
    }

    fn put_methods_fields(
        &mut self,
        class_name: &BigIdentifier<'a>,
        methods: &mut Vec<MethodDescription<'a>>,
        fields: &mut Vec<FieldDescription<'a>>,
    ) {
        let mut type_found = false;
        let mut current = SemiDescription::new();
        while let Some(token) = self.next_token() {
            match &token.value {
                Keyword(EnterScope) => {
                    self.parse_block(&mut current.body);
                    methods.push(current.method());
                    type_found = false;
                    current = SemiDescription::new();
                }
                Keyword(a) => match a {
                    ExitScope => return,
                    Public => {
                        current.public = true;
                    }
                    Private => {
                        current.public = false;
                    }
                    Abstract => {
                        current.abstrct = true;
                    }
                    Final => {
                        current.finl = true;
                    }
                    Static => {
                        current.statc = true;
                    }
                    _ => Global::error(format_args!("unexpected token {:?}", token))
                },
                Primitive(typ) => {
                    if type_found {
                        Global::error(format_args!("unexpected token {:?}", token))
                    }
                    type_found = true;
                    current.typ = typ.clone();
                }
                BIdentifier(text) => {
                    if !type_found {
                        type_found = true;
                        current.typ = Pointer(text.clone());
                    } else {
                        current.name = text.clone();
                    }
                }
                SyntaxSymbol("<") => self.parse_generics_template(&mut current.generics),
                SyntaxSymbol("=") => self.parse_expression(&mut current.body),
                SyntaxSymbol(":") => type_found = false,
                SyntaxSymbol("(") => {
                    current.method = true;
                    current.arguments = self.parse_arguments();
                    if !current.statc {
                        current.arguments.insert(
                            0,
                            (Pointer(class_name.clone()), BigIdentifier::from_str("this")),
                        )
                    }
                    type_found = true;
                }

                SyntaxSymbol(";") => {
                    if !current.method {
                        fields.push(current.field());
                    } else {
                        methods.push(current.method());
                    }
                    type_found = false;
                    current = SemiDescription::new();
                }
                _ => Global::error(format_args!("unexpected token {:?}", token)),
            }
        }
    }

    fn parse_arguments(&mut self) -> SmallVec<[(ValueType<'a>, BigIdentifier<'a>); 16]> {
        let mut out = SmallVec::new();
        let mut current = (ValueType::Void, BigIdentifier::new());
        let mut type_found: bool = false;

        while let Some(token) = self.next_token() {
            match &token.value {
                Primitive(_) => {
                    if type_found {
                        Global::error(format_args!("unexpected token {:?}", token))
                    }
                    current.0 = self.parse_type().unwrap();
                    type_found = true;
                }
                BIdentifier(text) => {
                    if !type_found {
                        type_found = true;
                        current.0 = self.parse_type().unwrap();
                    } else {
                        current.1 = text.clone();
                    }
                }
                SyntaxSymbol(":") => type_found = false,
                SyntaxSymbol(")") => {
                    out.push(current);
                    return out;
                }
                SyntaxSymbol(",") => {
                    type_found = false;
                    out.push(current);
                    current = (ValueType::Void, BigIdentifier::new());
                }
                _ => Global::error(format_args!("unexpected token {:?}", token))
            }
        }
        out
    }

    fn parse_expression(&mut self, node: &mut Node<'a>) {
        self.expr_nodes(node, false);
    }

    fn filled(nodes: &Vec<Node>) -> bool {
        let mut out = true;
        for n in nodes {
            out &= n.is_full()
        }
        out
    }

    fn recursive_fitting(
        &mut self,
        nodes: Vec<Node<'a>>,
        node: &mut Node<'a>,
        in_block: bool,
    ) -> Vec<Node<'a>> {
        let mut out = nodes.clone();
        let mut eliminated: Vec<usize> = Vec::new();
        let mut left: Option<&Node> = None;
        let mut far_left: Option<&Node> = None;
        for i in 0..nodes.len() {
            left = if i > 0 { nodes.get(i - 1) } else { None };
            far_left = if i > 1 { out.get(i - 2) } else { None };

            let right = nodes.get(i + 1);
            let node = nodes.get(i).unwrap();
            if node.is_full() {
                let left_p = left.uncertain_precedence(self.config);
                let right_p = right.uncertain_precedence(self.config);

                if left_p + right_p == 0 {
                    if let Some(left) = left {
                        if left.is_keyword() {
                            if left.left_available() {
                                out.get_mut(i - 1).unwrap().give_left(node.clone());
                                eliminated.push(i);
                                continue;
                            } else if left.right_available() {
                                out.get_mut(i - 1).unwrap().give_right(node.clone());
                                eliminated.push(i);
                                continue;
                            }
                        }
                    }
                }

                if right_p > left_p {
                    if let Some(right) = right {
                        if right.left_available() {
                            out.get_mut(i + 1).unwrap().give_left(node.clone());
                            eliminated.push(i);
                        }
                    }
                } else {
                    if let Some(left) = left {
                        if left.right_available() {
                            out.get_mut(i - 1).unwrap().give_right(node.clone());
                            eliminated.push(i);
                        }
                    }
                }
            }
        }

        let mut c = 0;
        for us in eliminated {
            out.remove(us - c);
            c += 1;
        }

        if !Self::filled(&out) {
            self.recursive_fitting(out, node, in_block)
        } else {
            if in_block {
                *node = Block::new_node(out.clone())
            } else {
                if out.len() == 1 {
                    *node = out.first().unwrap().clone();
                } else {
                    let mut nodes: Vec<Node<'a>> = Vec::new();
                    out.iter()
                        .filter(|a| {
                            if let Node::ArgumentSeparator = a {
                                false
                            } else {
                                true
                            }
                        })
                        .for_each(|a| nodes.push(a.clone()));
                    *node = Node::Arguments(nodes);
                }
            }
            out
        }
    }

    fn resolve_temps(
        &mut self,
        nodes: Vec<Node<'a>>,
        node: &mut Node<'a>,
        in_block: bool,
    ) -> Vec<Node<'a>> {
        let mut out: Vec<Node<'a>> = Vec::new();
        let mut index: usize = 0;
        let mut last: Option<&Node<'a>> = None;
        for n in &nodes {
            if let Node::TempOp(..) = n {
                if let Some(n) = n.determine_temp(
                    &nodes,
                    index,
                    last,
                    &self.config.binary_ops,
                    &self.config.left_unary_ops,
                    &self.config.right_unary_ops,
                ) {
                    out.push(n.clone());
                } else {
                    Global::error(format_args!(
                        "temp expression failed to determine temp operator {:?}",
                        n
                    ));
                }
            } else {
                out.push(n.clone());
            }
            index += 1;
            last = out.last();
        }
        self.recursive_fitting(out, node, in_block)
    }

    fn expr_nodes(&mut self, node: &mut Node<'a>, in_block: bool) -> Vec<Node> {
        let mut out = Vec::new();
        'm: while let Some(token) = self.next_token() {
            match &token.value {
                Keyword(Else) => {
                    if let Some(a) = self.next_token() {
                        if let Keyword(If) = a.value {
                            out.push(Node::Elif(DN.boxed(), DN.boxed()));
                        } else {
                            out.push(Node::Else(DN.boxed()));
                            self.index -= 1;
                        }
                    } else {
                        self.index -= 1;
                    }
                }
                Keyword(EnterScope) => {
                    let mut node = Node::default();
                    self.parse_block(&mut node);
                    out.push(node);
                }
                Keyword(ExitScope) => {
                    break 'm;
                }
                SyntaxSymbol("[") => {
                    let mut node = Node::default();
                    self.parse_expression(&mut node);
                    out.push(Node::binary_op(Index));
                    out.push(node);
                }
                SyntaxSymbol("(") => {
                    let mut node = Node::default();
                    self.parse_expression(&mut node);
                    if let Some(last) = out.last() {
                        if !last.is_temp() {
                            out.push(Node::binary_op(FunctionCall))
                        }
                    }
                    out.push(node);
                }
                SyntaxSymbol(")") | SyntaxSymbol("]") => {
                    break 'm;
                }
                SyntaxSymbol(",") => {
                    out.push(Node::ArgumentSeparator);
                }
                SyntaxSymbol(";") => {
                    if in_block {
                        out.push(Node::Terminator);
                    } else {
                        self.index -= 1;
                        break 'm;
                    }
                }
                SyntaxSymbol(a) => out.push(Node::TempOp(a)),
                a => {
                    if let Some(a) = a.to_node() {
                        out.push(a)
                    } else {
                        Global::error(format_args!("unexpected token \"{:?}\"", token))
                    }
                }
            }
        }
        self.resolve_temps(out, node, in_block)
    }

    fn parse_block(&mut self, node: &mut Node<'a>) {
        self.expr_nodes(node, true);
    }
}

impl<'a> Parser<'a> {
    pub fn new(source: Vec<Lexicon<'a>>, config: &'a Config<'a>) -> Parser<'a> {
        Parser {
            source,
            config,
            index: 0,
            depth: 0,
        }
    }
}
