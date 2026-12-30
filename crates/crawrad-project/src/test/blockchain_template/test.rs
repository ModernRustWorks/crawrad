use super::*;

#[test]
fn the_answer_is_how_much_work_a_block_takes() {
    for (answer, bits) in [("light", 12), ("normal", 16), ("heavy", 19)] {
        let answers = Answers::from([("work".to_string(), answer.to_string())]);
        let example = blockchain(&answers);
        let line = format!("pub const WORK: u32 = {bits};");
        let found = example.sources.iter().filter(|(_, s)| s.contains(&line));
        assert_eq!(found.count(), 1, "{answer}");
    }
}
