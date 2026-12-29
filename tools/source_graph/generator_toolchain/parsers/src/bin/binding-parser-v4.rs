//! A lexical binding inventory, not Rust name resolution or numerical proof.
use generator_parsers::{Position, tree};
use proc_macro2::Span;
use quote::ToTokens;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

fn ident_name(ident: &syn::Ident) -> String {
    ident.unraw().to_string()
}

#[derive(Default)]
struct Patterns(Vec<(String, Span)>);

impl<'ast> Visit<'ast> for Patterns {
    fn visit_pat_ident(&mut self, node: &'ast syn::PatIdent) {
        self.0.push((ident_name(&node.ident), node.ident.span()));
        visit::visit_pat_ident(self, node);
    }
}

#[derive(Serialize)]
struct Binding {
    id: usize,
    name: String,
    kind: &'static str,
    blocks: Vec<usize>,
    position: Position,
}

/// A further place at which one pattern binds the same name.
#[derive(Serialize)]
struct Alias {
    id: usize,
    name: String,
    position: Position,
}

#[derive(Serialize)]
struct Reference {
    name: String,
    binding: Option<usize>,
    storage_namespace: bool,
    blocks: Vec<usize>,
    position: Position,
}

#[derive(Serialize)]
struct Statement {
    kind: &'static str,
    position: Position,
}

#[derive(Serialize)]
struct Block {
    id: usize,
    parents: Vec<usize>,
    position: Position,
    statements: Vec<Statement>,
}

#[derive(Serialize)]
struct Macro {
    path: String,
    tokens: String,
    position: Position,
}

/// One function: its parameters, and what its body binds and refers to.
#[derive(Default, Serialize)]
struct Function {
    name: String,
    position: Position,
    item_position: Position,
    body_position: Position,
    bindings: Vec<Binding>,
    binding_aliases: Vec<Alias>,
    references: Vec<Reference>,
    blocks: Vec<Block>,
    unparsed_macros: Vec<Macro>,
    #[serde(skip)]
    scopes: Vec<HashMap<String, usize>>,
    #[serde(skip)]
    current_block: Vec<usize>,
}

impl Function {
    fn new(node: &syn::ItemFn) -> Self {
        let mut function = Self {
            name: ident_name(&node.sig.ident),
            position: node.sig.ident.span().into(),
            item_position: node.span().into(),
            body_position: node.block.span().into(),
            ..Self::default()
        };
        function.scoped(|function| {
            for argument in &node.sig.inputs {
                if let syn::FnArg::Typed(argument) = argument {
                    function.pattern(&argument.pat, "parameter");
                }
            }
            function.visit_block(&node.block);
        });
        function
    }

    /// `inner`, with a scope of its own for the names that it binds.
    fn scoped(&mut self, inner: impl FnOnce(&mut Self)) {
        self.scopes.push(HashMap::new());
        inner(self);
        self.scopes.pop();
    }

    fn add(&mut self, name: String, span: Span, kind: &'static str) {
        let id = self.bindings.len();
        self.scopes.last_mut().unwrap().insert(name.clone(), id);
        self.bindings.push(Binding {
            id,
            name,
            kind,
            blocks: self.current_block.clone(),
            position: span.into(),
        });
    }

    fn pattern(&mut self, pat: &syn::Pat, kind: &'static str) {
        let mut values = Patterns::default();
        values.visit_pat(pat);
        let mut names = HashSet::new();
        for (name, span) in values.0 {
            if names.insert(name.clone()) {
                self.add(name, span, kind);
            } else {
                let id = self.resolved(&name).unwrap();
                self.binding_aliases.push(Alias {
                    id,
                    name,
                    position: span.into(),
                });
            }
        }
    }

    fn resolved(&self, name: &str) -> Option<usize> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
    }

    fn condition(&mut self, node: &syn::Expr) {
        match node {
            syn::Expr::Let(node) => {
                self.visit_expr(&node.expr);
                self.pattern(&node.pat, "condition_pattern");
            }
            syn::Expr::Binary(node) if matches!(node.op, syn::BinOp::And(_)) => {
                self.condition(&node.left);
                self.condition(&node.right);
            }
            _ => self.visit_expr(node),
        }
    }
}

