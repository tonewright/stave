// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn a_path_that_leaves_its_folder_on_any_os_is_refused_by_why() {
    let cases = [
        (r"\\host\share\x.hlsl", Refused::Rooted),
        ("a.hlsl:stream", Refused::Colon),
        ("a/../../x", Refused::Climbs),
        ("a/com1.hlsl", Refused::Device),
        ("Bunny/a.ini ", Refused::Trailing),
        ("Bunny/a?.dds", Refused::Forbidden),
        ("Bunny/a\n.dds", Refused::Forbidden),
        ("./", Refused::Nothing),
    ];
    for (name, why) in cases {
        assert_eq!(inside(name), Err(why), "{name}");
    }
}

#[test]
fn a_path_that_stays_inside_is_folded_to_its_names() {
    assert_eq!(inside(r"Shaders\Materials/../Shared/./Human.hlsl"), Ok("Shaders/Shared/Human.hlsl".to_string()));
    assert_eq!(inside("Bunny/..name/COM10.ini"), Ok("Bunny/..name/COM10.ini".to_string()));
}

#[test]
fn a_path_from_a_mods_folder_climbs_beside_it_but_never_off_its_drive() {
    for good in ["../Textures/a b.dds", r"..\..\Shared\Body.dds", "Textures/COM10.dds", ""] {
        assert_eq!(local(good), Ok(good), "{good}");
    }
    let cases = [("/a.dds", Refused::Rooted), ("//host/share/a.dds", Refused::Rooted), (r"\\?\C:\a.dds", Refused::Rooted), ("C:/a.dds", Refused::Colon), ("C:a.dds", Refused::Colon), ("a.dds:s", Refused::Colon), ("Textures/aux.dds", Refused::Device)];
    for (spelled, why) in cases {
        assert_eq!(local(spelled), Err(why), "{spelled}");
    }
}

#[test]
fn a_name_read_as_written_is_refused_at_any_climb() {
    assert_eq!(plain("Bunny Set/../secret.txt"), Err(Refused::Climbs));
    assert_eq!(plain(r"./Bunny\Body.dds"), Ok("Bunny/Body.dds".to_string()));
}

#[test]
fn a_key_is_one_name_or_refused() {
    for good in ["main", "main 2", "Body..Hair", "\u{5934}\u{53d1}"] {
        assert_eq!(name(good), Ok(good), "{good}");
    }
    let cases = [("", Refused::Nothing), (".", Refused::Nothing), ("..", Refused::Climbs), ("a/b", Refused::Forbidden), (r"a\b", Refused::Forbidden), ("a:b", Refused::Colon), ("con", Refused::Device), ("a.", Refused::Trailing), ("a?", Refused::Forbidden)];
    for (key, why) in cases {
        assert_eq!(name(key), Err(why), "{key:?}");
    }
}

#[test]
fn a_name_longer_than_any_os_takes_is_refused() {
    assert_eq!(plain(&"a".repeat(LONGEST_NAME)).map(|name| name.len()), Ok(LONGEST_NAME));
    assert_eq!(plain(&format!("Bunny/{}", "a".repeat(LONGEST_NAME + 1))), Err(Refused::LongName));
}

#[test]
fn names_one_place_on_some_os_clash() {
    assert_eq!(clash(["Bunny/Body.dds", "bunny/ſ.dds", "BUNNY/s.DDS"]), Some(Clash::Twins("bunny/ſ.dds".to_string(), "BUNNY/s.DDS".to_string())));
    assert_eq!(clash(["\u{e9}.dds", "e\u{301}.dds"]), Some(Clash::Twins("\u{e9}.dds".to_string(), "e\u{301}.dds".to_string())));
    assert_eq!(clash(["Tex", "a/tex/b/c.dds"]), None);
    assert_eq!(clash(["A/Tex", "a/tex/b/c.dds"]), Some(Clash::FileAndFolder("A/Tex".to_string())));
    assert_eq!(clash(["Bunny/Body.dds", "Bunny/Body2.dds"]), None);
}
