use super::{Draft, observe, verify};

#[test]
fn enter_retries_only_with_the_draft_still_visible() {
  let pending = || Draft::Pending("text".into());
  let mut enters = 0;
  let screens = std::iter::once(Draft::Clear)
    .chain(std::iter::repeat_n(pending(), super::POLLS + 1))
    .chain([Draft::Clear]);
  let mut screens = screens.into_iter();
  verify(
    || Ok(screens.next().unwrap()),
    || {
      enters += 1;
      Ok(())
    },
  )
  .unwrap();
  assert_eq!(enters, 2);
  for (observed, expected) in [
    (Draft::Unknown, 1),
    (pending(), 3),
    (Draft::Pending("different".into()), 1),
  ] {
    let mut states = std::iter::once(pending()).chain(std::iter::repeat(observed));
    let mut count = 0;
    assert!(
      verify(
        || Ok(states.next().unwrap()),
        || {
          count += 1;
          Ok(())
        }
      )
      .is_err()
    );
    assert_eq!(count, expected);
  }
}

#[test]
fn the_last_composer_distinguishes_a_draft_from_its_echo_in_history() {
  for (screen, prefix) in [
    ("  → Do something", "  →"),
    ("  │ ❯    │", "  │ ❯"),
    ("❯ Ask something", "❯"),
  ] {
    assert_eq!(super::composer(screen).unwrap().0, prefix);
  }
  assert!(matches!(
    observe("  │ ❯ [Pasted: 2 lines]   │", "  │ ❯", "", "hello\nworld\n"),
    Draft::Pending(_)
  ));
  for (screen, expected) in [
    (
      "› text\n  continuation",
      Draft::Pending("text\ncontinuation".into()),
    ),
    ("› text\n  continuation\n› Ask anything", Draft::Clear),
    (
      "› [Pasted Content 4 chars]",
      Draft::Pending("[Pasted Content 4 chars]".into()),
    ),
    ("› text\n› other draft", Draft::Unknown),
    ("Working…", Draft::Unknown),
  ] {
    assert!(
      observe(screen, "›", "Ask anything", "text") == expected,
      "{screen}"
    );
  }
}
