// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use stave_doc::{quote, Id, Shape, Tree};

use crate::{Error, File, Kind};

/// One list in a profile. Preset names match exactly and groups count from zero in the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberList<'a> {
    Drawn,
    Preset(&'a str),
    Group(usize),
}

impl MemberList<'_> {
    fn list(self, t: &Tree<'_>) -> Result<Id, Error> {
        let get = |parent, key| t.get(parent, key).ok_or(Error::Field(parent));
        let root = t.root();
        let (table, key) = match self {
            Self::Drawn => (get(root, "drawn")?, "selected"),
            Self::Preset(name) => {
                let presets = get(root, "preset")?;
                if !t.is_table(presets) {
                    return Err(Error::Field(presets));
                }
                (get(presets, name)?, "selected")
            }
            Self::Group(index) => {
                let groups = get(root, "group")?;
                let groups = crate::array(t, groups).ok_or(Error::Field(groups))?;
                if let Some(bad) = t.children(groups).find(|&at| !t.is_table(at)) {
                    return Err(Error::Field(bad));
                }
                (t.children(groups).nth(index).ok_or(Error::Field(groups))?, "mods")
            }
        };
        let list = get(table, key)?;
        crate::array(t, list).ok_or(Error::Field(list))
    }

    fn member(self, t: &Tree<'_>, name: &str) -> Result<Id, Error> {
        let list = self.list(t)?;
        let mut found = None;
        let mut seen = BTreeSet::new();
        for row in t.children(list) {
            let at = t.get(row, "id").ok_or(Error::Field(row))?;
            let id = t.string(at).filter(|s| !s.is_empty()).ok_or(Error::Field(at))?;
            if id == name {
                found = Some(row);
            }
            if !seen.insert(id) {
                return Err(Error::Field(at));
            }
            if let Some(bad) = t.get(row, "was").filter(|&v| t.shape(v) != Shape::String) {
                return Err(Error::Field(bad));
            }
        }
        found.ok_or(Error::Field(list))
    }
}

impl File<'_> {
    /// Set only `was` for one exact member ID. Refuses a missing target, bad rows, repeated IDs
    /// and non-string locations. Leaves the serial and the meaning of the path to the host.
    ///
    /// ```
    /// use stave_records::{File, Kind, MemberList};
    /// let file = File::read(Kind::Profile, "[drawn]\nselected=[{id='a',was='old'}]").unwrap();
    /// let text = file.relocate_member(MemberList::Drawn, "a", "new").unwrap();
    /// assert_eq!(text, "[drawn]\nselected=[{id='a',was=\"new\"}]");
    /// ```
    pub fn relocate_member(&self, list: MemberList<'_>, id: &str, location: &str) -> Result<String, Error> {
        let t = self.require(Kind::Profile)?;
        let row = list.member(t, id)?;
        let current = t.get(row, "was").and_then(|v| t.string(v));
        self.edit(|e| {
            if current.as_deref() != Some(location) {
                e.set(row, &["was"], &quote(location));
            }
        })
    }
}

#[test]
fn location_changes_only_touch_the_selected_row_in_the_original_list() {
    let source = "serial='9'\r\n[drawn]\r\nselected=[{id='x',was='old',future={a=2}}, # keep\r\n{id='z'}]\r\n\
        [preset.'Sky.1']\r\nselected=[{id='x',look='L',state={x=4}}]\r\n\
        [[group]]\r\nmods=[{id='x'}]\r\n[[group]]\r\nmods=[{id='x',was='here',rests=true}]";
    let f = File::read(Kind::Profile, source).unwrap();
    let update = |list, path| f.relocate_member(list, "x", path).unwrap();
    assert_eq!(update(MemberList::Drawn, "old"), source);
    assert_eq!(update(MemberList::Drawn, "a\"b"), source.replace("'old'", "\"a\\\"b\""));
    assert_eq!(update(MemberList::Group(1), "new"), source.replace("'here'", "\"new\""));
    let added = update(MemberList::Preset("Sky.1"), "new");
    assert_eq!(added, source.replace("state={x=4}", "state={x=4}, was = \"new\""));
}

#[test]
fn a_lossy_profile_read_never_becomes_a_lossy_write() {
    for value in ["1", "[]", "[{id='y'}]", "[{id='x'},0]", "[{id='x'},{id='x'}]",
        "[{id='x'},{}]", "[{id='x'},{id=''}]", "[{id='x',was=4}]"] {
        let source = format!("[drawn]\nselected={value}");
        let file = File::read(Kind::Profile, &source).unwrap();
        assert!(file.relocate_member(MemberList::Drawn, "x", "new").is_err());
    }
    let anonymous = File::read(Kind::Profile, "[[preset]]\nselected=[{id='x'}]").unwrap();
    assert!(anonymous.relocate_member(MemberList::Preset(""), "x", "new").is_err());
    let groups = File::read(Kind::Profile, "group=[0,{mods=[{id='x'}]},{mods=[{id='x'}]}]").unwrap();
    assert!(groups.relocate_member(MemberList::Group(1), "x", "new").is_err());
    assert!(File::read(Kind::Profile, "[drawn]\nselected=[{id='x'},").is_err());
}
