// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use file_version::Versions;

use crate::{read, spelled, Build, Builds, DHash, Declared, Float, Layout, Spell, Table, Text, TextureName, Written};

#[test]
fn a_layout_drops_its_zero_counts_however_it_is_made() {
    assert_eq!(Layout::new([17970, 0, 0, 312]).unwrap().counts(), [17970, 312]);
    assert_eq!("0-17970-0-312".parse::<Layout>(), Ok(Layout::new([17970, 312]).unwrap()));
    assert_eq!(Layout::new([17970, 0, 312]).unwrap().to_string(), "17970-312");
    assert_eq!(Layout::new([0, 0]), None);
}

#[test]
fn a_layout_reads_only_plain_decimal_counts() {
    for text in ["", "0", "0-0", "1--2", "01-2", "+1", "1-2-", "4294967296", "1 -2"] {
        assert!(text.parse::<Layout>().is_err(), "{text}");
    }
}

#[test]
fn a_texture_name_a_build_and_a_dhash_read_only_lowercase_hex_of_their_width_and_spell_padded() {
    assert_eq!(TextureName::new(0xab).to_string(), "000000ab");
    assert_eq!(Build::new(0xab).to_string(), "00000000000000ab");
    assert_eq!("000000ab".parse(), Ok(TextureName::new(0xab)));
    for text in ["000000AB", "ab", "0000000ab", "0000000g"] {
        assert!(text.parse::<TextureName>().is_err(), "{text}");
    }
    assert_eq!("ab".parse(), Ok(Build::new(0xab)));
    for text in ["00000000000000AB", "", "00000000000000000", "-ab"] {
        assert!(text.parse::<Build>().is_err(), "{text}");
    }
    assert_eq!((DHash::new(0xab).to_string(), "8cb4796369a42c84".parse::<DHash>().map(DHash::get)), (String::from("00000000000000ab"), Ok(0x8cb4_7963_69a4_2c84)));
    for text in ["8CB4796369A42C84", "ab", "+cb4796369a42c84"] {
        assert!(text.parse::<DHash>().is_err(), "{text}");
    }
}

#[test]
fn a_float_spells_as_the_shortest_toml_that_reads_back() {
    let spelled: Vec<String> = [1.0, 0.1, 1e21, 1e-7, -0.0, f64::INFINITY].iter().map(|&x| Float::new(x).to_string()).collect();
    assert_eq!(spelled, ["1.0", "0.1", "1e21", "1e-7", "-0.0", "inf"]);
}

#[test]
fn an_asset_path_is_a_rooted_package_path_and_is_one_asset_whatever_its_case() {
    let path: crate::AssetPath = "/Game/Aki/T_Skin_D".parse().unwrap();
    let other = crate::AssetPath::new("/game/aki/t_skin_d").unwrap();
    let hashed = |p: &crate::AssetPath| std::collections::HashSet::from([p.clone()]);
    assert!(path == other && path.cmp(&other).is_eq() && hashed(&path).contains(&other) && path.to_string() == "/Game/Aki/T_Skin_D");
    for refused in ["", "/", "Game/T_X", "/Game/T_X.T_X", "/Game/", r"\Game\T_X", "/Game/\"T\""] {
        assert!(crate::AssetPath::new(refused).is_none(), "{refused}");
    }
}

#[test]
fn a_name_key_is_frozen_folds_an_assets_case_and_reads_only_its_sixteen_hex_digits() {
    let path = crate::AssetPath::new("/Game/Aki/T_Skin_D").unwrap();
    assert_eq!(crate::NameKey::of("crystal hair").to_string(), "b359390ba1877c44");
    assert_eq!((path.key(), crate::AssetPath::new("/game/aki/t_skin_d").unwrap().key()), (crate::NameKey::of("/game/aki/t_skin_d"), crate::NameKey::of("/game/aki/t_skin_d")));
    assert_ne!(crate::NameKey::of("/Game/Aki/T_Skin_D"), path.key());
    let long = format!("/Game/{}", "Aki/".repeat(70));
    assert_eq!([crate::NameKey::of_lowered(&["/", "Game", "/", "Aki/T_Skin_D"]), crate::NameKey::of_lowered(&[&long]), crate::NameKey::under(&["/", "Game", "/", "AKI/"]).of("T_Skin_D")], [path.key(), crate::NameKey::of(&long.to_lowercase()), path.key()]);
    assert_eq!(crate::NameKey::of("crystal hair").to_string().parse(), Ok(crate::NameKey::of("crystal hair")));
    for refused in ["", "0123456789abcde", "0123456789abcdef0", "0123456789ABCDEF", "0123456789abcdeg"] {
        assert!(refused.parse::<crate::NameKey>().is_err(), "{refused}");
    }
    let key: crate::NameKey = "00000000000000ab".parse().unwrap();
    assert_eq!(spelled(&Keyed(Some(key)), None).lines().last(), Some("key = \"00000000000000ab\""));
    assert_eq!(read::<Keyed>("version = 1\nkey = \"00000000000000ab\"\n", None).value, Keyed(Some(key)));
    assert!(read::<Keyed>("version = 1\nkey = \"ab\"\n", None).faults.iter().any(|f| f.what.contains("a name key")));
}

