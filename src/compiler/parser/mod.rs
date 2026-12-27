use crate::lexer::Constant;
use std::fmt::{Debug};
use crate::compiler_config::{Config, Global};
use crate::lexer::Keyword::*;
use crate::lexer::LexerType::*;
use crate::lexer::{LexerType, Lexicon, ValueType};
use smallvec::SmallVec;

pub struct Parser<'a> {
    config: &'a Config<'a>,
    source: Vec<Lexicon<'a>>,
    index: usize,
    depth: usize,
}

#[derive(Debug)]
pub struct Block<'a>{
    nodes: Vec<Node<'a>>
}

#[derive(Debug)]
pub enum Node<'a>{
    Block(Block<'a>),
    FunctionCall(&'a str, Vec<Node<'a>>),
    TempOp(&'a str),
    BinaryOp(&'a str, Box<Node<'a>>, Box<Node<'a>>),
    UnaryOp(&'a str, Box<Node<'a>>),
    Integer(i128, ValueType<'a>), // like 5 or 0x3
    Float(f64, ValueType<'a>),    // like 5.0
    String(&'a str, usize),       // raw strings, and their type
    Char(&'a str),         // chars
    Identifier(&'a str), //identifiers like custom types, method and variable names or anything unknown
    Constant(Constant),  //constants like true, false and null
    Default,
}

impl Node<'_>{
    pub fn is_temp_op(&self) -> bool {
        if let Node::TempOp(..) = self { true }
        else { false }
    }
    pub fn is_value(&self) -> bool {
        !self.is_temp_op()
    }
}
impl Default for Node<'_>{
    fn default() -> Self {
        Node::Default
    }
}

#[derive(Default, Debug)]
pub struct ClassDescription<'a> {
    name: &'a str,
    fields: Vec<FieldDescription<'a>>,
    methods: Vec<MethodDescription<'a>>,
    generics: SmallVec<[ValueType<'a>; 16]>,
    abstrct: bool,
    public: bool,
    finl: bool,
}
impl<'a> ClassDescription<'a> {
    pub fn new() -> ClassDescription<'a> {
        Self::default()
    }
}

#[derive(Debug)]
struct SemiDescription<'a>{
    method: bool,
    name: &'a str,
    arguments: SmallVec<[(ValueType<'a>, &'a str); 16]>,
    typ: ValueType<'a>,
    abstrct: bool,
    public: bool,
    finl: bool,
    statc: bool,
    generics: SmallVec<[ValueType<'a>; 16]>,
    body: Node<'a>
}

impl<'a> SemiDescription<'a> {
    pub fn new() -> SemiDescription<'a> {
        SemiDescription{
            method: false,
            name: "",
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
        FieldDescription{
            name: self.name,
            typ: self.typ,
            abstrct: self.abstrct,
            public: self.public,
            statc: self.statc,
            finl: self.finl,
            value: self.body
        }
    }

    pub fn method(self) -> MethodDescription<'a> {
        MethodDescription{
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
    name: &'a str,
    typ: ValueType<'a>,
    abstrct: bool,
    public: bool,
    statc: bool,
    finl: bool,
    value: Node<'a>
}

impl<'a> FieldDescription<'a> {
    pub fn new() -> FieldDescription<'a> {
        FieldDescription{
            name: "",
            typ:  ValueType::Void,
            abstrct: false,
            public: false,
            statc: false,
            finl: false,
            value: Node::default()
        }
    }
}

impl<'a> MethodDescription<'a> {
    pub fn new() -> MethodDescription<'a> {
        MethodDescription{
            name: "",
            output:  ValueType::Void,
            abstrct: false,
            public: false,
            statc: false,
            arguments: Default::default(),
            generics: Default::default(),
            body: Node::default()
        }
    }
}
#[derive(Default, Debug)]
pub struct MethodDescription<'a> {
    name: &'a str,
    arguments: SmallVec<[(ValueType<'a>, &'a str); 16]>,
    output: ValueType<'a>,
    abstrct: bool,
    public: bool,
    statc: bool,
    generics: SmallVec<[ValueType<'a>; 16]>,
    body: Node<'a>
}
impl<'a> Parser<'a> {
    pub fn parse(&mut self) -> Vec<ClassDescription<'a>> {
        self.get_classes()
    }
    fn peek(&self) -> Option<&Lexicon<'a>>{
        let out = Some(self.source.get(self.index)?);
        println!("{out:?}");
        out
    }
    fn next_token(&mut self) -> Option<&Lexicon<'a>> {
        let out = Some(self.source.get(self.index)?);
        println!("{out:?}");
        self.index += 1;
        out
    }
    fn get_classes(&mut self) -> Vec<ClassDescription<'a>> {
        let mut out = Vec::new();
        let mut current = ClassDescription::new();
        let mut class_keyword = false;
        while let Some(token) = self.next_token() {
            if let Keyword(kwd) = token.value {
                match kwd {
                    Class => {
                        class_keyword = true;
                    }
                    Public => current.public = true,
                    Private => current.public = false,
                    EnterScope => {
                        if !class_keyword {
                            Global::error(format_args!(
                                "expected \"class\" got  \"{}\" instead",
                                token.text
                            ))
                        }
                        self.depth += 1;
                        self.put_methods_fields(current.name, &mut current.methods, &mut current.fields);
                        out.push(current);
                        current = ClassDescription::new();
                    }

                    Abstract => current.abstrct = true,
                    Static => current.finl = true,
                    Final => current.finl = true,
                    _ => Global::error(format_args!("unexpected token: \"{}\"", token.text)),
                }
            } else if let Identifier(name) = token.value {
                current.name = name;
            }
        }
        out
    }

    fn put_methods_fields(
        &mut self,
        class_name: &'a str,
        methods: &mut Vec<MethodDescription<'a>>,
        fields: &mut Vec<FieldDescription<'a>>,
    ){
        let mut type_found = false;
        let mut current = SemiDescription::new();
        while let Some(token) = self.next_token() {
            match token.value {
                Keyword(a) => match a {
                    ExitScope => return,
                    Public => {current.public = true;}
                    Private => {current.public = false;}
                    Abstract => {current.abstrct = true;}
                    Final => {current.finl = true;}
                    Static => {current.statc = true;}
                    _ => Global::error(format_args!("unexpected token \"{}\"",token.text))
                },
                Primitive(typ) => {
                    if type_found {Global::error(format_args!("unexpected token \"{}\"",token.text))}
                    type_found = true;
                    current.typ = typ;
                }
                Identifier(text) => {
                    if !type_found {
                        type_found = true;
                        current.typ = ValueType::Pointer(text);
                    } else {
                        current.name = text;
                    }
                },
                SyntaxSymbol("=") => self.parse_expression(&mut current.body),
                SyntaxSymbol(":") => type_found = false,
                SyntaxSymbol("(") => {
                    current.method = true;
                    current.arguments = self.parse_arguments();
                    if !current.statc{current.arguments.insert(0,(ValueType::Pointer(class_name),"this"))}
                    type_found = false;
                    methods.push(current.method());
                    current = SemiDescription::new();
                }
                SyntaxSymbol("{") => {
                    self.parse_block(&mut current.body);
                }
                SyntaxSymbol(";") => {
                    if !current.method{
                        fields.push(current.field());
                    }
                    type_found = false;
                    current = SemiDescription::new();
                }
                _ => (),
            }
        }
    }

    fn parse_arguments(&mut self) -> SmallVec<[(ValueType<'a>, &'a str); 16]>{

        let mut out = SmallVec::new();
        let mut current = (ValueType::Void, "");
        let mut type_found: bool = false;

        while let Some(token) = self.next_token() {
            match token.value{
                Primitive(typ) => {
                    if type_found {Global::error(format_args!("unexpected token \"{}\"",token.text))}
                    current.0 = typ;
                    type_found = true;

                }
                Identifier(text) => {
                    if !type_found {
                        type_found = true;
                        current.0 = ValueType::Pointer(text);
                    } else {
                        current.1 = text;
                    }},
                SyntaxSymbol(":") => type_found = false,
                SyntaxSymbol(")") => {

                    out.push(current);
                    return out;
                }
                SyntaxSymbol(",") => {
                    type_found = false;
                    out.push(current);
                    current = (ValueType::Void, "");
                }
                _ => (Global::error(format_args!("unexpected token \"{}\"", token.text)))
            }
        }
        out
    }

    fn parse_expression(&mut self, node: &mut Node){
        let mut first_sweep: Vec<Node> = Vec::new();

    }

    fn raw_expr_nodes(&mut self) -> Vec<Node>{
        let mut out = Vec::new();
        while let Some(token) = self.next_token() {
            match token.value{
                SyntaxSymbol("{") => {
                    let mut node = Node::default();
                    self.parse_block(&mut node);
                    out.push(node);
                }
                SyntaxSymbol("(") => {
                    let mut node = Node::default();
                    self.parse_expression(&mut node);
                    out.push(node);
                }
                SyntaxSymbol(")") => {
                    return out;
                }
                SyntaxSymbol(";") => {
                    self.index -= 1;
                    return out;
                }
                SyntaxSymbol(a) => {
                    out.push(Node::TempOp(a))
                }
                a => {
                    if let Some(a) = a.to_node() {
                        out.push(a)
                    } else {
                        Global::error(format_args!("unexpected token \"{}\"", token.text))
                    }
                }
            }
        }
        out
    }

    fn parse_block(&mut self, node: &mut Node){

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
