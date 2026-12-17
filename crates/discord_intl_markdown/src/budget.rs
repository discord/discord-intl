use std::cell::Cell;
use std::fmt;

/// The limit of a [Budget] that ran out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BudgetExceeded {
    /// The work needed more steps than the budget had left.
    Steps,
    /// The message nests deeper than the budget's maximum depth.
    Depth,
}

impl fmt::Display for BudgetExceeded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BudgetExceeded::Steps => f.write_str("step budget exceeded"),
            BudgetExceeded::Depth => f.write_str("depth budget exceeded"),
        }
    }
}

impl std::error::Error for BudgetExceeded {}

/// A limit on the work done for a message, shared by every budgeted function it is passed to.
///
/// Steps are deterministic units of work: one per byte the parser reads and a fixed number per
/// token, including text it reads again after backtracking, and one per item moved or compared by
/// work that grows faster than the size of the message. Each budgeted call spends steps from the
/// same budget, so one budget can cover a single call or all of the work for a message.
///
/// The maximum depth bounds how deeply a message may nest, counted in levels of the syntax tree,
/// which keeps recursive processing of the message within a bounded amount of stack. It is at most
/// [Budget::MAX_DEPTH], so that parsing, checking and dropping a message fit in a small thread
/// stack whatever depth the caller asks for. Nodes that the parser builds and then discards while
/// recovering from syntax that fails to parse count as well, so a message can need a few more
/// levels than its finished tree has.
///
/// Once a limit is exceeded, the budget stays exceeded and every later budgeted call returns the
/// same error.
#[derive(Debug)]
pub struct Budget {
    remaining: Cell<u64>,
    max_depth: usize,
    exceeded: Cell<Option<BudgetExceeded>>,
}

impl Budget {
    /// The deepest nesting any budget allows, in levels of the syntax tree. Real messages nest far
    /// less deeply, and this bound keeps the recursion of a budgeted parse well within a small
    /// thread stack, even in unoptimized builds.
    pub const MAX_DEPTH: usize = 128;

    /// Creates a budget of `steps`, allowing nesting up to `max_depth` levels or
    /// [Budget::MAX_DEPTH], whichever is less.
    pub fn new(steps: u64, max_depth: usize) -> Self {
        Self {
            remaining: Cell::new(steps),
            max_depth: max_depth.min(Self::MAX_DEPTH),
            exceeded: Cell::new(None),
        }
    }

    /// A budget with no step limit, allowing nesting up to [Budget::MAX_DEPTH]. For messages within
    /// that depth, it matches the functions that take no budget.
    pub fn unlimited() -> Self {
        Self::new(u64::MAX, usize::MAX)
    }

    pub fn remaining_steps(&self) -> u64 {
        self.remaining.get()
    }

    pub fn max_depth(&self) -> usize {
        self.max_depth
    }

    pub fn exceeded(&self) -> Option<BudgetExceeded> {
        self.exceeded.get()
    }

    /// Returns the error of a limit that was already exceeded.
    pub fn check(&self) -> Result<(), BudgetExceeded> {
        match self.exceeded.get() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    /// Spends `steps` from the budget, or marks it exceeded when fewer steps remain.
    pub fn charge(&self, steps: u64) -> Result<(), BudgetExceeded> {
        self.check()?;
        match self.remaining.get().checked_sub(steps) {
            Some(remaining) => {
                self.remaining.set(remaining);
                Ok(())
            }
            None => self.fail(BudgetExceeded::Steps),
        }
    }

    /// Marks the budget exceeded when `depth` is more than its maximum depth.
    pub fn check_depth(&self, depth: usize) -> Result<(), BudgetExceeded> {
        self.check()?;
        if depth > self.max_depth {
            return self.fail(BudgetExceeded::Depth);
        }
        Ok(())
    }

    fn fail(&self, error: BudgetExceeded) -> Result<(), BudgetExceeded> {
        if error == BudgetExceeded::Steps {
            self.remaining.set(0);
        }
        self.exceeded.set(Some(error));
        Err(error)
    }

    pub(crate) fn fuel(&self) -> Fuel {
        Fuel {
            remaining: self.remaining.get(),
            max_depth: self.max_depth,
            exceeded: self.exceeded.get(),
        }
    }

    /// Records the work of `fuel`, taken from this budget with [Budget::fuel].
    pub(crate) fn settle(&self, fuel: Fuel) -> Result<(), BudgetExceeded> {
        self.remaining.set(fuel.remaining);
        match fuel.exceeded {
            Some(error) => self.fail(error),
            None => Ok(()),
        }
    }
}

/// The parser's own copy of a [Budget], so that the parser does not borrow it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fuel {
    remaining: u64,
    max_depth: usize,
    exceeded: Option<BudgetExceeded>,
}

impl Fuel {
    /// Fuel for the functions that take no budget, which have no depth limit either.
    pub(crate) fn unlimited() -> Self {
        Self {
            remaining: u64::MAX,
            max_depth: usize::MAX,
            exceeded: None,
        }
    }

    pub(crate) fn is_exceeded(&self) -> bool {
        self.exceeded.is_some()
    }

    /// Spends `steps`, returning false when the budget is or becomes exceeded.
    #[inline]
    pub(crate) fn charge(&mut self, steps: u64) -> bool {
        if self.exceeded.is_some() {
            return false;
        }
        match self.remaining.checked_sub(steps) {
            Some(remaining) => {
                self.remaining = remaining;
                true
            }
            None => {
                self.remaining = 0;
                self.exceeded = Some(BudgetExceeded::Steps);
                false
            }
        }
    }

    /// Returns false when `depth` is more than the maximum depth, marking the budget exceeded.
    pub(crate) fn check_depth(&mut self, depth: usize) -> bool {
        if self.exceeded.is_some() {
            return false;
        }
        if depth > self.max_depth {
            self.exceeded = Some(BudgetExceeded::Depth);
            return false;
        }
        true
    }
}
