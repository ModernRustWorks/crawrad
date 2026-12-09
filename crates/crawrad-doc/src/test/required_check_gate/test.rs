use super::{BLAMING_SHAPES, ci_workflow, main_can_be_superseded, required_check_block};

#[test]
fn the_required_check_demands_success_and_blames_nothing() {
    let text = std::fs::read_to_string(ci_workflow()).expect("the CI workflow");
    let block = required_check_block(&text).expect("the `ok` job is in the CI workflow");

    // It has to say what green IS.
    assert!(
        block.contains("\"success\"") || block.contains("'success'"),
        "the required check never names `success`, so it cannot be demanding it:\n{block}"
    );

    // And it must not go back to naming the bad states. `abandoned` cost a
    // green gate on an untested commit; the next unknown state is free to
    // appear.
    for shape in BLAMING_SHAPES {
        assert!(
            !block.contains(shape),
            "the required check decides by naming what is wrong (`{shape}`). \
             A state nobody listed -- `abandoned`, on 08/12/2026 -- then reads \
             as green:\n{block}"
        );
    }
}

#[test]
fn the_block_ends_where_the_next_job_begins() {
    // The gate above is only worth anything if it reads the `ok` job and not
    // the whole file: a `success` written in a neighbouring job would
    // otherwise answer for it.
    let text = std::fs::read_to_string(ci_workflow()).expect("the CI workflow");
    let block = required_check_block(&text).expect("the `ok` job");
    assert!(block.contains("name: ci ok"), "{block}");
    assert!(
        !block.contains("security advisories"),
        "the block ran past the `ok` job into the next one:\n{block}"
    );
    assert!(
        !block.contains("runs-on: windows"),
        "the block ran past the `ok` job:\n{block}"
    );
}

#[test]
fn a_workflow_whose_required_check_blames_states_is_refused() {
    // Mutation, in text: the gate has to fail on the shape that was really
    // there until today.
    let broken = "jobs:\n  ok:\n    name: ci ok\n    steps:\n      - run: |\n          \
         if [ \"${{ contains(needs.*.result, 'failure') }}\" = \"true\" ]; then exit 1; fi\n\
         \n  next:\n    name: something else\n";
    let block = required_check_block(broken).expect("the `ok` job");
    assert!(
        BLAMING_SHAPES.iter().any(|s| block.contains(s)),
        "the gate would not have caught the shape that was there:\n{block}"
    );
    assert!(!block.contains("\"success\""));
    assert!(!block.contains("something else"), "{block}");
}

// ---------------------------------------------------------------------------
// Every commit that reaches `main` is answered for
// ---------------------------------------------------------------------------

#[test]
fn a_run_on_main_is_never_superseded() {
    // Two merges close together used to cancel the first one's run, and a
    // cancelled run is a FAILED required check: `main` carried red that was
    // never a broken build, and the commit in the middle was never verified
    // at all. Measured on 08/12/2026 -- runs 48148047761 and 48162857526.
    let workflow = std::fs::read_to_string(ci_workflow()).expect("the CI workflow");

    assert!(
        !main_can_be_superseded(&workflow),
        "a run on `main` can be cancelled by the next one"
    );
}

#[test]
fn the_gate_refuses_a_workflow_that_cancels_everything() {
    // Mutation, in text: the shape that was really there until today, and
    // the two ways of writing it that look safe and are not.
    for bad in [
        "name: CI
concurrency:
  group: ci-${{ github.ref }}
  cancel-in-progress: true

jobs:
",
        "name: CI
concurrency:
  group: ci
  cancel-in-progress: ${{ github.event_name == 'pull_request' || true }}

jobs:
",
    ] {
        assert!(
            main_can_be_superseded(bad),
            "the gate would have let this through:
{bad}"
        );
    }

    for good in [
        "name: CI
concurrency:
  group: ci-${{ github.ref }}
  cancel-in-progress: ${{ github.ref != 'refs/heads/main' }}

jobs:
",
        "name: CI
concurrency:
  group: ci
  cancel-in-progress: false

jobs:
",
        "name: CI
jobs:
",
    ] {
        assert!(
            !main_can_be_superseded(good),
            "the gate refused a workflow that spares main:
{good}"
        );
    }
}
