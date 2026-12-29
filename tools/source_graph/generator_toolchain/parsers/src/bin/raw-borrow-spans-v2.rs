//! Identify exact C2Rust ref-mut local pattern and place-expression spans.
use generator_parsers::{Position, tree};
use serde::Serialize;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

#[derive(Serialize)]
struct Local {
    function: String,
    name: String,
    statement: Position,
    pattern: Position,
    identifier: Position,
    initializer: Position,
}

#[derive(Default)]
struct Inventory {
    function: String,
    rows: Vec<Local>,
}

impl<'ast> Visit<'ast> for Inventory {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        let outer = std::mem::replace(&mut self.function, node.sig.ident.to_string());
        self.visit_block(&node.block);
        self.function = outer;
    }

    fn visit_local(&mut self, node: &'ast syn::Local) {
        if let syn::Pat::Ident(pattern) = &node.pat
            && pattern.by_ref.is_some()
            && pattern.mutability.is_some()
        {
            assert!(pattern.subpat.is_none());
            let init = node
                .init
                .as_ref()
                .expect("ref-mut local requires initializer");
            assert!(init.diverge.is_none());
            assert!(
                matches!(&*init.expr, syn::Expr::Unary(value) if matches!(value.op, syn::UnOp::Deref(_))),
                "Only dereferenced pointer places are supported."
            );
            self.rows.push(Local {
                function: self.function.clone(),
                name: pattern.ident.to_string(),
                statement: node.span().into(),
                pattern: node.pat.span().into(),
                identifier: pattern.ident.span().into(),
                initializer: init.expr.span().into(),
            });
        }
        visit::visit_local(self, node);
    }
}

fn inspect(tree: &syn::File) -> Vec<Local> {
    let mut inventory = Inventory::default();
    inventory.visit_file(tree);
    inventory.rows
}

fn main() {
    let paths: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(paths.len(), 1);
    println!(
        "{}",
        serde_json::to_string(&inspect(&tree(&paths[0]))).unwrap()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn functions(source: &str) -> Vec<String> {
        inspect(&syn::parse_file(source).unwrap())
            .into_iter()
            .map(|row| row.function)
            .collect()
    }

    #[test]
    fn only_dereferenced_ref_mut_locals() {
        let nested =
            "fn outer(){let ref mut fresh0=*pointer;fn inner(){let ref mut fresh1=**other;}}";
        assert_eq!(
            functions(&format!("{nested}fn normal(){{let mut value=0;}}")),
            ["outer", "inner"]
        );
    }

    #[test]
    fn raw_pointer_candidate_has_no_reference_pattern() {
        assert!(functions("fn f(){let fresh=&raw mut *pointer;*fresh=4;}").is_empty());
    }

    #[test]
    #[should_panic(expected = "dereferenced pointer places")]
    fn non_place_initializer_is_rejected() {
        functions("fn f(){let ref mut fresh=4;}");
    }
}
