//! Checks the AGENTS.md limits: cyclomatic complexity, control-flow nesting,
//! physical lines per file and per function. Closures and nested fn items are
//! measured as functions of their own. Code inside macro invocations is opaque
//! to the parser and is not measured.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};

const MAX_COMPLEXITY: usize = 10;
const MAX_NESTING: usize = 1;
const MAX_FILE_LINES: usize = 300;
const MAX_FN_LINES: usize = 50;

struct Pending<'ast> {
    name: String,
    span: proc_macro2::Span,
    code: Code<'ast>,
}

enum Code<'ast> {
    Block(&'ast syn::Block),
    Expr(&'ast syn::Expr),
}

#[derive(Default)]
struct Collector<'ast> {
    found: Vec<Pending<'ast>>,
}

impl<'ast> Collector<'ast> {
    fn push(&mut self, name: &syn::Ident, span: proc_macro2::Span, block: &'ast syn::Block) {
        let name = name.to_string();
        self.found.push(Pending {
            name,
            span,
            code: Code::Block(block),
        });
    }
}

impl<'ast> Visit<'ast> for Collector<'ast> {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.push(&node.sig.ident, node.span(), &node.block);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.push(&node.sig.ident, node.span(), &node.block);
    }

    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        let Some(block) = &node.default else { return };
        self.push(&node.sig.ident, node.span(), block);
    }
}

#[derive(Default)]
struct Body<'ast> {
    complexity: usize,
    depth: usize,
    max_depth: usize,
    inner: Collector<'ast>,
}

impl<'ast> Body<'ast> {
    fn nested(&mut self, f: impl FnOnce(&mut Self)) {
        self.depth += 1;
        self.max_depth = self.max_depth.max(self.depth);
        f(self);
        self.depth -= 1;
    }

    fn if_chain(&mut self, node: &'ast syn::ExprIf) {
        self.complexity += 1;
        self.visit_expr(&node.cond);
        self.nested(|v| v.visit_block(&node.then_branch));
        match node.else_branch.as_ref().map(|(_, e)| &**e) {
            Some(syn::Expr::If(next)) => self.if_chain(next),
            Some(other) => self.nested(|v| v.visit_expr(other)),
            None => {}
        }
    }
}

impl<'ast> Visit<'ast> for Body<'ast> {
    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        self.if_chain(node);
    }

    fn visit_expr_match(&mut self, node: &'ast syn::ExprMatch) {
        self.complexity += node.arms.len().saturating_sub(1);
        self.visit_expr(&node.expr);
        self.nested(|v| node.arms.iter().for_each(|arm| v.visit_arm(arm)));
    }

    fn visit_arm(&mut self, node: &'ast syn::Arm) {
        self.complexity += usize::from(matches!(node.pat, syn::Pat::Guard(_)));
        visit::visit_arm(self, node);
    }

    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.complexity += 1;
        self.visit_expr(&node.expr);
        self.nested(|v| v.visit_block(&node.body));
    }

    fn visit_expr_while(&mut self, node: &'ast syn::ExprWhile) {
        self.complexity += 1;
        self.visit_expr(&node.cond);
        self.nested(|v| v.visit_block(&node.body));
    }

    fn visit_expr_loop(&mut self, node: &'ast syn::ExprLoop) {
        self.nested(|v| v.visit_block(&node.body));
    }

    fn visit_expr_binary(&mut self, node: &'ast syn::ExprBinary) {
        let short_circuit = matches!(node.op, syn::BinOp::And(_) | syn::BinOp::Or(_));
        self.complexity += usize::from(short_circuit);
        visit::visit_expr_binary(self, node);
    }

    fn visit_local(&mut self, node: &'ast syn::Local) {
        let Some(init) = &node.init else { return };
        self.visit_expr(&init.expr);
        let Some((_, diverge)) = &init.diverge else {
            return;
        };
        self.complexity += 1;
        self.nested(|v| v.visit_expr(diverge));
    }

    fn visit_expr_closure(&mut self, node: &'ast syn::ExprClosure) {
        let (name, span) = ("<closure>".to_string(), node.span());
        self.inner.found.push(Pending {
            name,
            span,
            code: Code::Expr(&node.body),
        });
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.inner.visit_item_fn(node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.inner.visit_impl_item_fn(node);
    }
}

