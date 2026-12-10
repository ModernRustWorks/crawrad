//! Unit tests for what the IDE says about itself.

use super::*;

const SHIPPED: About = About {
    version: "0.1.4",
    authors: "Isaque Pinheiro",
    license: "GPL-3.0-only",
    home: "https://www.isaquepinheiro.com.br/crawrad",
    edition: "2024",
};

#[test]
fn the_heading_carries_all_three_numbers_of_the_version() {
    // The splash shows major and minor, because a third number is noise on a
    // welcome screen. The About box is the opposite: it is where somebody
    // writing a bug report reads the version, so it says all of it.
    assert_eq!(SHIPPED.heading(), "CrawRAD 0.1.4");
    assert_eq!(
        About {
            version: "",
            ..SHIPPED
        }
        .heading(),
        "CrawRAD"
    );
}

#[test]
fn every_fact_is_named_and_said_in_the_order_it_is_read() {
    let facts = SHIPPED.facts();
    let names: Vec<&str> = facts.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(
        names,
        ["Copyright", "License", "Home", "Rust edition", "Platform"]
    );
    assert_eq!(facts[0].said, "© Isaque Pinheiro");
    assert_eq!(facts[2].said, "https://www.isaquepinheiro.com.br/crawrad");
    // The platform is the machine this runs on, not a string written here.
    assert!(
        facts[4].said.contains(std::env::consts::ARCH),
        "{:?}",
        facts[4]
    );
}

#[test]
fn a_fact_with_nothing_to_say_is_left_out_rather_than_shown_blank() {
    // A name with an empty value beside it reads as a defect in the IDE, and
    // a manifest without a homepage is a build that is otherwise fine.
    let bare = About {
        authors: "",
        license: "",
        home: "   ",
        ..SHIPPED
    };
    let facts = bare.facts();
    let names: Vec<&str> = facts.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["Rust edition", "Platform"]);
    assert!(facts.iter().all(|f| !f.said.trim().is_empty()));
}

#[test]
fn several_authors_are_joined_and_not_left_as_the_manifest_spells_them() {
    let many = About {
        authors: "Ada Lovelace:Grace Hopper",
        ..SHIPPED
    };
    assert_eq!(many.facts()[0].said, "© Ada Lovelace, Grace Hopper");
}
