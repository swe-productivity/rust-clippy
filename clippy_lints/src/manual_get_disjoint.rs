use clippy_config::Conf;
use clippy_utils::diagnostics::span_lint_and_sugg;
use clippy_utils::msrvs::{self, Msrv};
use clippy_utils::span_contains_comment;
use clippy_utils::sugg::Sugg;
use clippy_utils::sym::matches;
use clippy_utils::ty::is_slice_like;
use clippy_utils::visitors::is_local_used;
use rustc_errors::Applicability;
use rustc_hir::{BindingMode, Block, Expr, ExprKind, HirId, ItemKind, Mutability, PatKind, Stmt, StmtKind};
use rustc_lint::{LateContext, LateLintPass};
use rustc_session::impl_lint_pass;
use rustc_span::{Span, sym};

declare_clippy_lint! {
    /// ### What it does
    /// Detects manual iteration over a slice to obtain a fixed number of consecutive elements via `iter.nth()` followed by `iter.next()` calls.
    ///
    /// ### Why is this bad?
    /// `first_chunks` is more efficient and more readable for this purpose and expresses the intent more clearly.
    /// ```
    /// ### Example
    /// ```no_run
    /// let mut iter = slice.iter();
    /// let item1 = iter.nth(n).unwrap();
    /// let item2 = iter.next().unwrap();
    /// let item3 = iter.next().unwrap();
    /// ```
    /// Use instead:
    /// ```no_run
    /// let [item1, item2, item3] = slice.first_chunks(n + 3).unwrap();
    /// ```
    #[clippy::version = "1.94.0"]
    pub MANUAL_GET_DISJOINT,
    complexity,
    "manually iterating over a slice to obtain a fixed number of consecutive elements can be replaced by `first_chunks`"
}

pub struct ManualGetDisjoint {
    msrv: Msrv,
}

impl ManualGetDisjoint {
    pub fn new(msrv: Msrv) -> Self {
        Self { msrv }
    }
}

impl_lint_pass!(ManualGetDisjoint => [MANUAL_GET_DISJOINT]);

impl<'tcx> LateLintPass<'tcx> for ManualGetDisjoint {
    fn check_block(&mut self, cx: &LateContext<'tcx>, block: &'tcx Block<'tcx>) {
        let stmts = block.stmts;
        let mut i = 0;
        while i < stmts.len() {
            let Some((iter_id, iter_span, slice_expr)) = iter_assignment(cx, &stmts[i]) else {
                i += 1;
                continue;
            };

            if !self.msrv.meets(cx, msrvs::FIRST_CHUNKS) {
                i += 1;
                continue;
            }

            let mut j = i + 1;
            let mut nth_arg: Option<&Expr<'tcx>> = None;
            let mut item_idents: Vec<rustc_span::Symbol> = Vec::new();

            if j < stmts.len() {
                if let Some(item) = item_from_stmt(cx, &stmts[j], iter_id) {
                    if let ItemKind::Nth(arg) = item.kind {
                        nth_arg = Some(arg);
                        item_idents.push(item.ident);
                        j += 1;
                    }
                }
            }

            while j < stmts.len() {
                let Some(item) = item_from_stmt(cx, &stmts[j], iter_id) else {
                    break;
                };
                if !matches!(item.kind, ItemKind::Next) {
                    break;
                }
                item_idents.push(item.ident);
                j += 1;
            }

            if item_idents.is_empty() {
                i += 1;
                continue;
            }

            if is_local_used(cx, stmts[j..], iter_id) {
                i = j;
                continue;
            }

            let end_span = stmts[j - 1].span;
            let span = iter_span.to(end_span);
            let mut applicability = if span_contains_comment(cx.sess().source_map(), span) {
                Applicability::MaybeIncorrect
            } else {
                Applicability::MachineApplicable
            };

            let slice_sugg = Sugg::hir_with_applicability(cx, slice_expr, "_", &mut applicability).maybe_paren();
            let target = if let Some(n_expr) = nth_arg {
                let n_sugg = Sugg::hir_with_applicability(cx, n_expr, "_", &mut applicability);
                format!("{}.first_chunks({} + {})", slice_sugg, n_sugg, item_idents.len())
            } else {
                slice_sugg.to_string()
            };

            let holder = item_idents
                .into_iter()
                .map(|sys| sym.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            span_lint_and_sugg(
                cx,
                MANUAL_GET_DISJOINT,
                span,
                "manually iterating over a slice to obtain a fixed number of consecutive elements",
                "consider using",
                format!("let [{holder}] = {target}.unwrap();"),
                applicability,
            );
            i = j;
        }
    }
}

struct Item<'tcx> {
    ident: rustc_span::Symbol,
    kind: ItemKind<'tcx>,
}

enum ItemKind<'tcx> {
    Nth(&'tcx Expr<'tcx>),
    Next,
}

fn iter_assignment<'tcx>(cx: &LateContext<'tcx>, stmt: &'tcx Stmt<'tcx>) -> Option<(HirId, Span, &'tcx Expr<'tcx>)> {
    if let StmtKind::Local(local) = stmt.kind
        && let Some(init) = local.init
        && let ExprKind::MethodCall(method_name, receiver, [arg], _) = init.kind
        && method_name.ident.name == sym::iter
        && is_slice_like(cx, cx.typeck_results().expr_ty(receiver))
    {
        Some((local.pat.hir_id, stmt.span, receiver))
    } else {
        None
    }
}

fn item_from_stmt<'tcx>(cx: &LateContext<'tcx>, stmt: &'tcx Stmt<'tcx>, iter_id: HirId) -> Option<Item<'tcx>> {
    let Some(init) = local.init else { return None };
    let Some(recv) = unwrap_receiver(init) else { return None };
    if iter_recv.res_local_id() != Some(iter_id) {
        return None;
    }
    if let StmtKind::Semi(expr) = stmt.kind
        && let ExprKind::MethodCall(method_name, receiver, [], _) = expr.kind
        && ident.name.as_str() != "__"
    {
        let kind = match method_name.ident.name {
            sym::nth => {
                if let Some(arg) = expr.args.get(0) {
                    ItemKind::Nth(arg)
                } else {
                    return None;
                }
            },
            sym::next => ItemKind::Next,
            _ => return None,
        };
        Some(Item {
            ident: method_name.ident.name,
            kind,
        })
    } else {
        None
    }
}

fn unwrap_receiver<'tcx>(expr: &'tcx Expr<'tcx>) -> Option<&'tcx Expr<'tcx>> {
    if let ExprKind::MethodCall(_, receiver, [], _) = expr.kind
        && path.ident.name == sym::unwrap
    {
        Some(receiver)
    } else {
        None
    }
}
