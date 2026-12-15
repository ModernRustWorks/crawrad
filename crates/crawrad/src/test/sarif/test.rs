//! Tests for SARIF 2.1.0 parsing into [`Finding`]s.

use std::path::Path;

use super::*;

#[test]
fn parses_two_runs_all_levels_locations_and_rule_fallbacks() {
    let sarif = serde_json::json!({
        "version": "2.1.0",
        "runs": [
            {
                "tool": { "driver": { "name": "company" } },
                "results": [
                    {
                        "ruleId": "no-panic",
                        "level": "error",
                        "message": { "text": "avoid panic" },
                        "locations": [{
                            "physicalLocation": {
                                "artifactLocation": { "uri": "src/main.rs" },
                                "region": { "startLine": 12 }
                            }
                        }]
                    },
                    {
                        "ruleId": "default-level",
                        "message": { "markdown": "missing level defaults to warning" },
                        "locations": [{
                            "physicalLocation": {
                                "artifactLocation": { "uri": "file:///crate/src/lib.rs" },
                                "region": { "startLine": 4 }
                            }
                        }]
                    },
                    {
                        "rule": { "id": "from-rule-obj" },
                        "level": "note",
                        "message": { "text": "informational note" },
                        "locations": [{
                            "physicalLocation": {
                                "artifactLocation": { "uri": "file:///outside/other.rs" }
                            }
                        }]
                    },
                    {
                        "ruleId": "suppressed",
                        "level": "none",
                        "message": { "text": "should be skipped" }
                    }
                ]
            },
            {
                "tool": { "driver": { "name": "company-extra" } },
                "results": [
                    {
                        "level": "warning",
                        "message": { "text": "global finding without location" }
                    }
                ]
            }
        ]
    })
    .to_string();

    let findings =
        findings_from_sarif(&sarif, "company", Path::new("/crate")).expect("valid sarif");
    assert_eq!(findings.len(), 4, "{findings:?}");

    assert_eq!(findings[0].lint, "company::no-panic");
    assert_eq!(findings[0].level, "error");
    assert_eq!(findings[0].file, "src/main.rs");
    assert_eq!(findings[0].line, 12);
    assert_eq!(findings[0].message, "avoid panic");

    assert_eq!(findings[1].lint, "company::default-level");
    assert_eq!(findings[1].level, "warning");
    assert_eq!(findings[1].file, "src/lib.rs");
    assert_eq!(findings[1].line, 4);
    assert_eq!(findings[1].message, "missing level defaults to warning");

    assert_eq!(findings[2].lint, "company::from-rule-obj");
    assert_eq!(findings[2].level, "note");
    assert_eq!(findings[2].file, "file:///outside/other.rs");
    assert_eq!(findings[2].line, 0);
    assert_eq!(findings[2].message, "informational note");

    assert_eq!(findings[3].lint, "company::finding");
    assert_eq!(findings[3].level, "warning");
    assert_eq!(findings[3].file, "");
    assert_eq!(findings[3].line, 0);
    assert_eq!(findings[3].message, "global finding without location");
}

#[test]
fn refuses_invalid_json_or_missing_runs_naming_analyzer() {
    let bad_json = findings_from_sarif("not json", "my-tool", Path::new("/crate"))
        .expect_err("must reject invalid json");
    assert!(bad_json.contains("my-tool"), "{bad_json}");

    let no_runs = findings_from_sarif(r#"{"version":"2.1.0"}"#, "my-tool", Path::new("/crate"))
        .expect_err("must reject missing runs");
    assert!(no_runs.contains("my-tool"), "{no_runs}");
}
