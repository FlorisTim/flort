use crate::parser::Classes;

pub struct SemanticAnalyser<'a> {
    source: Vec<Classes<'a>>
}

impl <'a> SemanticAnalyser<'a> {
    pub fn new(source: Vec<Classes<'a>>) -> SemanticAnalyser<'a> {
        SemanticAnalyser { source }
    }
    pub fn analyse(mut self) -> Vec<Classes<'a>>{
        self.resolve_identifiers();

        self.source
    }
    fn resolve_identifiers(&mut self) {

    }

    //helpers

}