#[derive(Debug, Default, PartialEq)]
struct Keyed(Option<crate::NameKey>);

impl Table for Keyed {
    const DECLARED: Declared = Declared { file: "keyed.toml", versions: Versions::new(1, 1), game: false };

    fn read(text: &Text<'_>) -> Keyed {
        Keyed(text.root().get::<crate::NameKey>("key").unwrap_or_else(|fault| {
            text.fault(fault);
            None
        }))
    }
}

impl Written for Keyed {
    const HEAD: &'static str = "Keyed.";

    fn spell(&self, spell: &mut Spell) {
        if let Some(key) = &self.0 {
            spell.value("key", key);
        }
    }
}

#[test]
fn an_asset_lies_under_a_folder_whatever_their_case_and_never_under_a_folder_its_name_only_begins() {
    let path = crate::AssetPath::new("/Game/Aki/Role/T_Hair").unwrap();
    assert_eq!((path.under("/game/aki/"), path.under("/GAME/AKI")), (Some("Role/T_Hair"), Some("Role/T_Hair")));
    assert_eq!((path.under("/Game/Ak"), path.under("/Game/Aki/Role/T_Hair"), path.under("/Game/Aki/Role/T_Hair/Deeper")), (None, None, None));
}

#[test]
fn a_register_is_t_and_its_number_as_a_number_is_spelled() {
    assert_eq!([crate::register("t5"), crate::register("t0"), crate::register("t10")], [Some(5), Some(0), Some(10)]);
    for unspelled in ["t", "matcap", "t5a", "t05", "t+5", "r5"] {
        assert_eq!(crate::register(unspelled), None, "{unspelled}");
    }
}

#[derive(Debug, Default, PartialEq)]
struct Held(Option<Builds>);

impl Table for Held {
    const DECLARED: Declared = Declared { file: "held.toml", versions: Versions::new(1, 1), game: false };

    fn read(text: &Text<'_>) -> Held {
        Held(text.root().get::<Builds>("on").unwrap_or_else(|fault| {
            text.fault(fault);
            None
        }))
    }
}

impl Written for Held {
    const HEAD: &'static str = "Held.";

    fn spell(&self, spell: &mut Spell) {
        if let Some(builds) = &self.0 {
            spell.value("on", builds);
        }
    }
}

#[test]
fn builds_are_each_once_and_ascending_one_spelled_as_a_build_and_several_as_their_list() {
    let (one, two, three) = (Build::new(1), Build::new(2), Build::new(3));
    assert_eq!(Builds::new([two, one, two]).unwrap().get(), [one, two]);
    assert_eq!(Builds::new([]), None);
    assert!(Builds::new([one, three]) < Builds::new([two]) && Builds::new([one]) < Builds::new([one, two]));
    let line = |held: &[Build]| spelled(&Held(Builds::new(held.iter().copied())), None).lines().last().unwrap().to_string();
    assert_eq!((line(&[one]), line(&[two, one])), (String::from("on = \"0000000000000001\""), String::from("on = [\"0000000000000001\", \"0000000000000002\"]")));
    let stated = |on: &str| read::<Held>(&format!("version = 1\non = {on}\n"), None);
    for (on, held) in [("\"1\"", vec![one]), ("[\"2\", \"1\", \"2\"]", vec![one, two]), ("[\"3\"]", vec![three])] {
        assert_eq!((stated(on).value, stated(on).faults.len()), (Held(Builds::new(held)), 0), "{on}");
    }
    for on in ["[]", "[\"1\", \"x\"]", "\"x\"", "1"] {
        assert!(stated(on).value == Held(None) && stated(on).faults.iter().any(|f| f.what.contains("or a list of builds")), "{on}: {:?}", stated(on).faults);
    }
}

#[test]
fn rows_alike_but_for_their_build_are_stated_once_where_the_first_stood_and_each_build_gets_its_row_back() {
    let (one, two) = (Build::new(1), Build::new(2));
    let rows = [("a", 0, Some(two)), ("unrecorded", 0, None), ("b", 1, Some(one)), ("a twice", 0, Some(two)), ("a", 0, Some(one)), ("a twice", 0, Some(one)), ("unrecorded", 0, None)];
    let once = Builds::once(rows);
    assert_eq!(once, [("a", Builds::new([one, two])), ("unrecorded", None), ("b", Builds::new([one])), ("a twice", Builds::new([one, two])), ("unrecorded", None)]);
    let mut back = Vec::new();
    for (row, builds) in once.iter().filter_map(|(row, builds)| Some((*row, builds.as_ref()?))) {
        builds.each((row, 0), &mut back, |row, build| row.1 = build.get());
    }
    assert_eq!(back, [("a", 1), ("a", 2), ("b", 1), ("a twice", 1), ("a twice", 2)]);
}

#[test]
fn a_tier_is_numbered_from_one_up_by_its_resolution() {
    assert_eq!([crate::Tier::Sd, crate::Tier::Hd, crate::Tier::Uhd].map(crate::Tier::number), [1, 2, 3]);
}
