use clippy_utils::diagnostics::span_lint;
use clippy_utils::res::{MaybeDef, MaybeTypeckRes};
use rustc_hir as hir;
use rustc_lint::LateContext;
use rustc_span::sym;

use super::ITER_POSITION_UNWRAP;

/// `recv` is the `.position(pred)` call expression (the receiver of `.unwrap()`).
pub(super) fn check(cx: &LateContext<'_>, expr: &hir::Expr<'_>, recv: &hir::Expr<'_>) {
    // Verify `.position()` resolves to the Iterator trait method, not an arbitrary `.position()`
    if cx.ty_based_def(recv).opt_parent(cx).is_diag_item(cx, sym::Iterator) {
        span_lint(
            cx,
            ITER_POSITION_UNWRAP,
            expr.span,
            "called `.position(..).unwrap()` on an iterator; this panics if the element is not found",
        );
    }
}
