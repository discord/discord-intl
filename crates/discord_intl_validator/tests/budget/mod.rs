use crate::harness;
use discord_intl_database_core::{key_symbol, FilePosition, MessageValue, SourceOffsetList};
use discord_intl_validator::{
    compare_message_values, compare_message_values_with_budget, validate_message_value,
    validate_message_value_with_budget, validate_translation_value,
    validate_translation_value_with_budget, Budget, BudgetExceeded,
};

const MESSAGES: &[&str] = &[
    "hello",
    " trailing whitespace ",
    "!!{user}!! is here, !!{other}!!",
    "{count, plural, one {# item} other {# items}}",
    "{count, plural, other {only}}",
    "{n, selectordinal, =00 {a} =00 {b {d, date, ::y}}} {x, number, percent} {",
    "{kind, select, a {**bold** [link]({url})} other {}}",
    "*emphasis* and `code` and $[hook](name)",
];

fn nested_plurals(depth: usize) -> String {
    "{count, plural, other {".repeat(depth) + &"}}".repeat(depth)
}

fn steps_used(f: impl FnOnce(&Budget)) -> u64 {
    let budget = Budget::unlimited();
    f(&budget);
    u64::MAX - budget.remaining_steps()
}

#[test]
fn budgeted_results_match_unbudgeted_results() {
    for content in MESSAGES {
        let message = harness::raw_message(content);
        let source = harness::raw_message(MESSAGES[3]);
        let budget = Budget::unlimited();
        assert_eq!(
            format!(
                "{:?}",
                validate_message_value_with_budget(&message, key_symbol("en-US"), &budget)
            ),
            format!(
                "{:?}",
                Ok::<_, BudgetExceeded>(validate_message_value(&message, key_symbol("en-US")))
            ),
            "{content:?}"
        );
        assert_eq!(
            format!(
                "{:?}",
                validate_translation_value_with_budget(&message, "en-US", &budget)
            ),
            format!(
                "{:?}",
                Ok::<_, BudgetExceeded>(validate_translation_value(&message, "en-US"))
            ),
            "{content:?}"
        );
        assert_eq!(
            format!(
                "{:?}",
                compare_message_values_with_budget(&source, &message, &budget)
            ),
            format!(
                "{:?}",
                Ok::<_, BudgetExceeded>(compare_message_values(&source, &message))
            ),
            "{content:?}"
        );
    }
}

#[test]
fn budgets_end_at_the_last_step() {
    let source = harness::raw_message(MESSAGES[3]);
    let checks: [&dyn Fn(&MessageValue, &Budget) -> Result<(), BudgetExceeded>; 3] = [
        &|message, budget| {
            validate_message_value_with_budget(message, key_symbol("en-US"), budget).map(drop)
        },
        &|message, budget| {
            validate_translation_value_with_budget(message, "en-US", budget).map(drop)
        },
        &|message, budget| compare_message_values_with_budget(&source, message, budget).map(drop),
    ];
    for content in MESSAGES {
        let message = harness::raw_message(content);
        for check in checks {
            let used = steps_used(|budget| check(&message, budget).unwrap());
            assert!(used > 0, "{content:?}");
            assert_eq!(
                check(&message, &Budget::new(used, usize::MAX)),
                Ok(()),
                "{content:?}"
            );
            assert_eq!(
                check(&message, &Budget::new(used - 1, usize::MAX)),
                Err(BudgetExceeded::Steps),
                "{content:?}"
            );
        }
    }
}

#[test]
fn nested_plurals_are_charged_for_each_level() {
    let nested = harness::raw_message(&nested_plurals(20));
    let flat_content = "{count, plural, other {x}} ".repeat(nested.raw.len() / 27);
    let flat = harness::raw_message(&flat_content);
    let steps = |message: &MessageValue| {
        steps_used(|budget| {
            validate_message_value_with_budget(message, key_symbol("en-US"), budget).unwrap();
        })
    };

    assert!(steps(&nested) >= steps(&flat) + 10 * nested.raw.len() as u64);
}

#[test]
fn checking_marker_fixes_is_charged() {
    let markers = harness::raw_message(&"!!{a}!! ".repeat(2000));
    let plain = harness::raw_message(&"{abcde} ".repeat(2000));
    let steps = |message: &MessageValue| {
        steps_used(|budget| {
            validate_message_value_with_budget(message, key_symbol("en-US"), budget).unwrap();
        })
    };

    assert!(steps(&markers) >= steps(&plain) + markers.raw.len() as u64);
}

#[test]
fn messages_deeper_than_the_budget_are_not_checked() {
    let deep = harness::raw_message(&nested_plurals(100));
    let shallow = harness::raw_message(&nested_plurals(2));

    assert_eq!(
        validate_message_value_with_budget(&deep, key_symbol("en-US"), &Budget::new(u64::MAX, 64))
            .map(drop),
        Err(BudgetExceeded::Depth)
    );
    assert_eq!(
        validate_translation_value_with_budget(&deep, "en-US", &Budget::new(u64::MAX, 64))
            .map(drop),
        Err(BudgetExceeded::Depth)
    );
    assert_eq!(
        compare_message_values_with_budget(&shallow, &deep, &Budget::new(u64::MAX, 64)).map(drop),
        Err(BudgetExceeded::Depth)
    );
    assert!(validate_message_value_with_budget(
        &shallow,
        key_symbol("en-US"),
        &Budget::new(u64::MAX, 64)
    )
    .is_ok());
}

#[test]
fn exceeded_budgets_stay_exceeded() {
    let message = harness::raw_message(MESSAGES[2]);
    let budget = Budget::new(10, usize::MAX);

    assert_eq!(
        validate_message_value_with_budget(&message, key_symbol("en-US"), &budget).map(drop),
        Err(BudgetExceeded::Steps)
    );
    assert_eq!(
        compare_message_values_with_budget(&message, &message, &budget).map(drop),
        Err(BudgetExceeded::Steps)
    );
}

#[test]
fn budgeted_checks_fit_in_a_small_stack() {
    let check = || {
        let source = harness::raw_message(MESSAGES[3]);
        let runaway = [
            "{count, plural, other {".repeat(100_000),
            format!("{}{}", "![".repeat(20000), "](x)".repeat(20000)),
        ];
        for content in &runaway {
            let budget = Budget::new(5_000_000, usize::MAX);
            let message = MessageValue::from_raw_with_budget(
                content,
                FilePosition::fake_default(),
                SourceOffsetList::default(),
                &budget,
            );
            assert_eq!(message.err(), Some(BudgetExceeded::Depth));
        }

        // The most deeply nested messages that a budget allows are created, checked and dropped
        // within the same stack.
        for nesting in 1.. {
            let content = format!(
                "{}x{}",
                "{count, plural, other {*".repeat(nesting),
                "*}}".repeat(nesting)
            );
            let budget = Budget::unlimited();
            let Ok(message) = MessageValue::from_raw_with_budget(
                &content,
                FilePosition::fake_default(),
                SourceOffsetList::default(),
                &budget,
            ) else {
                assert!(nesting > 1);
                break;
            };
            validate_message_value_with_budget(&message, key_symbol("en-US"), &budget).unwrap();
            validate_translation_value_with_budget(&message, "en-US", &budget).unwrap();
            compare_message_values_with_budget(&source, &message, &budget).unwrap();
            compare_message_values_with_budget(&message, &message, &budget).unwrap();
        }
    };
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(check)
        .unwrap()
        .join()
        .unwrap();
}
