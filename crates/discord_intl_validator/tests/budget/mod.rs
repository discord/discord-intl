use crate::harness;
use discord_intl_database_core::{key_symbol, MessageValue};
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
    let nested = harness::raw_message(&nested_plurals(300));
    let flat_content = "{count, plural, other {x}} ".repeat(nested.raw.len() / 27);
    let flat = harness::raw_message(&flat_content);
    let budget = |message: &MessageValue| Budget::new(100 * message.raw.len() as u64, usize::MAX);

    assert!(validate_message_value_with_budget(&flat, key_symbol("en-US"), &budget(&flat)).is_ok());
    assert_eq!(
        validate_message_value_with_budget(&nested, key_symbol("en-US"), &budget(&nested))
            .map(drop),
        Err(BudgetExceeded::Steps)
    );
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
