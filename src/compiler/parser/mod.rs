use crate::lexer::LexerType::*;
use crate::lexer::Keyword::*;
use crate::compiler_config::{Config, Global};
use crate::lexer::{Lexicon, ValueType};
use smallvec::SmallVec;
use crate::lexer;

pub struct Parser<'a> {
    config: &'a Config<'a>,
    source: Vec<Lexicon<'a>>,
    index: usize,
    depth: usize
}

#[derive(Default)]
pub struct ClassDescription<'a>{
    name: &'a str,
    fields: Vec<FieldDescription<'a>>,
    methods: Vec<MethodDescription<'a>>,
    generics: SmallVec<[ValueType<'a>; 16]>,
    abstrct: bool,
    public: bool,
    finl: bool,
}
impl<'a> ClassDescription<'a>{
    pub fn new() -> ClassDescription<'a>{Self::default()}
}
pub struct FieldDescription<'a> {
    name: &'a str,
    typ: ValueType<'a>,
}

pub struct MethodDescription<'a>{
    name: &'a str,
    arguments: SmallVec<[(ValueType<'a>); 16]>,
    output: ValueType<'a>,
}
impl<'a> Parser<'a> {
    pub fn parse(&self)   {

    }

    fn next_token(&mut self) -> Option<&Lexicon<'a>>{
        let out = Some(self.source.get(self.index)?);
        self.index += 1;
        out
    }
    fn get_classes(&mut self) -> Vec<ClassDescription> {
        let mut out = Vec::new();
        let mut current = ClassDescription::new();
        let mut class_keyword = false;
        while let Some(token) = self.next_token() {
            if let Keyword(kwd) = token.value {
                match kwd{
                    Class => {class_keyword = true;},
                    Public => {current.public = true},
                    Private => {current.public = false},
                    EnterScope => {
                        if !class_keyword {
                            Global::error(format_args!("expected \"class\" got  \"{}\" instead",token.text))
                        }
                        self.depth += 1;
                        self.put_methods_fields(&mut current.methods, &mut current.fields);
                    }
                    ExitScope => {
                        self.depth -= 1;
                    }
                    Abstract => {current.abstrct = true}
                    Static => {current.finl = true}
                    Final => {current.finl = true}
                    _ => {Global::error(format_args!("unexpected token: \"{}\"",token.text))}
                }
            }
        }
        out
    }

    fn put_methods_fields(&mut self, methods: &mut Vec<MethodDescription>, fields: &mut Vec<FieldDescription>)  {
        while let Some(token) = self.next_token() {

        }
    }
}

impl<'a> Parser<'a> {
    pub fn new(source: Vec<Lexicon<'a>>, config: &'a Config<'a>) -> Parser<'a> {
        Parser {source, config, index: 0, depth: 0 }
    }
}