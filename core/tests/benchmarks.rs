mod support;

use formportal_core::benchmarks::{benchmarks, bundled, parse, Origin, State, KEPT_FILE, SCORES_PAGE, SCORES_PATH};
use formportal_core::links::may_open;
use formportal_core::site::SITE_ENV;
use serde_json::{json, Value};
use support::*;

const NEXT: &str = "2999.12.30";

fn axis(pct: f64, rank: Value) -> Value {
    json!({ "pct": pct, "full": 65, "partial": 13, "none": 0, "untested": 0, "total": 78, "starred": 0, "rank": rank, "of": 5 })
}

fn grade(version: &str, comparable: bool) -> Value {
    json!({ "version": version, "date": "2026-12-29", "release": NEXT, "methodology": "1.3", "comparable": comparable, "parity": axis(91.7, json!(1)), "beyond": axis(87.5, Value::Null) })
}

fn scores() -> Value {
    json!({
        "format": "formai-scores", "format_version": 1, "release": NEXT, "methodology": "1.3", "built": "2026-12-30",
        "apps": [
            { "id": "formcad", "name": "FormCAD", "against": "SOLIDWORKS", "page": "https://formai.tools/benchmarks/formcad/", "current": grade("1.4.0", true),
              "history": [grade("0.85.2", true), grade("0.68.0", false)],
              "rivals": [{ "id": "freecad", "name": "FreeCAD", "version": "26.3", "parity": { "pct": 76.3, "rank": 3 }, "beyond": { "pct": 52.5, "rank": null } }] },
            { "id": "formportal", "name": "FormPortal", "against": null, "page": "https://formai.tools/benchmarks/formportal/", "current": { "version": "0.90.0", "date": "2026-12-29", "release": NEXT, "methodology": "1.3", "comparable": true, "parity": axis(80.0, json!(2)), "beyond": null } }
        ]
    })
}

#[test]
fn the_bundled_scores_are_whole_and_every_page_may_open() {
    let own = bundled();
    assert!(own.apps.len() >= 40, "{}", own.apps.len());
    for app in &own.apps {
        assert!(app.page.starts_with(SCORES_PAGE) && may_open(&app.page), "{}", app.page);
        assert!(app.current.parity.is_some(), "{} has no Parity", app.id);
        assert!(app.history.len() <= 2, "{}", app.id);
        assert!(app.history.iter().all(|h| h.version != app.current.version), "{}", app.id);
    }
    assert!(own.apps.iter().any(|a| a.id == "formai") && own.apps.iter().all(|a| a.id != "formportal"));
}

#[test]
fn a_file_in_the_contracts_shape_is_read_whole() {
    let read = parse(&scores()).unwrap();
    assert_eq!(read.apps[0].against.as_deref(), Some("SOLIDWORKS"));
    assert_eq!(read.apps[0].history.iter().map(|h| (h.version.as_str(), h.comparable)).collect::<Vec<_>>(), [("0.85.2", true), ("0.68.0", false)]);
    assert_eq!(read.apps[0].rivals[0].beyond.as_ref().unwrap().rank, None);
    assert_eq!((read.apps[1].id.as_str(), &read.apps[1].against, &read.apps[1].current.beyond), ("formai", &None, &None));
}

#[test]
fn anything_out_of_shape_is_refused_whole() {
    let broken: [(&str, Value); 17] = [
        ("/apps/0/page", json!("https://formai.tools/benchmarks/../")),
        ("/format", json!("formai-parity")),
        ("/format_version", json!(2)),
        ("/release", json!("tomorrow")),
        ("/built", json!("30 December")),
        ("/apps", json!([])),
        ("/apps/0/id", json!("../formcad")),
        ("/apps/0/id", json!("formportal")),
        ("/apps/0/name", json!("Form\u{7}CAD")),
        ("/apps/0/page", json!("https://formai.tools.example.com/benchmarks/formcad/")),
        ("/apps/0/page", json!("https://formai.tools/benchmarks/../download/")),
        ("/apps/0/current/parity/pct", json!(191.7)),
        ("/apps/0/current/parity/rank", json!(6)),
        ("/apps/0/current/parity/full", json!(66)),
        ("/apps/0/current/date", json!("2026-13-01")),
        ("/apps/0/history/0/version", json!("")),
        ("/apps/0/rivals/0/parity/pct", json!("76.3")),
    ];
    for (at, wrong) in broken {
        let mut body = scores();
        *body.pointer_mut(at).unwrap() = wrong.clone();
        assert!(parse(&body).is_err(), "{at} as {wrong} was read");
    }
    for body in [Value::Null, json!([]), json!("formai-scores")] {
        assert!(parse(&body).is_err());
    }
}

#[test]
fn the_site_is_asked_only_when_told_to_and_its_answer_is_kept() {
    let _env = env_lock();
    let server = Server::start();
    let root = Scratch::new("benchmarks-kept");
    std::env::set_var(SITE_ENV, &server.base);
    server.put(SCORES_PATH, scores().to_string());

    let first = benchmarks(root.path(), false, false);
    assert_eq!((first.source, first.state, first.checked, server.hits_of(SCORES_PATH)), (Origin::Bundled, State::Kept, 0, 0));

    let read = benchmarks(root.path(), true, false);
    assert_eq!((read.source, read.state, read.scores.release.as_str()), (Origin::Site, State::Current, NEXT));
    assert!(read.checked > 0);

    let again = benchmarks(root.path(), true, false);
    assert_eq!((again.state, server.hits_of(SCORES_PATH)), (State::Current, 1));
    benchmarks(root.path(), true, true);
    assert_eq!(server.hits_of(SCORES_PATH), 2);

    server.put(SCORES_PATH, "<!doctype html>");
    let page = benchmarks(root.path(), true, true);
    assert_eq!((page.source, page.state, page.checked >= read.checked), (Origin::Site, State::Unreadable, true));
    assert_eq!(page.scores, read.scores);
    let hits = server.hits_of(SCORES_PATH);
    assert_eq!((benchmarks(root.path(), true, false).state, server.hits_of(SCORES_PATH)), (State::Unreadable, hits));

    std::env::set_var(SITE_ENV, "http://127.0.0.1:9");
    let away = benchmarks(root.path(), true, true);
    assert_eq!((away.state, &away.scores), (State::Unreachable, &read.scores));
    std::env::set_var(SITE_ENV, "off");
    assert_eq!(benchmarks(root.path(), true, true).state, State::Off);

    std::fs::write(root.path().join("catalog").join(KEPT_FILE), "{\"format\":\"formportal-scores\",\"checked\":5,\"scores\":{}}").unwrap();
    let spoiled = benchmarks(root.path(), false, false);
    assert_eq!((spoiled.source, spoiled.checked), (Origin::Bundled, 0));
    std::env::remove_var(SITE_ENV);
}

#[test]
fn an_older_answer_never_replaces_the_scores_formportal_was_built_with() {
    let _env = env_lock();
    let server = Server::start();
    let root = Scratch::new("benchmarks-older");
    std::env::set_var(SITE_ENV, &server.base);
    let mut old = scores();
    old["release"] = json!("2020.1.1");
    server.put(SCORES_PATH, old.to_string());
    let view = benchmarks(root.path(), true, false);
    assert_eq!((view.source, view.state), (Origin::Bundled, State::Current));
    assert_eq!(view.scores, *bundled());
    std::env::remove_var(SITE_ENV);
}
