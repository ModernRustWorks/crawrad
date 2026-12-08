use super::{BLAMING_SHAPES, ci_workflow, required_check_block};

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
