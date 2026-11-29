mod support;

use support::*;

fn released(s: &Sandbox, server: &Server) -> Vec<(&'static str, String)> {
    let set = zip_of(&[("cut-video/SKILL.md", &skill_card("cut-video", "Body."))]);
    let a = asset(server, "formcut-skills.zip", &set);
    let k = key(7);
    write_catalogue(s, &[product("formcut", "2.10.6", Some(a), vec![])], Some(&k));
    vec![("FORMAI_CATALOG_PUBKEY", public(&k))]
}

fn env<'a>(pairs: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
    pairs.iter().map(|(k, v)| (*k, v.as_str())).collect()
}

#[test]
fn an_unreadable_install_record_is_never_overwritten() {
    let s = Sandbox::new("records");
    let server = Server::start();
    let e = released(&s, &server);
    let records = s.path("formskills/installed.json");
    std::fs::write(&records, b"[{\"target\":").unwrap();
    let (ok, _, err) = s.run(&["install", "formcut", "cut-video", "--to", "claude"], &env(&e));
    assert!(!ok);
    assert!(err.contains("cannot be read"), "{err}");
    assert_eq!(std::fs::read(&records).unwrap(), b"[{\"target\":");
    assert!(!s.path("home/.claude/skills/cut-video").exists());
    let (ok, _, err) = s.run(&["uninstall", "cut-video", "--from", "claude"], &env(&e));
    assert!(!ok);
    assert!(err.contains("cannot be read"), "{err}");
    assert_eq!(std::fs::read(&records).unwrap(), b"[{\"target\":");
}

#[test]
fn an_unreadable_pins_file_is_never_overwritten() {
    let s = Sandbox::new("pins");
    let server = Server::start();
    let e = released(&s, &server);
    let pins = s.path("formskills/pins.json");
    std::fs::write(&pins, b"{\"formcut\":").unwrap();
    let (ok, _, err) = s.run(&["pin", "formcut", "latest"], &env(&e));
    assert!(!ok);
    assert!(err.contains("cannot be read"), "{err}");
    assert_eq!(std::fs::read(&pins).unwrap(), b"{\"formcut\":");
}

#[test]
fn installing_again_replaces_the_folder_and_leaves_nothing_beside_it() {
    let s = Sandbox::new("reinstall");
    let server = Server::start();
    let e = released(&s, &server);
    s.json(&["install", "formcut", "cut-video", "--to", "claude"], &env(&e));
    s.json(&["install", "formcut", "cut-video", "--to", "claude"], &env(&e));
    let skills = s.path("home/.claude/skills");
    let names: Vec<String> = std::fs::read_dir(&skills).unwrap().flatten().map(|d| d.file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names, vec!["cut-video".to_string()]);
    assert!(skills.join("cut-video/SKILL.md").is_file());
}

#[test]
fn fetching_a_kept_release_again_leaves_one_folder() {
    let s = Sandbox::new("refetch");
    let server = Server::start();
    let e = released(&s, &server);
    s.json(&["fetch", "formcut"], &env(&e));
    s.json(&["fetch", "formcut"], &env(&e));
    assert_eq!(server.fetched("formcut-skills.zip"), 2);
    let names: Vec<String> = std::fs::read_dir(s.path("formskills/released/formcut")).unwrap().flatten().map(|d| d.file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names, vec!["2.10.6".to_string()]);
    assert!(s.path("formskills/released/formcut/2.10.6/skills/cut-video/SKILL.md").is_file());
}

