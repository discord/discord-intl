//! Spending a caller's [Budget] from inside the rules, which take no budget themselves.

use discord_intl_database_core::MessageValue;
use discord_intl_markdown::{tree_depth, Budget, BudgetExceeded};
use discord_intl_markdown_syntax::Syntax;
use std::cell::Cell;
use std::ptr::NonNull;

thread_local! {
    static CURRENT: Cell<Option<NonNull<Budget>>> = const { Cell::new(None) };
}

/// Runs `f` with `budget` as the budget that rules on this thread spend from, and returns its
/// result, or the budget's error when the budget ran out.
///
/// The syntax trees of `messages` are checked against the budget's maximum depth first, since the
/// rules walk them recursively.
pub(crate) fn run<T>(
    budget: &Budget,
    messages: &[&MessageValue],
    f: impl FnOnce() -> T,
) -> Result<T, BudgetExceeded> {
    for message in messages {
        budget.charge(message.raw.len() as u64)?;
        budget.check_depth(tree_depth(message.parsed.syntax()))?;
    }

    struct Restore(Option<NonNull<Budget>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            CURRENT.with(|current| current.set(self.0));
        }
    }
    let _restore = Restore(CURRENT.with(|current| current.replace(Some(NonNull::from(budget)))));

    let result = f();
    budget.check()?;
    Ok(result)
}

fn with_current<R>(f: impl FnOnce(Option<&Budget>) -> R) -> R {
    // SAFETY: The pointer is only set while `run` holds a reference to the budget, and is reset
    // before `run` returns, including when `f` unwinds.
    CURRENT.with(|current| f(current.get().map(|budget| unsafe { budget.as_ref() })))
}

/// Spends `steps` from the current budget, if there is one. Returns false when the budget is
/// exceeded, after which the rules' results are discarded, so callers can stop their work early.
pub(crate) fn charge(steps: usize) -> bool {
    with_current(|budget| budget.is_none_or(|budget| budget.charge(steps as u64).is_ok()))
}
