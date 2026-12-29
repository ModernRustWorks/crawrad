//! A list of files is read once while it stays the same.

use super::KeptRead;

#[test]
fn a_hundred_questions_read_the_files_once() {
    let root = std::env::temp_dir().join(format!("crawrad_kept_read_{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let (one, two) = (root.join("one"), root.join("two"));
    std::fs::write(&one, "1").unwrap();
    std::fs::write(&two, "2").unwrap();
    let mut kept = KeptRead::new();
    let mut reads = 0;
    let mut ask = |files: &[&std::path::PathBuf], reads: &mut usize| {
        kept.of(files.iter().map(|f| f.to_path_buf()).collect(), |files| {
            *reads += 1;
            let text = files.iter().filter_map(|f| std::fs::read_to_string(f).ok());
            text.collect::<String>()
        })
    };
    for _ in 0..100 {
        assert_eq!(ask(&[&one, &two], &mut reads), "12");
    }
    assert_eq!(reads, 1);
    std::fs::write(&two, "changed").unwrap();
    assert_eq!(ask(&[&one, &two], &mut reads), "1changed");
    assert_eq!(ask(&[&one], &mut reads), "1");
    std::fs::remove_file(&one).unwrap();
    assert_eq!(ask(&[&one], &mut reads), "");
    assert_eq!(reads, 4);
    std::fs::remove_dir_all(root).unwrap();
}