fn measure<'ast>(pending: Pending<'ast>, queue: &mut Vec<Pending<'ast>>) -> Vec<String> {
    let mut body = Body::default();
    match pending.code {
        Code::Block(block) => body.visit_block(block),
        Code::Expr(expr) => body.visit_expr(expr),
    }
    queue.append(&mut body.inner.found);
    let start = pending.span.start().line;
    let lines = pending.span.end().line - start + 1;
    let complexity = body.complexity + 1;
    let at = format!("{}:{start}", pending.name);
    let mut out = Vec::new();
    if lines > MAX_FN_LINES {
        out.push(format!(
            "{at} function has {lines} lines (max {MAX_FN_LINES})"
        ));
    }
    if complexity > MAX_COMPLEXITY {
        out.push(format!(
            "{at} complexity {complexity} (max {MAX_COMPLEXITY})"
        ));
    }
    if body.max_depth > MAX_NESTING {
        out.push(format!(
            "{at} nesting {} (max {MAX_NESTING})",
            body.max_depth
        ));
    }
    out
}

fn check_file(path: &Path) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let file = syn::parse_file(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = Vec::new();
    let lines = text.lines().count();
    if lines > MAX_FILE_LINES {
        out.push(format!("file has {lines} lines (max {MAX_FILE_LINES})"));
    }
    let mut collector = Collector::default();
    collector.visit_file(&file);
    let mut queue = collector.found;
    while let Some(pending) = queue.pop() {
        out.extend(measure(pending, &mut queue));
    }
    Ok(out
        .into_iter()
        .map(|v| format!("{}: {v}", path.display()))
        .collect())
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if dir.is_file() {
        out.extend(
            dir.extension()
                .is_some_and(|x| x == "rs")
                .then(|| dir.to_path_buf()),
        );
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let paths = entries.flatten().map(|e| e.path());
    let (dirs, files): (Vec<_>, Vec<_>) = paths.partition(|p| p.is_dir());
    out.extend(
        files
            .into_iter()
            .filter(|p| p.extension().is_some_and(|x| x == "rs")),
    );
    dirs.iter()
        .filter(|d| !d.ends_with("target"))
        .for_each(|d| rust_files(d, out));
}

fn main() -> ExitCode {
    let roots: Vec<String> = std::env::args().skip(1).collect();
    let roots = if roots.is_empty() {
        vec!["crates".into(), "tools".into()]
    } else {
        roots
    };
    let mut files = Vec::new();
    roots
        .iter()
        .for_each(|r| rust_files(Path::new(r), &mut files));
    files.sort();
    let results: Vec<_> = files.iter().map(|f| check_file(f)).collect();
    let violations: Vec<String> = results
        .into_iter()
        .flat_map(|r| r.unwrap_or_else(|e| vec![e]))
        .collect();
    violations.iter().for_each(|v| println!("{v}"));
    println!(
        "{} files checked, {} violations",
        files.len(),
        violations.len()
    );
    if violations.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn complexity(src: &str) -> usize {
        let block: syn::Block = syn::parse_str(src).unwrap();
        let mut body = Body::default();
        body.visit_block(&block);
        body.complexity + 1
    }

    #[test]
    fn match_arms_and_guards_add_complexity() {
        assert_eq!(complexity("{ match x { 1 => a, _ => b } }"), 2);
        assert_eq!(
            complexity("{ match x { y if y > 1 => a, z if z < 0 => b, _ => c } }"),
            5
        );
    }
}