impl<'ast> Visit<'ast> for Function {
    fn visit_block(&mut self, node: &'ast syn::Block) {
        let id = self.blocks.len();
        let statements = node.stmts.iter().map(|statement| Statement {
            kind: match statement {
                syn::Stmt::Local(_) => "local",
                syn::Stmt::Item(_) => "item",
                syn::Stmt::Expr(..) => "expression",
                syn::Stmt::Macro(_) => "macro",
            },
            position: statement.span().into(),
        });
        self.blocks.push(Block {
            id,
            parents: self.current_block.clone(),
            position: node.span().into(),
            statements: statements.collect(),
        });
        self.current_block.push(id);
        self.scoped(|function| {
            // Item statics are in scope across the entire Rust block, independently
            // of their textual statement position. Let bindings are sequential.
            for statement in &node.stmts {
                let (ident, kind) = match statement {
                    syn::Stmt::Item(syn::Item::Static(item)) => (&item.ident, "local_static"),
                    syn::Stmt::Item(syn::Item::Const(item)) => (&item.ident, "local_const"),
                    syn::Stmt::Item(syn::Item::Fn(item)) => (&item.sig.ident, "local_function"),
                    _ => continue,
                };
                function.add(ident_name(ident), ident.span(), kind);
            }
            visit::visit_block(function, node);
        });
        self.current_block.pop();
    }

    fn visit_local(&mut self, node: &'ast syn::Local) {
        // The initializer still sees the previous binding of the same name.
        if let Some(init) = &node.init {
            self.visit_expr(&init.expr);
            if let Some((_, expr)) = &init.diverge {
                self.visit_expr(expr);
            }
        }
        self.pattern(&node.pat, "local");
    }

    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        self.visit_expr(&node.expr);
    }

    fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}

    fn visit_expr_path(&mut self, node: &'ast syn::ExprPath) {
        let segments = &node.path.segments;
        let storage = segments.len() == 2 && segments[0].ident == "CGlobals";
        if node.qself.is_none()
            && node.path.leading_colon.is_none()
            && (segments.len() == 1 || storage)
        {
            let ident = &segments.last().unwrap().ident;
            let name = ident_name(ident);
            let binding = if storage { None } else { self.resolved(&name) };
            self.references.push(Reference {
                name,
                binding,
                storage_namespace: storage,
                blocks: self.current_block.clone(),
                position: ident.span().into(),
            });
        }
        visit::visit_expr_path(self, node);
    }

    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.visit_expr(&node.expr);
        self.scoped(|function| {
            function.pattern(&node.pat, "for_pattern");
            function.visit_block(&node.body);
        });
    }

    fn visit_expr_closure(&mut self, node: &'ast syn::ExprClosure) {
        self.scoped(|function| {
            for argument in &node.inputs {
                function.pattern(argument, "closure_parameter");
            }
            function.visit_expr(&node.body);
        });
    }

    fn visit_arm(&mut self, node: &'ast syn::Arm) {
        self.scoped(|function| {
            function.pattern(&node.pat, "match_pattern");
            if let Some((_, guard)) = &node.guard {
                function.condition(guard);
            }
            function.visit_expr(&node.body);
        });
    }

    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        self.scoped(|function| {
            function.condition(&node.cond);
            function.visit_block(&node.then_branch);
        });
        if let Some((_, other)) = &node.else_branch {
            self.visit_expr(other);
        }
    }

    fn visit_expr_while(&mut self, node: &'ast syn::ExprWhile) {
        self.scoped(|function| {
            function.condition(&node.cond);
            function.visit_block(&node.body);
        });
    }

    fn visit_expr_let(&mut self, node: &'ast syn::ExprLet) {
        self.visit_expr(&node.expr);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        // Arbitrary macro DSL tokens are not Rust expression/name resolution.
        // A consumer must reject a candidate rename hidden in this inventory
        // until it supplies a separately validated transparent-macro handler.
        self.unparsed_macros.push(Macro {
            path: node.path.to_token_stream().to_string(),
            tokens: node.tokens.to_string(),
            position: node.span().into(),
        });
    }
}

#[derive(Default)]
struct Inventory(Vec<Function>);

impl<'ast> Visit<'ast> for Inventory {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.0.push(Function::new(node));
        // Nested functions have their own scopes and are not captured from the
        // enclosing function. Closure/match/condition patterns are lexical
        // observations, not a substitute for compiler/HIR name resolution.
    }
}

#[derive(Serialize)]
struct Global {
    name: String,
    kind: &'static str,
    position: Position,
    item_position: Position,
    container_position: Option<Position>,
}

fn global_variables(tree: &syn::File) -> Vec<Global> {
    let row = |ident: &syn::Ident, kind, item: Span, container: Option<Span>| Global {
        name: ident_name(ident),
        kind,
        position: ident.span().into(),
        item_position: item.into(),
        container_position: container.map(Position::from),
    };
    let mut output = vec![];
    for item in &tree.items {
        match item {
            syn::Item::Static(item) => {
                output.push(row(&item.ident, "definition", item.span(), None))
            }
            syn::Item::ForeignMod(container) => {
                for item in &container.items {
                    if let syn::ForeignItem::Static(item) = item {
                        output.push(row(
                            &item.ident,
                            "foreign",
                            item.span(),
                            Some(container.span()),
                        ));
                    }
                }
            }
            _ => {}
        }
    }
    output
}

