use std::rc::Rc;
use crate::compiler_config::{Config, Global};
use crate::lexer::ValueType;
use crate::lexer::ValueType::*;
use crate::parser::{BigIdentifier, Classes, IdentifierType, Node};


pub struct SemanticAnalyser<'a> {
    source: Vec<Classes<'a>>,
    config: &'a Config<'a>,
    types: Vec<(BigIdentifier<'a>, bool)>,
}


impl <'a> SemanticAnalyser<'a> {

    pub fn new(source: Vec<Classes<'a>>, config: &'a Config<'a>) -> SemanticAnalyser<'a> {
        SemanticAnalyser { source, config, types: Vec::new() }
    }


    pub fn analyse(mut self) -> Vec<Classes<'a>> {
        self.resolve_identifiers();
        self.source
    }

    fn expand_identifiers(&mut self) {
        for package in &mut self.source{
            for class in &mut package.classes{
                let class_name = class.name.pre_insert(&package.package);
                self.types.push((class_name.clone(), class.public));
                for field in &mut class.fields{
                    field.name.pre_insert(class_name);
                }
                for method in &mut class.methods {
                    method.name.pre_insert(class_name);
                }
            }
        }
    }

    fn resolve_identifiers(&mut self) {
        self.expand_identifiers();

        for package in &mut self.source{
            for class in &mut package.classes{
                for field in &mut class.fields{
                    Self::resolve_type((&package.package, &package.imports), &self.types, &mut field.typ);
                    Self::resolve_body((&package.package, &package.imports), &self.types, &mut field.value);
                }
                for method in &mut class.methods{
                    Self::resolve_type((&package.package, &package.imports), &self.types, &mut method.output);
                    Self::resolve_body((&package.package, &package.imports), &self.types, &mut method.body);
                }
            }
        }
    }

    fn resolve_type(package: (&BigIdentifier<'_>, &Vec<BigIdentifier<'a>>), types: &Vec<(BigIdentifier<'a>, bool)>, value: &mut ValueType<'a>){
        match value{
            Pointer(a) | PointerWithGenerics(a, ..) => {
                for import in package.1 {
                    if let Some(last_ident) = import.last() {
                        if a.ends_with_str(last_ident) {
                            let mut valid: bool = false;
                            types.iter().for_each(|(ident, public)| {valid |= ident.equals(import) && *public});
                            if valid {
                                a.pre_insert_without_last(import);
                            } else {
                                Global::error(format_args!("use of invalid or private type {import:?}"));
                            }
                        }
                    }
                }
                let mut valid: bool = false;
                types.iter().for_each(|(ident, public)| {valid |= *public && ident.equals(a)});
                if !a.starts_with(package.0) && !valid  {
                    Global::error(format_args!("use of invalid or private type {a:?}"));
                }

                if let PointerWithGenerics(_, g) = value{
                    for value in g {
                        Self::resolve_type(package, types, value)
                    }
                }
            }

            _ => ()
        }
    }

    fn resolve_body(package:(&BigIdentifier, & Vec<BigIdentifier>), types: &Vec<(BigIdentifier<'a>, bool)>, value: &mut Node<'a>){
        let mut stack: Vec<&BigIdentifier<'a>> = Vec::new();



    }

    fn is_type(source: &Vec<Classes>, name: &BigIdentifier) -> bool{
        for package in source {
            for class in &package.classes{
                if class.name.equals(name){
                    return true;
                }
            }
        }
        false
    }


}