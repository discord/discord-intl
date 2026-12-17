use discord_intl_markdown::{
    parse_intl_message, parse_intl_message_with_budget, tree_depth, Budget, BudgetExceeded,
};
use discord_intl_markdown_syntax::Syntax;
use std::time::{Duration, Instant};

const MESSAGES: &[&str] = &[
    "Hello, world!",
    "Hello, {name}! You have {count, plural, one {# message} other {# messages}}.",
    "**bold** and *italic* and ~~gone~~ and `code`",
    "[a link](https://discord.com \"title\") and ![an image](x) and $[a hook](hookName)",
    "{gender, select, male {He} female {She} other {They}} replied {time, time, short}",
    "!!{unsafe}!! and {count, selectordinal, one {#st} two {#nd} few {#rd} other {#th}}",
    "# Heading\n\nA paragraph with *emphasis*.\n\n```\ncode block\n```\n\n- not a list",
    "Setext heading\n===\n\n    indented code\n\n> quote",
    "{a, plural, one {*{b, select, x {[link](onClick)} other {`#`}}*} other {**#**}}",
    "unclosed {name and [link](x \"title and `code",
    "[a](\n{url}) {n, number, ::currency/USD} {d, date, ::yyyyMMdd}",
];

fn assert_parse_within(input: &str, blocks: bool, budget: &Budget, expected: BudgetExceeded) {
    let start = Instant::now();
    let result = parse_intl_message_with_budget(input, blocks, budget);
    assert_eq!(result.err(), Some(expected), "{input:?}");
    assert!(start.elapsed() < Duration::from_secs(2), "{input:?}");
    assert_eq!(budget.exceeded(), Some(expected));
}

#[test]
fn budgeted_parses_match_unbudgeted_parses() {
    for input in MESSAGES {
        for blocks in [false, true] {
            let budget = Budget::unlimited();
            let document = parse_intl_message_with_budget(input, blocks, &budget).unwrap();
            assert_eq!(document, parse_intl_message(input, blocks), "{input:?}");
            let used = u64::MAX - budget.remaining_steps();

            let exact = Budget::new(used, usize::MAX);
            let document = parse_intl_message_with_budget(input, blocks, &exact).unwrap();
            assert_eq!(document, parse_intl_message(input, blocks), "{input:?}");
            assert_eq!(exact.remaining_steps(), 0);

            let short = Budget::new(used - 1, usize::MAX);
            assert_parse_within(input, blocks, &short, BudgetExceeded::Steps);
        }
    }
}

#[test]
fn depth_limits_count_syntax_tree_levels() {
    for input in MESSAGES {
        for blocks in [false, true] {
            let depth = tree_depth(parse_intl_message(input, blocks).cst.syntax());
            let budget = Budget::new(u64::MAX, depth);
            assert!(parse_intl_message_with_budget(input, blocks, &budget).is_ok());
            let budget = Budget::new(u64::MAX, depth - 1);
            assert_parse_within(input, blocks, &budget, BudgetExceeded::Depth);
        }
    }
}

#[test]
fn exceeded_budgets_stay_exceeded() {
    let budget = Budget::new(10, usize::MAX);
    assert_parse_within("Hello, {name}!", false, &budget, BudgetExceeded::Steps);
    assert_eq!(budget.remaining_steps(), 0);
    assert_eq!(
        parse_intl_message_with_budget("", false, &budget).err(),
        Some(BudgetExceeded::Steps)
    );
    assert_eq!(budget.charge(0), Err(BudgetExceeded::Steps));

    let budget = Budget::new(u64::MAX, 1);
    assert_parse_within("*a*", false, &budget, BudgetExceeded::Depth);
    assert_eq!(budget.charge(1), Err(BudgetExceeded::Depth));
}

fn runaway_inputs() -> Vec<String> {
    vec![
        "[a](b (".repeat(4000),
        "[a](".repeat(4000),
        "*a* ".repeat(64000),
        format!("{}{}", "*a ".repeat(20000), " b*".repeat(20000)),
    ]
}

fn deeply_nested_inputs() -> Vec<String> {
    vec![
        format!(
            "{}x{}",
            "{n, plural, other {".repeat(100_000),
            "}}".repeat(100_000)
        ),
        "{a, select, other {".repeat(100_000),
        format!(
            "{}x{}",
            "[{a, select, other {".repeat(100_000),
            "}}](b)".repeat(100_000)
        ),
        "{n, plural, other {".repeat(2000),
        "*{a, select, other {".repeat(2000),
        "[a](b \"{c, select, other {".repeat(2000),
        "# {a, select, other {\n".repeat(2000),
        format!("{}{}", "![".repeat(20000), "](x)".repeat(20000)),
    ]
}

/// Runs `f` on a thread whose stack is much smaller than the default.
fn on_small_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn runaway_inputs_end_within_the_step_budget() {
    for input in runaway_inputs() {
        for blocks in [false, true] {
            let budget = Budget::new(5_000_000, Budget::MAX_DEPTH);
            assert_parse_within(&input, blocks, &budget, BudgetExceeded::Steps);
            assert_eq!(budget.remaining_steps(), 0);
        }
    }
}

#[test]
fn deep_nesting_ends_within_the_depth_budget() {
    for input in deeply_nested_inputs() {
        for blocks in [false, true] {
            let budget = Budget::new(u64::MAX, 100);
            assert_parse_within(&input, blocks, &budget, BudgetExceeded::Depth);
        }
    }
}

#[test]
fn depth_is_limited_to_the_maximum_depth() {
    assert_eq!(
        Budget::new(u64::MAX, usize::MAX).max_depth(),
        Budget::MAX_DEPTH
    );
    assert_eq!(Budget::unlimited().max_depth(), Budget::MAX_DEPTH);
    for input in deeply_nested_inputs() {
        let budget = Budget::unlimited();
        assert_parse_within(&input, false, &budget, BudgetExceeded::Depth);
    }
}

#[test]
fn budgeted_parses_fit_in_a_small_stack() {
    on_small_stack(|| {
        for input in runaway_inputs().iter().chain(&deeply_nested_inputs()) {
            for blocks in [false, true] {
                let budget = Budget::new(5_000_000, usize::MAX);
                assert!(parse_intl_message_with_budget(input, blocks, &budget).is_err());
            }
        }

        // The most deeply nested messages that a budget allows are parsed and dropped within the
        // same stack.
        for blocks in [false, true] {
            for nesting in 1.. {
                let input = format!(
                    "{}x{}",
                    "{n, plural, other {*".repeat(nesting),
                    "*}}".repeat(nesting)
                );
                match parse_intl_message_with_budget(&input, blocks, &Budget::unlimited()) {
                    Ok(document) => assert!(tree_depth(document.cst.syntax()) <= Budget::MAX_DEPTH),
                    Err(error) => {
                        assert_eq!(error, BudgetExceeded::Depth);
                        assert!(nesting > 1);
                        break;
                    }
                }
            }
        }
    });
}
