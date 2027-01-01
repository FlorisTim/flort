use crate::compiler_config::{Config, Global};
use crate::lexer::LexerType::BIdentifier;
use crate::lexer::ValueType::*;
use crate::lexer::{LexerType, ValueType};
use crate::parser::Node::Identifier;
use crate::parser::{BigIdentifier, Classes, Node, Operation};
use colored::Colorize;

pub struct SemanticAnalyser<'a> {
    source: Vec<Classes<'a>>,
    config: &'a Config<'a>,
    types: Vec<(BigIdentifier<'a>, bool)>,
}

impl<'a> SemanticAnalyser<'a> {
    pub fn new(source: Vec<Classes<'a>>, config: &'a Config<'a>) -> SemanticAnalyser<'a> {
        SemanticAnalyser {
            source,
            config,
            types: Vec::new(),
        }
    }

    pub fn analyse(mut self) -> Vec<Classes<'a>> {
        self.resolve_identifiers();
        self.source
    }

    fn expand_identifiers(&mut self) {
        for package in &mut self.source {
            for class in &mut package.classes {
                let class_name = class.name.pre_insert(&package.package);
                self.types.push((class_name.clone(), class.public));
                for field in &mut class.fields {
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

        for package in &mut self.source {
            for class in &mut package.classes {
                for field in &mut class.fields {
                    Self::resolve_type(
                        (&package.package, &package.imports),
                        &self.types,
                        &mut field.typ,
                    );
                    let mut stack = Vec::new();
                    Self::resolve_body(
                        (&package.package, &package.imports),
                        &self.types,
                        &mut stack,
                        &mut field.value,
                        &field.typ,
                    );
                }
                for method in &mut class.methods {
                    Self::resolve_type(
                        (&package.package, &package.imports),
                        &self.types,
                        &mut method.output,
                    );
                    let mut stack = Vec::new();
                    Self::resolve_body(
                        (&package.package, &package.imports),
                        &self.types,
                        &mut stack,
                        &mut method.body,
                        &method.output,
                    );
                }
            }
        }
    }

    fn resolve_type(
        package: (&BigIdentifier<'a>, &Vec<BigIdentifier<'a>>),
        types: &Vec<(BigIdentifier<'a>, bool)>,
        value: &mut ValueType<'a>,
    ) {
        let imports = package.1;
        let package_name = package.0;

        match value {
            Pointer(ident) | PointerWithGenerics(ident, ..) => {
                let mut completed: bool = false;
                types.iter().for_each(|(typ, _)| {
                    if !ident.pre_insert(package_name).equals(typ) {
                        ident.revert_insert();
                    } else {
                        completed = true;
                    }
                });
                imports.iter().for_each(|import| {
                    types.iter().for_each(|(typ, public)| {
                        let eq = ident.pre_insert_without_last(import).equals(typ);
                        if !(eq && *public) {
                            if eq && !*public {
                                Global::error(format_args!(
                                    "imported type {:?} is private\n{} make it public",
                                    import,
                                    "help:".bright_green()
                                ))
                            }
                            ident.revert_insert();
                        } else {
                            completed = true;
                        }
                    });
                });
                if !completed {
                    Global::error(format_args!(
                        "type {:?} does not exist in this package\n{} create it or import it",
                        ident,
                        "help:".bright_green()
                    ))
                }
                if let PointerWithGenerics(_, a) = value {
                    for generic in a {
                        Self::resolve_type(package, types, generic);
                    }
                }
            }
            Array(ident) => {
                Self::resolve_type(package, types, ident);
            }
            _ => (),
        }
    }

    fn resolve_body(
        package: (&BigIdentifier<'a>, &Vec<BigIdentifier<'a>>),
        types: &Vec<(BigIdentifier<'a>, bool)>,
        stack: &mut Vec<(BigIdentifier<'a>, ValueType<'a>)>,
        value: &mut Node<'a>,
        top_type: &ValueType<'a>,
    ) -> ValueType<'a> {
        let mut output = Void;

        let mut amount: usize = 0;
        let mut last: Option<&Node> = None;
        let nodes = match value {
            Node::Block(a) => &mut a.nodes,
            Node::Arguments(a) => a,
            Identifier(a) => {
                for (ident, typ) in stack {
                    if ident.equals(a) {
                        return typ.clone();
                    }
                }
                Global::error(format_args!("identifier {:?} does not exist", a));
            }
            Node::Integer(_, a) => return a.clone(),
            Node::Cast(_, t) => return t.clone(),
            Node::Float(_, a) => return a.clone(),
            Node::BinaryOp(op, left, right) => {
                let left_type = Self::resolve_body(package, types, stack, left, top_type);
                let right_type = Self::resolve_body(package, types, stack, right, top_type);
                if left_type == right_type {
                    return left_type;
                }

                let common = left_type.get_dominant(&right_type);

                if !left_type.coercible(&common) || !right_type.coercible(&common) {
                    Global::error(format_args!(
                        "cannot perform {:?} on {:?} ({:?}) and {:?} ({:?}) because the types differ",
                        op, left, left_type, right, right_type
                    ))
                }
                if common == right_type {
                    if let Identifier(_) = &**left {
                        if left_type.coercible(&common) {
                            Global::warn(format_args!("added cast to {left:?}"));
                            *left = Box::from(Node::Cast(Box::from(left.clone()), common.clone()));
                        }
                    } else {
                        left.try_coerce_to(&common);
                    }
                } else {
                    if let Identifier(_) = &**right {
                        if right_type.coercible(&common) {
                            Global::warn(format_args!("added cast to {right:?}"));
                            *right = Box::from(Node::Cast(Box::from(right.clone()), common.clone()));
                        }
                    } else {
                        right.try_coerce_to(&common);
                    }
                }
                return common;
            }
            _ => {
                return Void;
            }
        };

        for node in nodes {
            match node {
                Node::Type(a) => Self::resolve_type(package, types, a),
                Node::Return(typ) => {
                    let typ = &Self::resolve_body(package, types, stack, typ, top_type);
                    if top_type != typ {
                        Global::error(format_args!(
                            "cannot return {:?} because identifier is of type {:?}",
                            typ, top_type
                        ))
                    }
                }
                Node::Block(_) => {
                    Self::resolve_body(package, types, stack, node, top_type);
                }
                Node::BinaryOp(op, left, right) => {
                    let right_type = Self::resolve_body(package, types, stack, right, top_type);
                    match op {
                        Operation::Assignment => {
                            if let Node::Identifier(ident) = &**left {
                                let left_type = if let Some(Node::Type(typ)) = last {
                                    //new assignment
                                    amount += 1;
                                    stack.push((ident.clone(), typ.clone()));
                                    typ
                                } else {
                                    &Self::resolve_body(package, types, stack, left, top_type)
                                };
                                if right_type != *left_type {
                                    Global::error(format_args!(
                                        "cannot assign type {:?} to {:?} which is of type {:?}",
                                        right_type, left, left_type
                                    ))
                                }
                            }
                        }
                        _ => (output = Self::resolve_body(package, types, stack, node, top_type)),
                    }
                }
                Identifier(ident) => {
                    if let Some(Node::Type(typ)) = last {
                        amount += 1;
                        stack.push((ident.clone(), typ.clone()));
                    } else {
                        Global::error(format_args!("unexpected identifier {:?}", ident))
                    }
                }
                _ => (),
            }
            last = Some(node);
        }

        for i in 0..amount {
            stack.pop();
        }
        output
    }

    fn is_type(source: &Vec<Classes>, name: &BigIdentifier) -> bool {
        for package in source {
            for class in &package.classes {
                if class.name.equals(name) {
                    return true;
                }
            }
        }
        false
    }
}