#[test]
fn reading_a_file_that_is_not_text_fails() {
    let s = Sandbox::new("binary");
    let server = Server::start();
    let set = zip_of(&[("cut-video/SKILL.md", &skill_card("cut-video", "Body.")), ("cut-video/blob.bin", "a\0b")]);
    let a = asset(&server, "formcut-skills.zip", &set);
    let k = key(7);
    write_catalogue(&s, &[product("formcut", "2.10.6", Some(a), vec![])], Some(&k));
    let e = vec![("FORMAI_CATALOG_PUBKEY", public(&k))];
    let (ok, out, err) = s.run(&["read", "formcut", "cut-video/blob.bin"], &env(&e));
    assert!(!ok, "{out}");
    assert!(err.contains("not text"), "{err}");
    s.json(&["edit", "start", "formcut", "cut-video"], &env(&e));
    let (ok, out, err) = s.run(&["edit", "read", "formcut", "cut-video", "blob.bin"], &env(&e));
    assert!(!ok, "{out}");
    assert!(err.contains("not text"), "{err}");
    s.json(&["new", "tidy-notes", "Tidies", "notes"], &[]);
    std::fs::write(s.path("formskills/edits/yours/tidy-notes/blob.bin"), b"\xff\x00\xfe").unwrap();
    let (ok, out, err) = s.run(&["edit", "read", "yours", "tidy-notes", "blob.bin"], &[]);
    assert!(!ok, "{out}");
    assert!(err.contains("not text"), "{err}");
    let (ok, out, _) = s.run(&["edit", "read", "yours", "tidy-notes", "SKILL.md"], &[]);
    assert!(ok);
    assert!(out.contains("name: tidy-notes"), "{out}");
}

#[test]
fn installing_a_skill_from_another_app_under_the_same_folder_needs_force() {
    let s = Sandbox::new("clash");
    let server = Server::start();
    let e = released(&s, &server);
    s.json(&["install", "formcut", "cut-video", "--to", "claude"], &env(&e));
    let installed = s.path("home/.claude/skills/cut-video/SKILL.md");
    let released_text = std::fs::read_to_string(&installed).unwrap();
    s.json(&["new", "cut-video", "Mine"], &[]);
    let (ok, out, err) = s.run(&["install", "yours", "cut-video", "--to", "claude"], &env(&e));
    assert!(!ok, "{out}");
    assert!(err.contains("formcut") && err.contains("with force"), "{err}");
    assert_eq!(std::fs::read_to_string(&installed).unwrap(), released_text);
    let listed = s.json(&["installed"], &env(&e));
    assert_eq!(listed["installed"][0]["origin"]["app"], "formcut");
    s.json(&["install", "yours", "cut-video", "--to", "claude", "--force"], &env(&e));
    assert_ne!(std::fs::read_to_string(&installed).unwrap(), released_text);
    let listed = s.json(&["installed"], &env(&e));
    assert_eq!(listed["installed"][0]["origin"]["app"], "yours");
}

#[test]
fn installs_run_at_the_same_time_keep_every_record() {
    let s = Sandbox::new("together");
    let server = Server::start();
    let names: Vec<String> = (0..8).map(|i| format!("skill-{i}")).collect();
    let cards: Vec<(String, String)> = names.iter().map(|n| (format!("{n}/SKILL.md"), skill_card(n, "Body."))).collect();
    let entries: Vec<(&str, &str)> = cards.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    let a = asset(&server, "formcut-skills.zip", &zip_of(&entries));
    let k = key(7);
    write_catalogue(&s, &[product("formcut", "2.10.6", Some(a), vec![])], Some(&k));
    let e = vec![("FORMAI_CATALOG_PUBKEY", public(&k))];
    s.json(&["fetch", "formcut"], &env(&e));
    for _ in 0..3 {
        let running: Vec<std::process::Child> = names
            .iter()
            .map(|n| {
                let mut c = s.command();
                for (k, v) in &e {
                    c.env(k, v);
                }
                c.args(["install", "formcut", n, "--to", "claude"]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap()
            })
            .collect();
        for mut child in running {
            assert!(child.wait().unwrap().success());
        }
    }
    let listed = s.json(&["installed"], &env(&e));
    let mut folders: Vec<String> = listed["installed"].as_array().unwrap().iter().map(|r| r["folder"].as_str().unwrap().to_string()).collect();
    folders.sort();
    assert_eq!(folders, names);
}