#[derive(Serialize)]
struct Source {
    path: String,
    functions: Vec<Function>,
    global_variables: Vec<Global>,
}

fn main() {
    let sources = std::env::args().skip(1).map(|path| {
        let tree = tree(&path);
        let mut inventory = Inventory::default();
        inventory.visit_file(&tree);
        Source {
            path,
            functions: inventory.0,
            global_variables: global_variables(&tree),
        }
    });
    println!(
        "{}",
        serde_json::to_string(&sources.collect::<Vec<_>>()).unwrap()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inspect(source: &str) -> Function {
        Function::new(&syn::parse_str(source).unwrap())
    }

    /// The bindings to which the references to `name` lead, in their order in the text.
    fn refs(source: &str, name: &str) -> Vec<Option<usize>> {
        let rows = inspect(source).references;
        rows.iter()
            .filter(|row| row.name == name)
            .map(|row| row.binding)
            .collect()
    }

    #[test]
    fn initializer_uses_previous_binding() {
        assert_eq!(
            refs("fn f(x:i32){let x=x+1;let y=x;}", "x"),
            [Some(0), Some(1)]
        );
    }

    #[test]
    fn static_is_block_wide() {
        let source =
            "fn f(){let before=x;{let before=x;static mut x:i32=3;let after=x;}let after=x;}";
        assert_eq!(refs(source, "x"), [None, Some(1), Some(1), None]);
    }

    #[test]
    fn closure_shadows_and_then_leaves() {
        assert_eq!(
            refs("fn f(x:i32){let g=|x:i32|x;let y=x;}", "x"),
            [Some(1), Some(0)]
        );
    }

    #[test]
    fn if_let_only_then_branch() {
        let source = "fn f(x:Option<i32>){if let Some(x)=x{sink(x);}else{sink(x);}sink(x);}";
        assert_eq!(refs(source, "x"), [Some(0), Some(1), Some(0), Some(0)]);
    }

    #[test]
    fn let_chain_binding_reaches_rhs() {
        let source = "fn f(x:Option<i32>){if let Some(x)=x&&x>0{sink(x);}sink(x);}";
        assert_eq!(refs(source, "x"), [Some(0), Some(1), Some(1), Some(0)]);
    }

    #[test]
    fn while_let_binding_leaves() {
        let source = "fn f(x:Option<i32>){while let Some(x)=x{sink(x);break;}sink(x);}";
        assert_eq!(refs(source, "x"), [Some(0), Some(1), Some(0)]);
    }

    #[test]
    fn match_arm_guard_is_local() {
        let source = "fn f(x:Option<i32>){match x{Some(x)if x>0=>sink(x),_=>sink(x)};sink(x);}";
        assert_eq!(
            refs(source, "x"),
            [Some(0), Some(1), Some(1), Some(0), Some(0)]
        );
    }

    #[test]
    fn for_iterable_uses_outer() {
        assert_eq!(
            refs("fn f(x:[i32;2]){for x in x{sink(x);}sink(x);}", "x"),
            [Some(0), Some(1), Some(0)]
        );
    }

    #[test]
    fn or_pattern_has_one_binding() {
        let source = "fn f(x:Result<i32,i32>){match x{Ok(x)|Err(x)=>sink(x)}}";
        assert_eq!(refs(source, "x"), [Some(0), Some(1)]);
        assert_eq!(inspect(source).binding_aliases.len(), 1);
    }

    #[test]
    fn raw_identifier_preserves_c_spelling() {
        assert_eq!(refs("fn f(r#in:i32){sink(r#in);}", "in"), [Some(0)]);
    }

    #[test]
    fn macros_are_explicitly_unresolved() {
        let source = "fn f(x:i32){some_macro!(x);}";
        assert!(refs(source, "x").is_empty());
        assert_eq!(inspect(source).unparsed_macros.len(), 1);
    }

    #[test]
    fn globals_are_exact_item_spans() {
        let source = "#[no_mangle] pub static mut X:i32=0; unsafe extern \"C\"{pub static mut Y:i32;fn ignored();} fn f(){static mut Z:i32=0;}";
        let rows = global_variables(&syn::parse_str(source).unwrap());
        let found: Vec<_> = rows
            .iter()
            .map(|row| (row.name.as_str(), row.kind))
            .collect();
        assert_eq!(found, [("X", "definition"), ("Y", "foreign")]);
    }
}
