use clippy_config::Conf;
use clippy_utils::diagnostics::span_lint_and_sugg;
use clippy_utils::msrvs::{self, MsrvStack};
use rustc_ast::ast::{Expr, ExprKind};
use rustc_errors::Applicability;
use rustc_lint::{EarlyContext, EarlyLintPass, LintContext};
use rustc_session::impl_lint_pass;

declare_clippy_lint! {
    /// ### What it does
    /// Checks for fields in struct literals where shorthands
    /// could be used, and all non-shorthand fields in the literal
    /// are eligible for shorthand.
    ///
    /// ### Why is this bad?
    /// If the field and variable names are the same,
    /// the field name is redundant.
    ///
    /// ### Example
    /// ```no_run
    /// let bar: u8 = 123;
    ///
    /// struct Foo {
    ///     bar: u8,
    /// }
    ///
    /// let foo = Foo { bar: bar };
    /// ```
    /// the last line can be simplified to
    /// ```ignore
    /// let foo = Foo { bar };
    /// ```
    #[clippy::version = "pre 1.29.0"]
    pub REDUNDANT_FIELD_NAMES,
    style,
    "checks for fields in struct literals where shorthands could be used"
}

declare_clippy_lint! {
    /// ### What it does
    /// Checks for fields in struct literals where shorthands could be used,
    /// but other fields in the same literal cannot use shorthands.
    ///
    /// ### Why is this bad?
    /// Using shorthand for only some fields while others use
    /// `field: value` syntax creates inconsistent style within the
    /// struct literal.
    ///
    /// ### Example
    /// ```no_run
    /// # struct Foo { bar: u8, baz: u8 }
    /// let bar: u8 = 123;
    /// let val: u8 = 456;
    ///
    /// let foo = Foo { bar: bar, baz: val };
    /// ```
    /// Use instead:
    /// ```no_run
    /// # struct Foo { bar: u8, baz: u8 }
    /// let bar: u8 = 123;
    /// let val: u8 = 456;
    ///
    /// let foo = Foo { bar, baz: val };
    /// ```
    #[clippy::version = "1.86.0"]
    pub PARTIAL_REDUNDANT_FIELD_NAMES,
    pedantic,
    "checks for redundant field names in struct initialization where not all fields can use shorthand"
}

pub struct RedundantFieldNames {
    msrv: MsrvStack,
}

impl RedundantFieldNames {
    pub fn new(conf: &'static Conf) -> Self {
        Self {
            msrv: MsrvStack::new(conf.msrv),
        }
    }
}

impl_lint_pass!(RedundantFieldNames => [REDUNDANT_FIELD_NAMES, PARTIAL_REDUNDANT_FIELD_NAMES]);

impl EarlyLintPass for RedundantFieldNames {
    fn check_expr(&mut self, cx: &EarlyContext<'_>, expr: &Expr) {
        if !self.msrv.meets(msrvs::FIELD_INIT_SHORTHAND) {
            return;
        }

        if expr.span.in_external_macro(cx.sess().source_map()) {
            return;
        }
        if let ExprKind::Struct(ref se) = expr.kind {
            let mut eligible_fields = Vec::new();
            let mut has_non_shortenable = false;

            for field in &se.fields {
                if field.is_shorthand {
                    continue;
                }

                if let ExprKind::Path(None, path) = &field.expr.kind
                    && let [segment] = path.segments.as_slice()
                    && segment.args.is_none()
                    && segment.ident == field.ident
                    && field.span.eq_ctxt(field.ident.span)
                {
                    eligible_fields.push(field);
                } else {
                    has_non_shortenable = true;
                }
            }

            let lint = if has_non_shortenable {
                PARTIAL_REDUNDANT_FIELD_NAMES
            } else {
                REDUNDANT_FIELD_NAMES
            };

            for field in eligible_fields {
                span_lint_and_sugg(
                    cx,
                    lint,
                    field.span,
                    "redundant field names in struct initialization",
                    "replace it with",
                    field.ident.to_string(),
                    Applicability::MachineApplicable,
                );
            }
        }
    }

    extract_msrv_attr!();
}
